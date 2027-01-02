<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — App-Store- & Google-Play-Studio auf Basis von GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · **Deutsch** · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Benutzerhandbuch — Bebilderte Schritt-für-Schritt-Anleitung](../guides/USER_GUIDE.de.md)**

**ShipApp** ist ein plattformübergreifendes Rust-Desktop-Studio auf Basis von **GPUI 0.3 / GPUI Kit 1.2** (inklusive Headless-CLI und **MCP-Server**), mit dem vollständige Asset-Pakete für **Apple App Store Connect** und die **Google Play Console** (2026er-Abmessungen) generiert, validiert und veröffentlicht werden.

<p align="center">
  <img src="../images/de/studio-screenshots.png" alt="ShipApp — Screenshot-Studio auf Basis von GPUI" width="100%" />
</p>

## Studio-Oberfläche

| Vorlagengalerie (100+) & eigene Designs (Drag & Drop) | Storefront-Vorschau (App Store / Google Play) |
| :---: | :---: |
| ![Vorlagengalerie mit über 100 Vorlagen](../images/de/studio-templates.png) | ![Storefront-Vorschau](../images/de/studio-storefront.png) |

| Funktionsgrafik-Studio (`1024 × 500`) | App-Icon-Paket & realistische Mockups |
| :---: | :---: |
| ![Funktionsgrafik-Studio](../images/de/studio-feature-graphic.png) | ![App-Icon-Paket](../images/de/studio-icon-pack.png) |

### Export, Launch-Bereitschaft & 32 Store-Sprachversionen
<p align="center">
  <img src="../images/de/studio-export.png" alt="Export, Launch-Bereitschaft und 32 Store-Sprachversionen" width="100%" />
</p>

## Direkt aus ShipApp exportierte Beispiel-Assets

### App-Store-Screenshots — iPhone 6,3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/de/output-screenshots.png" alt="Aus ShipApp exportierte Beispiel-Screenshots für iPhone 6,3 Zoll im App Store" width="100%" />
</p>

### Google-Play-Funktionsgrafik (`1024 × 500 px`, Hilfslinien für den sicheren Bereich automatisch ausgeblendet)
<p align="center">
  <img src="../images/de/output-feature-graphic.png" alt="Aus ShipApp exportierte Google-Play-Funktionsgrafik 1024x500" width="80%" />
</p>

## Wichtigste Funktionen

1. **Screenshot-Studio, 100+ Vorlagen & Drag-and-Drop-Canvas**
   - 1–10 Folien verwalten: hinzufügen, duplizieren, **per Drag & Drop neu anordnen** und löschen; die linke Seitenleiste wechselt zwischen `Folien | Vorlagen (100+)`.
   - Die mittlere Modusleiste schaltet zwischen `Editor | App Store | Play | 100+ Vorlagen` um und bietet ein schwebendes Zoom-HUD (`Einpassen / +/-`) sowie einen Umschalter zum Verschieben von Rahmen.
   - **100 integrierte Vorlagen** in **10 Kategorien** (`Fintech`, `Soziales`, `Produktivität`, `KI & Technik`, `E-Commerce`, `Gesundheit`, `Gaming`, `Bildung`, `Reisen & Essen`, `Minimal & Luxus`) mit Suche, Dunkel-/Hell-Filtern und **8 Hintergrundmustern** (`Keine`, `Punkte`, `Streifen`, `Ringe`, `Kugeln`, `Welle`, `Geteilt`, `Leuchtraster`).
   - **Eigene Vorlagen**: jede Folie als wiederverwendbare Vorlage speichern oder beliebige Presets duplizieren (gespeichert in `.shipapp.json` und `~/.config/shipapp/custom_templates.json`).
   - **Drag & Drop im Canva-Stil**: Vorlagen direkt auf die Zeichenfläche oder auf Folienkarten ziehen; **9 Overlay-Elemente** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) aus dem Tab **`Ebenen`** exakt an die gewünschte Position ziehen; Textblöcke, Geräterahmen und Overlays mit **magnetischen Zentrierungs-Hilfslinien** verschieben und schnell löschen.
   - **8 schematische Layouts** (`Text oben`, `Text unten`, `Zentriert`, `Links geneigt`, `Rechts geneigt`, `Links geteilt`, `Rechts geteilt`, `Hero-Einblick`) mit iPhone Dynamic Island, Android Punch-Hole, iPad/Tablet und **rahmenlosem** Modus.
   - Vollton-, linearer Verlaufs- und Mesh-Glow-Hintergrund mit `ColorSelect` sowie Bildimport per Drag & Drop für **PNG / JPG / WebP**.
2. **Google-Play-Funktionsgrafik-Studio (`1024 × 500`)**
   - 3 visuelle Banner-Layoutkarten, Ein-Klick-Farbabgleich mit Folie 1, mehrzeiliges `Textarea`, `ColorSelect` und direkter Screenshot-Import per Drag & Drop.
   - Die Hilfslinien für den sicheren Bereich (Safe Zone) sind **nur in der Vorschau sichtbar** und werden beim Export automatisch ausgeblendet.
