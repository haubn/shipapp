#!/usr/bin/env bash
set -euo pipefail

: "${TARGET:?TARGET is required (e.g. aarch64-apple-darwin or x86_64-apple-darwin)}"
: "${ASSET:?ASSET is required (e.g. shipapp-macos-arm64)}"
: "${VERSION:?VERSION is required (e.g. 0.1.0)}"
WRITE_SHA256="${WRITE_SHA256:-0}"

STAGE="dist/stage-${ASSET}"
APP_DIR="${STAGE}/ShipApp.app"
WORK_TMP="${RUNNER_TEMP:-/tmp}"

KEYCHAIN_PATH=""
CERT_PATH=""
NOTARY_KEY_PATH=""
NOTARY_ZIP=""

cleanup() {
  if [[ -n "${KEYCHAIN_PATH:-}" && -f "${KEYCHAIN_PATH}" ]]; then
    security delete-keychain "${KEYCHAIN_PATH}" >/dev/null 2>&1 || true
  fi
  if [[ -n "${CERT_PATH:-}" ]]; then
    rm -f "${CERT_PATH}"
  fi
  if [[ -n "${NOTARY_KEY_PATH:-}" ]]; then
    rm -f "${NOTARY_KEY_PATH}"
  fi
  if [[ -n "${NOTARY_ZIP:-}" ]]; then
    rm -f "${NOTARY_ZIP}"
  fi
}
trap cleanup EXIT

rm -rf dist
mkdir -p "${APP_DIR}/Contents/MacOS" "${APP_DIR}/Contents/Resources"

cp "target/${TARGET}/release/shipapp" "${APP_DIR}/Contents/MacOS/shipapp"
chmod +x "${APP_DIR}/Contents/MacOS/shipapp"
cp "assets/icon/AppIcon.icns" "${APP_DIR}/Contents/Resources/AppIcon.icns"
cp "target/${TARGET}/release/shipapp-mcp" "${STAGE}/shipapp-mcp"
chmod +x "${STAGE}/shipapp-mcp"
cp "README.md" "${STAGE}/README.md"

cat > "${APP_DIR}/Contents/Info.plist" <<EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleInfoDictionaryVersion</key>
  <string>6.0</string>
  <key>CFBundleName</key>
  <string>ShipApp</string>
  <key>CFBundleDisplayName</key>
  <string>ShipApp</string>
  <key>CFBundleIdentifier</key>
  <string>vn.haubn.shipapp</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundleExecutable</key>
  <string>shipapp</string>
  <key>CFBundleIconFile</key>
  <string>AppIcon</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleSignature</key>
  <string>????</string>
  <key>LSApplicationCategoryType</key>
  <string>public.app-category.developer-tools</string>
  <key>NSHighResolutionCapable</key>
  <true/>
  <key>LSMinimumSystemVersion</key>
  <string>12.0</string>
</dict>
</plist>
EOF

plutil -lint "${APP_DIR}/Contents/Info.plist"

# Strip any extended attributes from the build host BEFORE signing.
xattr -cr "${STAGE}"

