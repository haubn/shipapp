<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — App Store & Google Play Studio op GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · **Nederlands** · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Gebruikershandleiding — Geïllustreerde stap-voor-stapdocumentatie](../guides/USER_GUIDE.nl.md)**

**ShipApp** is een cross-platform Rust-desktopstudio gebouwd met **GPUI 0.3 / GPUI Kit 1.2** (inclusief een headless CLI en **MCP-server**) waarmee je complete assetpakketten genereert, valideert en publiceert voor **Apple App Store Connect** en **Google Play Console** (afmetingen van 2026).

<p align="center">
  <img src="../images/nl/studio-screenshots.png" alt="ShipApp — Screenshot Studio op GPUI" width="100%" />
</p>

## Studio-interface

| 100+ sjablonengalerij en eigen ontwerpen (slepen en neerzetten) | Winkelvoorbeeld (App Store / Google Play) |
| :---: | :---: |
| ![100+ sjablonengalerij](../images/nl/studio-templates.png) | ![Winkelvoorbeeld](../images/nl/studio-storefront.png) |

| Feature Graphic Studio (`1024 × 500`) | App-icoonpakket en echte mock-ups |
| :---: | :---: |
| ![Feature Graphic Studio](../images/nl/studio-feature-graphic.png) | ![App-icoonpakket](../images/nl/studio-icon-pack.png) |

### Exporteren, lanceringsgereedheid en 32 winkellocales
<p align="center">
  <img src="../images/nl/studio-export.png" alt="Exporteren, lanceringsgereedheid en 32 winkellocales" width="100%" />
</p>

## Voorbeeldassets rechtstreeks geëxporteerd vanuit ShipApp

### App Store-screenshots — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/nl/output-screenshots.png" alt="Voorbeeld van App Store iPhone 6.3-screenshots geëxporteerd door ShipApp" width="100%" />
</p>

### Google Play Feature Graphic (`1024 × 500 px`, hulplijnen voor veilige zone automatisch verborgen)
<p align="center">
  <img src="../images/nl/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 geëxporteerd door ShipApp" width="80%" />
</p>

## Belangrijkste functies

1. **Screenshot Studio, 100+ sjablonen en canvas met slepen en neerzetten**
   - Beheer 1–10 dia's: voeg toe, dupliceer, **herorden via slepen en neerzetten** en verwijder; de linkerzijbalk schakelt tussen `Slides | Presets (100+)`.
   - De middelste modusbalk schakelt tussen `Editor | App Store | Play | 100+ Presets` met zwevende zoom-HUD (`Fit / +/-`) en schakelaar voor versleepbare frames.
   - **100 ingebouwde sjablonen** in **10 categorieën** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) met zoekfunctie, filters voor donker/licht en **8 achtergrondpatronen** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Eigen sjablonen**: sla elke dia op als herbruikbaar sjabloon of dupliceer een voorinstelling (opgeslagen in `.shipapp.json` en `~/.config/shipapp/custom_templates.json`).
   - **Slepen en neerzetten in Canva-stijl**: sleep sjablonen naar het canvas of naar diakaarten; sleep **9 overlay-elementen** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) vanuit het tabblad **`Layers`** rechtstreeks naar exacte coördinaten; verplaats tekstblokken, apparaatframes en overlays met **magnetische uitlijnhulplijnen in het midden** en snel verwijderen.
   - **8 schematische indelingen** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) met iPhone Dynamic Island, Android punch-hole, iPad/tablet en **Frameless**-modi.
   - Effen achtergronden, lineaire verlopen en Mesh Glow-achtergronden met `ColorSelect` en afbeeldingsimport via slepen en neerzetten (**PNG / JPG / WebP**).
2. **Google Play Feature Graphic Studio (`1024 × 500`)**
   - 3 visuele bannerindelingen, kleursynchronisatie met één klik vanaf dia 1, `Textarea` met meerdere regels, `ColorSelect` en directe screenshotimport via slepen en neerzetten.
   - Hulplijnen voor de veilige zone (Safe-Zone Guides) zijn **alleen voor het voorbeeld** en worden tijdens het exporteren automatisch verborgen.