3. **App-Icon-Paket-Generator**
   - PNG-, JPG-, WebP- oder **SVG**-Quelldateien (`resvg`) per Drag & Drop ablegen oder auswählen.
   - Sofortvorschau in 5 Masken (`iOS Squircle`, `App Store Rohformat`, `Google Play`, `Android Rund`, `Adaptive Vordergrundebene`), **iOS-Homescreen- & Google-Play-Store-Mockups** sowie Lesbarkeitsstreifen für kleine Größen.
   - Exporte:
     - `icons/app_store/AppStore_1024x1024.png` (24-Bit-RGB-PNG, kein Alpha-Kanal)
     - `icons/google_play/PlayStore_512x512.png` (32-Bit-RGBA-PNG, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` mit Xcode-`Contents.json` (18 Größen)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Mehrsprachigkeit: 32 gängige Store-Sprachversionen & Multi-Script-/RTL-Rendering**
   - Unterstützt **32 gängige Locales für App Store Connect & Google Play Console** (`en-US` als Standard, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) sowie benutzerdefinierte BCP-47-Tags.
   - **5 regionale Pakete per Klick**: `Global Top 5`, `Amerika`, `Südostasien`, `Europa`, `Ostasien`.
   - Starttexte pro Sprachversion, **Fastlane-iOS/Play-Code-Zuordnung**, Folien-Abdeckungsmatrix und sprachspezifische Screenshot-Überschreibungen.
   - Automatische Auswahl von Systemschriftarten für **CJK**, **Thai**, **Devanagari**, **Griechisch**, **Kyrillisch** und **Vietnamesisch** sowie automatische **RTL**-Ausrichtung für **Arabisch** (`ar`) und **Hebräisch** (`he`).
5. **Automatisierter Konformitätsprüfer & Launch-Bereitschaft**
   - Banner zur Launch-Bereitschaft mit Filtern `Alle / Fehler / Warnung / Bestanden` sowie binären Header-Prüfungen nach dem Export (Abmessungen, RGB8-/RGBA8-Alpha-Kanäle, Dateigrößenlimits, Quellbildpfade).
   - Schreibt `validation_report.json` direkt neben die exportierten Assets.
6. **Standard / Fastlane (`deliver` & `supply`) / Beides + ZIP-Export**
   - Echtzeit-Fortschrittsbalken für den Export direkt im Export-Tab.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` und `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Optionales Archiv `<app>_store_assets.zip`.
7. **Desktop-Studio-UX: 20 UI-Sprachen (Standard: Englisch), Rückgängig/Wiederholen, Tastenkürzel, Statusleiste & Designs**
   - **20 Studio-UI-Sprachen** (Standard: **Englisch**) über ein dreispaltiges Header-Popover mit Live-Aktualisierung von Platzhaltern und dauerhafter Speicherung: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Begrenztes **Rückgängig / Wiederholen** mit Gruppierung von Tastatureingaben (`Strg/Cmd+Z`, `Strg/Cmd+Shift+Z` / `Strg/Cmd+Y`).
   - Tastenkürzel: `Cmd/Strg+S` (Speichern), `Cmd/Strg+Shift+S` (Speichern unter), `Cmd/Strg+O` (Öffnen), `Cmd/Strg+E` (Exportieren), `Cmd/Strg+N` (Neue Folie), `Cmd/Strg+D` (Folie duplizieren), `Cmd/Strg+1..4` (Tabs), `Cmd/Strg+=/- /0` (Zoom).
   - Untere Statusleiste mit Projektdatei / Änderungsstatus, Sprachversion, Zielspezifikation, Verlaufstiefe (Undo) und Konformitätsabzeichen.
   - Sofortiger Umschalter zwischen **Dunkel- und Hell-Design**.
8. **MCP-Server für Google Play Console & Apple App Store Connect (`shipapp-mcp`)**
   - Reiner Rust-Headless-Server für das **Model Context Protocol (MCP)** über stdio (`rustls`, `ring` RS256, `p256` ES256 — ohne OpenSSL- oder GUI-Abhängigkeiten), ausgeliefert sowohl als `shipapp-mcp` als auch über `shipapp mcp`.
   - Stellt **36 Tools**, **3 Ressourcen** und **3 Prompts** bereit für die Google Play Android Publisher API v3 (Edits, Store-Einträge, Uploads von Screenshots/Icons/Funktionsgrafiken, Tracks, AAB-Bundles, Bewertungen), die Apple App Store Connect API v1 (Apps, Versionen, Lokalisierungen, dreistufige Screenshot-Uploads mit MD5-Prüfung, Builds, TestFlight-Beta-Gruppen, Bewertungen, Review-Einreichungen) sowie ShipApp-Brücken für Validierung, Export und Synchronisierung.
   - Sichere Standardwerte: nicht bestätigte Edits (`commit=false`), Dry-Run-Asset-Sync (`dry_run=true`), Entwürfe für App-Review-Einreichungen (`confirm_submit=false`), keine Protokollierung von Geheimnissen und keine Weiterleitung von Bearer-Tokens an vorsignierte Apple-Upload-URLs. Siehe **[docs/MCP.md](../MCP.md)** für die vollständige Einrichtung und Client-Konfigurationen.

## Store-Asset-Spezifikationen 2026

| Plattform | Zielgerät / Typ | Abmessungen | Exportformat |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6,3" Dynamic Island *(erforderlich)* | `1206 × 2622` | 24-Bit-RGB-PNG / JPEG (kein Alpha) |
| Apple App Store | iPhone 6,9" Pro Max | `1320 × 2868` | 24-Bit-RGB-PNG / JPEG (kein Alpha) |
| Apple App Store | iPhone 6,5" Face ID | `1284 × 2778` | 24-Bit-RGB-PNG / JPEG (kein Alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-Bit-RGB-PNG / JPEG (kein Alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-Bit-RGB-PNG / JPEG (kein Alpha) |
| Google Play | Smartphone Hochformat *(erforderlich, 2–8 Bilder)* | `1080 × 1920` | 24-Bit-RGB-PNG / JPEG (`<= 8 MB`) |
| Google Play | Smartphone Querformat | `1920 × 1080` | 24-Bit-RGB-PNG / JPEG (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-Bit-RGB-PNG / JPEG (`<= 8 MB`) |
| Google Play | Funktionsgrafik (Feature Graphic) | `1024 × 500` | 24-Bit-RGB-PNG / JPEG (kein Alpha) |
| Store-Icons | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (kein Alpha) / RGBA8 (`<= 1024 KB`) |

## Systemanforderungen

- **Rust**-Toolchain (Edition 2024, getestet mit `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Desktopentwicklung mit C++).

