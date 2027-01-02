<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — GPUI पर बना App Store और Google Play स्टूडियो

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · **हिन्दी** · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[उपयोगकर्ता मार्गदर्शिका — चित्र सहित चरण-दर-चरण निर्देश](../guides/USER_GUIDE.hi.md)**

**ShipApp** **GPUI 0.3 / GPUI Kit 1.2** के साथ बनाया गया एक क्रॉस-प्लेटफ़ॉर्म Rust डेस्कटॉप स्टूडियो है (साथ में हेडलेस CLI और **MCP सर्वर**), जो **Apple App Store Connect** और **Google Play Console** (2026 के आयामों) के लिए संपूर्ण एसेट पैक बनाता है, सत्यापित करता है और प्रकाशित करता है।

<p align="center">
  <img src="../images/hi/studio-screenshots.png" alt="ShipApp — GPUI पर स्क्रीनशॉट स्टूडियो" width="100%" />
</p>

## स्टूडियो इंटरफ़ेस

| 100+ टेम्प्लेट गैलरी और कस्टम डिज़ाइन (ड्रैग और ड्रॉप) | स्टोरफ़्रंट प्रीव्यू (App Store / Google Play) |
| :---: | :---: |
| ![100+ टेम्प्लेट गैलरी](../images/hi/studio-templates.png) | ![स्टोरफ़्रंट प्रीव्यू](../images/hi/studio-storefront.png) |

| फ़ीचर ग्राफ़िक स्टूडियो (`1024 × 500`) | ऐप आइकन पैक और असली मॉकअप |
| :---: | :---: |
| ![फ़ीचर ग्राफ़िक स्टूडियो](../images/hi/studio-feature-graphic.png) | ![ऐप आइकन पैक](../images/hi/studio-icon-pack.png) |

### एक्सपोर्ट, लॉन्च रेडीनेस और 32 स्टोर लोकेल
<p align="center">
  <img src="../images/hi/studio-export.png" alt="एक्सपोर्ट, लॉन्च रेडीनेस और 32 स्टोर लोकेल" width="100%" />
</p>

## ShipApp से सीधे एक्सपोर्ट किए गए सैंपल एसेट

### App Store स्क्रीनशॉट — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/hi/output-screenshots.png" alt="ShipApp द्वारा एक्सपोर्ट किए गए सैंपल App Store iPhone 6.3 स्क्रीनशॉट" width="100%" />
</p>

### Google Play फ़ीचर ग्राफ़िक (`1024 × 500 px`, सेफ़-ज़ोन गाइड अपने-आप छिपी हुई)
<p align="center">
  <img src="../images/hi/output-feature-graphic.png" alt="ShipApp द्वारा एक्सपोर्ट किया गया Google Play फ़ीचर ग्राफ़िक 1024x500" width="80%" />
</p>

## मुख्य विशेषताएँ

1. **स्क्रीनशॉट स्टूडियो, 100+ टेम्प्लेट और ड्रैग-एंड-ड्रॉप कैनवास**
   - 1–10 स्लाइड प्रबंधित करें: जोड़ें, डुप्लीकेट करें, **ड्रैग-एंड-ड्रॉप से क्रम बदलें**, और हटाएँ; बायाँ साइडबार `Slides | Presets (100+)` के बीच स्विच करता है।
   - सेंटर मोड बार `Editor | App Store | Play | 100+ Presets` के बीच स्विच करता है, साथ में फ़्लोटिंग ज़ूम HUD (`Fit / +/-`) और ड्रैग-फ़्रेम टॉगल उपलब्ध है।
   - **10 श्रेणियों** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) में **100 बिल्ट-इन टेम्प्लेट**, जिनमें सर्च, डार्क/लाइट फ़िल्टर और **8 बैकग्राउंड पैटर्न** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`) शामिल हैं।
   - **कस्टम टेम्प्लेट**: किसी भी स्लाइड को दोबारा उपयोग करने योग्य टेम्प्लेट के रूप में सहेजें या किसी भी प्रीसेट को डुप्लीकेट करें (`.shipapp.json` और `~/.config/shipapp/custom_templates.json` में सहेजा जाता है)।
   - **Canva जैसा ड्रैग और ड्रॉप**: टेम्प्लेट को सीधे कैनवास या स्लाइड कार्ड पर ड्रैग करें; **`Layers`** टैब से **9 ओवरले एलिमेंट** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) सीधे सटीक कोऑर्डिनेट पर ड्रैग करें; **मैग्नेटिक सेंटर-स्नैप गाइड** और त्वरित डिलीट के साथ टेक्स्ट ब्लॉक, डिवाइस फ़्रेम और ओवरले को स्थानांतरित करें।
   - iPhone Dynamic Island, Android पंच-होल, iPad/Tablet और **Frameless** मोड के साथ **8 स्कीमैटिक लेआउट** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`)।
   - `ColorSelect` और ड्रैग-एंड-ड्रॉप **PNG / JPG / WebP** इमेज इम्पोर्ट के साथ सॉलिड, लीनियर ग्रेडिएंट और मेश ग्लो बैकग्राउंड।