3. **Generator voor app-icoonpakketten**
   - Sleep en zet neer of blader naar PNG- / JPG- / WebP- / **SVG**-bronbestanden (`resvg`).
   - Direct voorbeeld met 5 maskers (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **iOS-beginscherm- en Google Play Store-mock-ups**, en een strook voor leesbaarheid op klein formaat.
   - Exporteert:
     - `icons/app_store/AppStore_1024x1024.png` (24-bits RGB PNG, zonder alfakanaal)
     - `icons/google_play/PlayStore_512x512.png` (32-bits RGBA PNG, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` met Xcode `Contents.json` (18 formaten)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Meertalig: 32 populaire winkellocales en weergave voor meerdere schriften / RTL**
   - Ondersteunt **32 populaire App Store Connect- en Google Play Console-locales** (`en-US` standaard, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) plus aangepaste BCP-47-tags.
   - **5 regionale pakketten met één klik**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Startteksten per locale, **Fastlane iOS/Play-codemapping**, dekkingsmatrix voor dia's en screenshotoverschrijvingen per locale.
   - Automatische systeemlettertypeselectie voor **CJK**, **Thais**, **Devanagari**, **Grieks**, **Cyrillisch**, **Vietnamees**, plus automatische **RTL**-uitlijning voor **Arabisch** (`ar`) en **Hebreeuws** (`he`).
5. **Geautomatiseerde nalevingsvalidator en lanceringsgereedheid**
   - Banner voor lanceringsgereedheid met filters `All / Error / Warn / Pass` en binaire headercontroles na het exporteren (afmetingen, RGB8/RGBA8-alfakanalen, bytelimieten, paden naar bronafbeeldingen).
   - Schrijft `validation_report.json` naast de geëxporteerde assets.
6. **Standard / Fastlane (`deliver` & `supply`) / Beide + ZIP-export**
   - Realtime voortgangsbalk voor exporteren in het tabblad Export.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` en `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Optioneel archief `<app>_store_assets.zip`.
7. **Desktopstudio-UX: 20 UI-talen (Engels standaard), Ongedaan maken/Opnieuw, sneltoetsen, statusbalk en thema's**
   - **20 UI-talen voor de studio** (standaard **Engels**) via een popover met 3 kolommen in de koptekst, met directe placeholder-updates en opslag: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Begrensd **Ongedaan maken / Opnieuw** met samenvoeging tijdens het typen (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Sneltoetsen: `Cmd/Ctrl+S` (Opslaan), `Cmd/Ctrl+Shift+S` (Opslaan als), `Cmd/Ctrl+O` (Openen), `Cmd/Ctrl+E` (Exporteren), `Cmd/Ctrl+N` (Nieuwe dia), `Cmd/Ctrl+D` (Dia dupliceren), `Cmd/Ctrl+1..4` (Tabbladen), `Cmd/Ctrl+=/- /0` (Zoomen).
   - Statusbalk onderaan met projectbestand / niet-opgeslagen status, locale, doelspecificatie, diepte van ongedaan maken en nalevingsbadge.
   - Directe schakelaar voor **donker / licht thema**.
8. **MCP-server voor Google Play Console en Apple App Store Connect (`shipapp-mcp`)**
   - Headless **Model Context Protocol (MCP)** stdio-server volledig in Rust (`rustls`, `ring` RS256, `p256` ES256 — geen OpenSSL- of GUI-afhankelijkheden), geleverd als zowel `shipapp-mcp` als `shipapp mcp`.
   - Biedt **36 tools**, **3 resources** en **3 prompts** voor Google Play Android Publisher API v3 (edits, winkelvermeldingen, uploads van screenshots/iconen/Feature Graphic, tracks, AAB-bundels, recensies), Apple App Store Connect API v1 (apps, versies, lokalisaties, 3-staps screenshotuploads met MD5-verificatie, builds, TestFlight-bètagroepen, recensies, App Review-indieningen) en ShipApp-bruggen voor validatie/export/synchronisatie.
   - Veilige standaardinstellingen: niet-gecommitte wijzigingen (`commit=false`), dry-run assetsynchronisatie (`dry_run=true`), conceptindieningen voor App Review (`confirm_submit=false`), geen logging van geheimen en geen doorsturen van Bearer-tokens naar vooraf ondertekende Apple-upload-URL's. Zie **[docs/MCP.md](../MCP.md)** voor de volledige installatie en clientconfiguraties.

## Winkelspecificaties voor assets (2026)

| Platform | Doel | Afmetingen | Exportformaat |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(vereist)* | `1206 × 2622` | 24-bits RGB PNG / JPEG (zonder alfakanaal) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-bits RGB PNG / JPEG (zonder alfakanaal) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-bits RGB PNG / JPEG (zonder alfakanaal) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-bits RGB PNG / JPEG (zonder alfakanaal) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-bits RGB PNG / JPEG (zonder alfakanaal) |
| Google Play | Telefoon staand *(vereist 2–8 afbeeldingen)* | `1080 × 1920` | 24-bits RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Telefoon liggend | `1920 × 1080` | 24-bits RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-bits RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | 24-bits RGB PNG / JPEG (zonder alfakanaal) |
| Winkeliconen | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (zonder alfakanaal) / RGBA8 (`<= 1024 KB`) |

## Systeemvereisten

- **Rust**-toolchain (editie 2024, getest met `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Desktopontwikkeling met C++).

## Gebruik

### De GPUI-desktopstudio starten
```bash
cargo run
```

### Headless CLI voor CI/CD
```bash
# Genereer een demoproject (standaard Engels en-US, met VI-voorbeeldvertaling)
cargo run -- init-demo ./demo.shipapp.json

# Valideer tegen de App Store- en Google Play-regels van 2026 (ondersteunt alle 20 UI-taalcodes)
cargo run -- validate ./demo.shipapp.json --lang en

# Exporteer het volledige assetpakket (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane-integratie:
- **iOS (`deliver`)**: stel `screenshots_path` in op `<out>/fastlane/screenshots`.
- **Android (`supply`)**: stel `metadata_path` in op `<out>/fastlane/metadata/android`.

### Snelstart MCP-server (`shipapp-mcp`)
```bash
# Bouw de headless MCP-binary (zonder GUI-afhankelijkheden)
cargo build -p shipapp-mcp --release

# Valideer Google Play- en App Store Connect-inloggegevens veilig (geen geheimen afgedrukt)
./target/release/shipapp-mcp --check-auth

# Start de stdio MCP-server (zelfstandig of via de hoofdbinary)
./target/release/shipapp-mcp
# of: cargo run -- mcp
```

De volledige installatie-instructies, omgevingsvariabelen, Antigravity/Claude/Cursor/VS Code-configuraties en de referentie voor alle 36 tools staan in **[docs/MCP.md](../MCP.md)**.

## Testen

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & Release)

Twee geautomatiseerde workflows bouwen **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)** en **Linux (x64)** op **4 parallelle runners**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: draait bij pushes naar `main`, Pull Requests en `workflow_dispatch`.
  - `lint-and-test`: draait `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` en `cargo test -p shipapp-app --locked`.
  - `build`: compileert release-binaries voor zowel `shipapp` als `shipapp-mcp` op `macos-15-intel` (ARM64 + x86_64 met `lipo -archs`), `windows-latest` en `ubuntu-latest`, voert CLI- en `--check-auth`-smoke tests uit en uploadt archieven met `.sha256`-controlesommen.
  - Ondersteunt de `workflow_dispatch`-invoer `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: draait bij `v*`-tags (of `workflow_dispatch`), verpakt `shipapp`- en `shipapp-mcp`-archieven met `SHA256SUMS.txt` en publiceert een **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Workspace-architectuur

- `crates/shipapp-core`: projectmodel (`.shipapp.json`), winkelspecificaties voor 2026, UI-i18n in 20 talen (standaard Engels), 32 winkellocales, 100+ sjablonen, CPU-renderer (`tiny-skia` + `cosmic-text` + `resvg`), nalevingsvalidator en batchexporter/ZIP.
- `crates/shipapp-mcp`: headless MCP stdio-server (`shipapp-mcp`) voor Google Play Android Publisher API v3, Apple App Store Connect API v1 en ShipApp-bruggen voor assetsynchronisatie (volledig in Rust: `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: GPUI-desktopstudio (`gpui-kit`) + CLI (`clap`, inclusief `shipapp mcp`).