## Verwendung

### GPUI-Desktop-Studio starten
```bash
cargo run
```

### Headless-CLI für CI/CD
```bash
# Demo-Projekt erstellen (Standard: Englisch en-US, mit vietnamesischer Beispielübersetzung)
cargo run -- init-demo ./demo.shipapp.json

# Gegen die App-Store- & Google-Play-Regeln 2026 validieren (unterstützt alle 20 UI-Sprachcodes)
cargo run -- validate ./demo.shipapp.json --lang en

# Vollständiges Asset-Paket exportieren (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane-Integration:
- **iOS (`deliver`)**: `screenshots_path` auf `<out>/fastlane/screenshots` setzen.
- **Android (`supply`)**: `metadata_path` auf `<out>/fastlane/metadata/android` setzen.

### MCP-Server-Schnellstart (`shipapp-mcp`)
```bash
# Headless-MCP-Binary kompilieren (ohne GUI-Abhängigkeiten)
cargo build -p shipapp-mcp --release

# Zugangsdaten für Google Play & App Store Connect sicher validieren (ohne Ausgabe von Geheimnissen)
./target/release/shipapp-mcp --check-auth

# stdio-MCP-Server starten (eigenständig oder über das Haupt-Binary)
./target/release/shipapp-mcp
# oder: cargo run -- mcp
```

Die vollständige Einrichtungsanleitung, Umgebungsvariablen, Konfigurationen für Antigravity/Claude/Cursor/VS Code sowie die Referenz aller 36 Tools befinden sich in **[docs/MCP.md](../MCP.md)**.

## Tests

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & Release)

Zwei automatisierte Workflows erstellen Builds für **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)** und **Linux (x64)** auf **4 parallelen Runnern**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: Läuft bei Pushes auf `main`, bei Pull Requests und über `workflow_dispatch`.
  - `lint-and-test`: führt `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` und `cargo test -p shipapp-app --locked` aus.
  - `build`: kompiliert Release-Binaries für `shipapp` und `shipapp-mcp` auf `macos-15-intel` (ARM64 + x86_64 mit `lipo -archs`), `windows-latest` und `ubuntu-latest`, führt CLI- sowie `--check-auth`-Smoke-Tests aus und lädt Archive inklusive `.sha256`-Prüfsummen hoch.
  - Unterstützt den `workflow_dispatch`-Parameter `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: Läuft bei `v*`-Tags (oder `workflow_dispatch`), paketiert `shipapp`- und `shipapp-mcp`-Archive mit `SHA256SUMS.txt` und veröffentlicht ein **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Workspace-Architektur

- `crates/shipapp-core`: Projektmodell (`.shipapp.json`), Store-Spezifikationen 2026, UI-Lokalisierung in 20 Sprachen (Standard: Englisch), 32 Store-Sprachversionen, 100+ Vorlagen, CPU-Renderer (`tiny-skia` + `cosmic-text` + `resvg`), Konformitätsprüfer sowie Batch-Exporter/ZIP.
- `crates/shipapp-mcp`: Headless-MCP-stdio-Server (`shipapp-mcp`) für die Google Play Android Publisher API v3, die Apple App Store Connect API v1 und ShipApp-Asset-Sync-Brücken (reines Rust: `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: GPUI-Desktop-Studio (`gpui-kit`) + CLI (`clap`, inklusive `shipapp mcp`).