2. **Google Play फ़ीचर ग्राफ़िक स्टूडियो (`1024 × 500`)**
   - 3 विज़ुअल बैनर लेआउट कार्ड, Slide 1 से एक-क्लिक कलर सिंक, मल्टीलाइन `Textarea`, `ColorSelect` और सीधा ड्रैग-एंड-ड्रॉप स्क्रीनशॉट इम्पोर्ट।
   - सेफ़-ज़ोन गाइड **केवल प्रीव्यू के लिए** हैं और एक्सपोर्ट के दौरान अपने-आप छिप जाती हैं।
3. **ऐप आइकन पैक जनरेटर**
   - PNG / JPG / WebP / **SVG** (`resvg`) सोर्स आर्टवर्क को ड्रैग-एंड-ड्रॉप करें या ब्राउज़ करके चुनें।
   - 5 मास्क (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **iOS होम स्क्रीन और Google Play Store मॉकअप**, और छोटे आकार की पठनीयता स्ट्रिप पर तुरंत प्रीव्यू।
   - एक्सपोर्ट की जाने वाली फ़ाइलें:
     - `icons/app_store/AppStore_1024x1024.png` (24-बिट RGB PNG, बिना अल्फ़ा के)
     - `icons/google_play/PlayStore_512x512.png` (32-बिट RGBA PNG, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` साथ में Xcode `Contents.json` (18 आकार)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **बहुभाषी समर्थन: 32 लोकप्रिय स्टोर लोकेल और मल्टी-स्क्रिप्ट / RTL रेंडरिंग**
   - **32 लोकप्रिय App Store Connect और Google Play Console लोकेल** (`en-US` डिफ़ॉल्ट, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) तथा कस्टम BCP-47 टैग का समर्थन।
   - **5 एक-क्लिक रीजनल पैक**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`।
   - हर लोकेल के लिए स्टार्टर कॉपी, **Fastlane iOS/Play कोड मैपिंग**, स्लाइड कवरेज मैट्रिक्स और प्रति-लोकेल स्क्रीनशॉट ओवरराइड।
   - **CJK**, **थाई**, **देवनागरी**, **ग्रीक**, **सिरिलिक**, **वियतनामी** के लिए स्वचालित सिस्टम फ़ॉन्ट चयन, तथा **अरबी** (`ar`) और **हिब्रू** (`he`) के लिए स्वचालित **RTL** अलाइनमेंट।
5. **स्वचालित अनुपालन सत्यापक (Compliance Validator) और लॉन्च रेडीनेस**
   - `All / Error / Warn / Pass` फ़िल्टर और एक्सपोर्ट के बाद बाइनरी हेडर जाँच (आयाम, RGB8/RGBA8 अल्फ़ा चैनल, बाइट सीमाएँ, सोर्स इमेज पथ) के साथ लॉन्च रेडीनेस बैनर।
   - एक्सपोर्ट किए गए एसेट के साथ `validation_report.json` सहेजता है।
6. **Standard / Fastlane (`deliver` और `supply`) / Both + ZIP एक्सपोर्ट**
   - Export टैब के भीतर रीयल-टाइम एक्सपोर्ट प्रोग्रेस बार।
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` और `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - वैकल्पिक `<app>_store_assets.zip` आर्काइव।
7. **डेस्कटॉप स्टूडियो UX: 20 UI भाषाएँ (English डिफ़ॉल्ट), अनडू/रीडू, शॉर्टकट, स्टेटस बार और थीम**
   - 3-कॉलम हेडर पॉपओवर के ज़रिए लाइव प्लेसहोल्डर अपडेट और पर्सिस्टेंस के साथ **20 स्टूडियो UI भाषाएँ** (डिफ़ॉल्ट **English**): `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`।
   - टाइपिंग कोलेसिंग के साथ सीमित **अनडू / रीडू** (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`)।
   - शॉर्टकट: `Cmd/Ctrl+S` (सहेजें), `Cmd/Ctrl+Shift+S` (नए नाम से सहेजें), `Cmd/Ctrl+O` (खोलें), `Cmd/Ctrl+E` (एक्सपोर्ट करें), `Cmd/Ctrl+N` (नई स्लाइड), `Cmd/Ctrl+D` (स्लाइड डुप्लीकेट करें), `Cmd/Ctrl+1..4` (टैब), `Cmd/Ctrl+=/- /0` (ज़ूम)।
   - निचला स्टेटस बार प्रोजेक्ट फ़ाइल / अनसेव्ड (dirty) स्थिति, लोकेल, टार्गेट स्पेसिफ़िकेशन, अनडू डेप्थ और अनुपालन बैज दिखाता है।
   - तुरंत **डार्क / लाइट थीम** स्विचर।
8. **Google Play Console और Apple App Store Connect के लिए MCP सर्वर (`shipapp-mcp`)**
   - प्योर-Rust हेडलेस **Model Context Protocol (MCP)** stdio सर्वर (`rustls`, `ring` RS256, `p256` ES256 — बिना OpenSSL या GUI डिपेंडेंसी के), जिसे `shipapp-mcp` और `shipapp mcp` दोनों के रूप में पैकेज किया गया है।
   - **36 टूल**, **3 रिसोर्स** और **3 प्रॉम्प्ट** उपलब्ध कराता है, जो Google Play Android Publisher API v3 (edits, listings, स्क्रीनशॉट/आइकन/फ़ीचर ग्राफ़िक अपलोड, tracks, AAB bundles, reviews), Apple App Store Connect API v1 (apps, versions, localizations, MD5 सत्यापन के साथ 3-स्टेप स्क्रीनशॉट अपलोड, builds, TestFlight beta groups, reviews, review submissions), और ShipApp वैलिडेशन/एक्सपोर्ट/सिंक ब्रिज को कवर करते हैं।
   - सुरक्षित डिफ़ॉल्ट सेटिंग्स: अनकमिटेड एडिट्स (`commit=false`), ड्राई-रन एसेट सिंक (`dry_run=true`), ड्राफ़्ट App Review सबमिशन (`confirm_submit=false`), शून्य सीक्रेट लॉगिंग, और प्री-साइन्ड Apple अपलोड URL पर शून्य Bearer-टोकन फ़ॉरवर्डिंग। पूरे सेटअप और क्लाइंट कॉन्फ़िगरेशन के लिए **[docs/MCP.md](../MCP.md)** देखें।

## 2026 स्टोर एसेट विनिर्देश

| प्लेटफ़ॉर्म | टार्गेट | आयाम | एक्सपोर्ट फ़ॉर्मेट |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(अनिवार्य)* | `1206 × 2622` | 24-बिट RGB PNG / JPEG (बिना अल्फ़ा के) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-बिट RGB PNG / JPEG (बिना अल्फ़ा के) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-बिट RGB PNG / JPEG (बिना अल्फ़ा के) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-बिट RGB PNG / JPEG (बिना अल्फ़ा के) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-बिट RGB PNG / JPEG (बिना अल्फ़ा के) |
| Google Play | फ़ोन पोर्ट्रेट *(अनिवार्य 2–8 इमेज)* | `1080 × 1920` | 24-बिट RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | फ़ोन लैंडस्केप | `1920 × 1080` | 24-बिट RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | टैबलेट 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-बिट RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | फ़ीचर ग्राफ़िक | `1024 × 500` | 24-बिट RGB PNG / JPEG (बिना अल्फ़ा के) |
| स्टोर आइकन | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (बिना अल्फ़ा के) / RGBA8 (`<= 1024 KB`) |

## सिस्टम आवश्यकताएँ

- **Rust** टूलचेन (edition 2024, `rustc 1.100` के साथ जाँचा गया)।
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)।
- **Windows**: Visual Studio C++ Build Tools (Desktop development with C++)।

## उपयोग

### GPUI डेस्कटॉप स्टूडियो लॉन्च करें
```bash
cargo run
```

### CI/CD के लिए हेडलेस CLI
```bash
# एक डेमो प्रोजेक्ट जनरेट करें (English en-US डिफ़ॉल्ट, VI सैंपल अनुवाद सहित)
cargo run -- init-demo ./demo.shipapp.json

# 2026 App Store और Google Play नियमों के विरुद्ध सत्यापित करें (सभी 20 UI भाषा कोड समर्थित)
cargo run -- validate ./demo.shipapp.json --lang en

# पूरा एसेट पैक एक्सपोर्ट करें (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane इंटीग्रेशन:
- **iOS (`deliver`)**: `screenshots_path` को `<out>/fastlane/screenshots` पर सेट करें।
- **Android (`supply`)**: `metadata_path` को `<out>/fastlane/metadata/android` पर सेट करें।

### MCP सर्वर क्विकस्टार्ट (`shipapp-mcp`)
```bash
# हेडलेस MCP बाइनरी बिल्ड करें (बिना GUI डिपेंडेंसी के)
cargo build -p shipapp-mcp --release

# Google Play और App Store Connect क्रेडेंशियल सुरक्षित रूप से सत्यापित करें (कोई सीक्रेट प्रिंट नहीं होगा)
./target/release/shipapp-mcp --check-auth

# stdio MCP सर्वर चलाएँ (स्टैंडअलोन या मुख्य बाइनरी के माध्यम से)
./target/release/shipapp-mcp
# या: cargo run -- mcp
```

पूर्ण सेटअप निर्देश, एनवायरनमेंट वेरिएबल, Antigravity/Claude/Cursor/VS Code कॉन्फ़िगरेशन और 36 टूल का संदर्भ **[docs/MCP.md](../MCP.md)** में उपलब्ध हैं।

## टेस्टिंग

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI और रिलीज़)

दो स्वचालित वर्कफ़्लो **4 समानांतर रनर** पर **macOS (ARM64 और Intel)**, **Windows (x64 & ARM64)** और **Linux (x64)** बिल्ड बनाते हैं:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: `main` पर पुश, Pull Request और `workflow_dispatch` पर चलता है।
  - `lint-and-test`: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` और `cargo test -p shipapp-app --locked` चलाता है।
  - `build`: `macos-15-intel` (ARM64 + x86_64, `lipo -archs` के साथ), `windows-latest` और `ubuntu-latest` पर `shipapp` और `shipapp-mcp` दोनों के रिलीज़ बाइनरी कंपाइल करता है, CLI + `--check-auth` स्मोक टेस्ट चलाता है, और `.sha256` चेकसम के साथ आर्काइव अपलोड करता है।
  - `workflow_dispatch` इनपुट `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`) को सपोर्ट करता है।
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: `v*` टैग (या `workflow_dispatch`) पर चलता है, `SHA256SUMS.txt` के साथ `shipapp` + `shipapp-mcp` आर्काइव पैकेज करता है, और एक **GitHub Release** प्रकाशित करता है:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## वर्कस्पेस आर्किटेक्चर

- `crates/shipapp-core`: प्रोजेक्ट मॉडल (`.shipapp.json`), 2026 स्टोर स्पेसिफ़िकेशन, 20 भाषाओं का UI i18n (English डिफ़ॉल्ट), 32 स्टोर लोकेल, 100+ टेम्प्लेट, CPU रेंडरर (`tiny-skia` + `cosmic-text` + `resvg`), अनुपालन सत्यापक (compliance validator) और बैच एक्सपोर्टर/ZIP।
- `crates/shipapp-mcp`: Google Play Android Publisher API v3, Apple App Store Connect API v1 और ShipApp एसेट सिंक ब्रिज के लिए हेडलेस MCP stdio सर्वर (`shipapp-mcp`) (प्योर-Rust `rustls` + `ring` + `p256`)।
- `crates/shipapp-app`: GPUI डेस्कटॉप स्टूडियो (`gpui-kit`) + CLI (`clap`, `shipapp mcp` सहित)।