if [[ -n "${APPLE_CERTIFICATE_P12_BASE64:-}" && -n "${APPLE_CERTIFICATE_PASSWORD:-}" && -n "${APPLE_SIGNING_IDENTITY:-}" ]]; then
  echo "Signing macOS bundle with Apple Developer ID identity..."
  KEYCHAIN_PATH="${WORK_TMP}/shipapp-signing-$$.keychain-db"
  CERT_PATH="${WORK_TMP}/shipapp-cert-$$.p12"
  KEYCHAIN_PASS="$(openssl rand -hex 24)"

  printf '%s' "${APPLE_CERTIFICATE_P12_BASE64}" | tr -d '[:space:]' | base64 --decode > "${CERT_PATH}"
  chmod 600 "${CERT_PATH}"

  security create-keychain -p "${KEYCHAIN_PASS}" "${KEYCHAIN_PATH}"
  security set-keychain-settings -lut 21600 "${KEYCHAIN_PATH}"
  security unlock-keychain -p "${KEYCHAIN_PASS}" "${KEYCHAIN_PATH}"

  security import "${CERT_PATH}" \
    -P "${APPLE_CERTIFICATE_PASSWORD}" \
    -A -t cert -f pkcs12 \
    -k "${KEYCHAIN_PATH}" \
    -T /usr/bin/codesign \
    -T /usr/bin/security >/dev/null

  EXISTING_KEYCHAINS=()
  while IFS= read -r kc; do
    kc="${kc#"${kc%%[![:space:]]*}"}"
    kc="${kc%"${kc##*[![:space:]]}"}"
    kc="${kc#\"}"
    kc="${kc%\"}"
    [[ -n "${kc}" ]] && EXISTING_KEYCHAINS+=("${kc}")
  done < <(security list-keychains -d user)
  security list-keychains -d user -s "${KEYCHAIN_PATH}" "${EXISTING_KEYCHAINS[@]}"

  security set-key-partition-list \
    -S apple-tool:,apple:,codesign: \
    -s -k "${KEYCHAIN_PASS}" \
    "${KEYCHAIN_PATH}" >/dev/null

  # Inside-out Hardened Runtime signing with secure timestamp.
  codesign --force --options runtime --timestamp \
    --keychain "${KEYCHAIN_PATH}" \
    --sign "${APPLE_SIGNING_IDENTITY}" \
    --identifier "vn.haubn.shipapp.mcp" \
    "${STAGE}/shipapp-mcp"

  codesign --force --options runtime --timestamp \
    --keychain "${KEYCHAIN_PATH}" \
    --sign "${APPLE_SIGNING_IDENTITY}" \
    --identifier "vn.haubn.shipapp" \
    "${APP_DIR}/Contents/MacOS/shipapp"

  codesign --force --options runtime --timestamp \
    --keychain "${KEYCHAIN_PATH}" \
    --sign "${APPLE_SIGNING_IDENTITY}" \
    --identifier "vn.haubn.shipapp" \
    "${APP_DIR}"

  codesign --verify --strict --verbose=2 "${STAGE}/shipapp-mcp"
  codesign --verify --deep --strict --verbose=2 "${APP_DIR}"

  # Optional notarization via App Store Connect API key or Apple ID.
  if [[ -n "${APPLE_NOTARY_KEY_BASE64:-}" && -n "${APPLE_NOTARY_KEY_ID:-}" && -n "${APPLE_NOTARY_ISSUER_ID:-}" ]]; then
    echo "Notarizing macOS bundle with App Store Connect API key..."
    NOTARY_KEY_PATH="${WORK_TMP}/shipapp-notary-$$.p8"
    NOTARY_ZIP="${WORK_TMP}/shipapp-notary-${ASSET}-$$.zip"
    printf '%s' "${APPLE_NOTARY_KEY_BASE64}" | tr -d '[:space:]' | base64 --decode > "${NOTARY_KEY_PATH}"
    chmod 600 "${NOTARY_KEY_PATH}"

    ditto -c -k --sequesterRsrc --keepParent "${STAGE}" "${NOTARY_ZIP}"
    xcrun notarytool submit "${NOTARY_ZIP}" \
      --key "${NOTARY_KEY_PATH}" \
      --key-id "${APPLE_NOTARY_KEY_ID}" \
      --issuer "${APPLE_NOTARY_ISSUER_ID}" \
      --wait
    xcrun stapler staple "${APP_DIR}"
    xcrun stapler validate "${APP_DIR}"
    spctl --assess --type execute --verbose=4 "${APP_DIR}"
  elif [[ -n "${APPLE_ID:-}" && -n "${APPLE_TEAM_ID:-}" && -n "${APPLE_APP_SPECIFIC_PASSWORD:-}" ]]; then
    echo "Notarizing macOS bundle with Apple ID..."
    NOTARY_ZIP="${WORK_TMP}/shipapp-notary-${ASSET}-$$.zip"

    ditto -c -k --sequesterRsrc --keepParent "${STAGE}" "${NOTARY_ZIP}"
    xcrun notarytool submit "${NOTARY_ZIP}" \
      --apple-id "${APPLE_ID}" \
      --team-id "${APPLE_TEAM_ID}" \
      --password "${APPLE_APP_SPECIFIC_PASSWORD}" \
      --wait
    xcrun stapler staple "${APP_DIR}"
    xcrun stapler validate "${APP_DIR}"
    spctl --assess --type execute --verbose=4 "${APP_DIR}"
  else
    echo "::notice::Developer ID signed, but notarization secrets are not configured; skipping notarytool."
  fi
else
  echo "::notice::macOS bundle is ad-hoc signed and unnotarized (Apple Developer ID secrets not configured). Users hitting Gatekeeper after download can run: xattr -dr com.apple.quarantine /Applications/ShipApp.app"

  # Inside-out ad-hoc signing so Apple Silicon and macOS Sequoia accept valid bundle seals.
  codesign --force --sign - --identifier "vn.haubn.shipapp.mcp" "${STAGE}/shipapp-mcp"
  codesign --force --sign - --identifier "vn.haubn.shipapp" "${APP_DIR}/Contents/MacOS/shipapp"
  codesign --force --sign - --identifier "vn.haubn.shipapp" "${APP_DIR}"

  codesign --verify --strict --verbose=2 "${STAGE}/shipapp-mcp"
  codesign --verify --deep --strict --verbose=2 "${APP_DIR}"
fi

# Prevent BSD tar from embedding AppleDouble (._*) metadata files that break codesign seals.
COPYFILE_DISABLE=1 tar -czf "dist/${ASSET}.tar.gz" -C "${STAGE}" ShipApp.app shipapp-mcp README.md

if tar -tzf "dist/${ASSET}.tar.gz" | grep -qE '(^|/)\._'; then
  echo "Error: AppleDouble metadata file (._*) found in dist/${ASSET}.tar.gz" >&2
  exit 1
fi

if [[ "${WRITE_SHA256}" == "1" ]]; then
  (cd dist && shasum -a 256 "${ASSET}.tar.gz" > "${ASSET}.tar.gz.sha256")
fi

rm -rf "${STAGE}"
echo "Packaged dist/${ASSET}.tar.gz successfully."
