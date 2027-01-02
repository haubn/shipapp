<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Studio per App Store e Google Play su GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · **Italiano** · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Guida utente — Documentazione illustrata passo dopo passo](../guides/USER_GUIDE.it.md)**

**ShipApp** è uno studio desktop multipiattaforma scritto in Rust basato su **GPUI 0.3 / GPUI Kit 1.2** (oltre a una CLI headless e a un **server MCP**) che genera, valida e pubblica pacchetti completi di asset per **Apple App Store Connect** e **Google Play Console** (dimensioni 2026).

<p align="center">
  <img src="../images/it/studio-screenshots.png" alt="ShipApp — Studio Screenshot su GPUI" width="100%" />
</p>

## Interfaccia dello Studio

| Galleria con oltre 100 modelli e design personalizzati (Drag & Drop) | Anteprima Storefront (App Store / Google Play) |
| :---: | :---: |
| ![Galleria con oltre 100 modelli](../images/it/studio-templates.png) | ![Anteprima Storefront](../images/it/studio-storefront.png) |

| Studio Feature Graphic (`1024 × 500`) | Pacchetto icone app e mockup reali |
| :---: | :---: |
| ![Studio Feature Graphic](../images/it/studio-feature-graphic.png) | ![Pacchetto icone app](../images/it/studio-icon-pack.png) |

### Esportazione, idoneità al lancio e 32 lingue dello store
<p align="center">
  <img src="../images/it/studio-export.png" alt="Esportazione, idoneità al lancio e 32 lingue dello store" width="100%" />
</p>

## Asset di esempio esportati direttamente da ShipApp

### Screenshot per App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/it/output-screenshots.png" alt="Screenshot di esempio per App Store iPhone 6.3 esportati da ShipApp" width="100%" />
</p>

### Feature Graphic per Google Play (`1024 × 500 px`, guide safe-zone nascoste automaticamente)
<p align="center">
  <img src="../images/it/output-feature-graphic.png" alt="Feature Graphic per Google Play 1024x500 esportata da ShipApp" width="80%" />
</p>

## Funzionalità principali

1. **Studio Screenshot, oltre 100 modelli e canvas Drag & Drop**
   - Gestisci da 1 a 10 slide: aggiungi, duplica, **riordina con drag-and-drop** ed elimina; la barra laterale sinistra consente di passare tra `Slides | Presets (100+)`.
   - La barra centrale della modalità permette di passare tra `Editor | App Store | Play | 100+ Presets` con HUD di zoom flottante (`Fit / +/-`) e pulsante per il trascinamento della cornice.
   - **100 modelli integrati** suddivisi in **10 categorie** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) con ricerca, filtri scuro/chiaro e **8 pattern di sfondo** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Modelli personalizzati**: salva qualsiasi slide come modello riutilizzabile o duplica qualsiasi preset (salvati in `.shipapp.json` e `~/.config/shipapp/custom_templates.json`).
   - **Drag & Drop in stile Canva**: trascina i modelli sul canvas o sulle schede delle slide; trascina **9 elementi sovrapposti** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) dalla scheda **`Layers`** direttamente alle coordinate esatte; sposta blocchi di testo, cornici dei dispositivi e overlay con **guide magnetiche di aggancio al centro** ed eliminazione rapida.
   - **8 layout schematici** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) con iPhone Dynamic Island, Android punch-hole, iPad/Tablet e modalità **Senza cornice** (Frameless).
   - Sfondi a tinta unita, gradiente lineare e Mesh Glow con `ColorSelect` e importazione di immagini **PNG / JPG / WebP** tramite drag-and-drop.
2. **Studio Feature Graphic per Google Play (`1024 × 500`)**
   - 3 schede di layout visivo per banner, sincronizzazione colori in un clic dalla Slide 1, `Textarea` multiriga, `ColorSelect` e importazione diretta degli screenshot tramite drag-and-drop.
   - Le guide della safe-zone sono **solo per l'anteprima** e vengono nascoste automaticamente durante l'esportazione.
3. **Generatore pacchetto icone app**
   - Trascina e rilascia o seleziona file sorgente PNG / JPG / WebP / **SVG** (`resvg`).
   - Anteprima istantanea su 5 maschere (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **mockup della schermata Home di iOS e del Google Play Store**, e striscia di leggibilità per le dimensioni ridotte.
   - Esportazioni:
     - `icons/app_store/AppStore_1024x1024.png` (PNG RGB a 24 bit, senza canale alfa)
     - `icons/google_play/PlayStore_512x512.png` (PNG RGBA a 32 bit, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` con `Contents.json` per Xcode (18 dimensioni)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Multilingua: 32 lingue popolari per gli store e rendering multi-script / RTL**
   - Supporta **32 lingue popolari di App Store Connect e Google Play Console** (`en-US` predefinito, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) oltre a tag BCP-47 personalizzati.
   - **5 pacchetti regionali con un clic**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Testi iniziali per ciascuna lingua, **mappatura dei codici Fastlane iOS/Play**, matrice di copertura delle slide e sostituzione degli screenshot per singola lingua.
   - Selezione automatica dei font di sistema per **CJK**, **thailandese**, **devanagari**, **greco**, **cirillico**, **vietnamita**, più allineamento **RTL** automatico per **arabo** (`ar`) ed **ebraico** (`he`).
5. **Validatore di conformità automatizzato e idoneità al lancio**
   - Banner di idoneità al lancio con filtri `All / Error / Warn / Pass` e controlli degli header binari post-esportazione (dimensioni, canali alfa RGB8/RGBA8, limiti in byte, percorsi delle immagini sorgente).
   - Genera `validation_report.json` insieme agli asset esportati.
6. **Esportazione Standard / Fastlane (`deliver` e `supply`) / Entrambe + ZIP**
   - Barra di avanzamento dell'esportazione in tempo reale nella scheda Esportazione.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` e `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Archivio `<app>_store_assets.zip` opzionale.
7. **UX dello studio desktop: 20 lingue dell'interfaccia (inglese predefinito), Annulla/Ripeti, scorciatoie, barra di stato e temi**
   - **20 lingue dell'interfaccia dello Studio** (**inglese** predefinito) tramite un popover a 3 colonne nell'intestazione con aggiornamento in tempo reale dei segnaposto e persistenza: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Cronologia limitata di **Annulla / Ripeti** con raggruppamento della digitazione (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Scorciatoie: `Cmd/Ctrl+S` (Salva), `Cmd/Ctrl+Shift+S` (Salva con nome), `Cmd/Ctrl+O` (Apri), `Cmd/Ctrl+E` (Esporta), `Cmd/Ctrl+N` (Nuova slide), `Cmd/Ctrl+D` (Duplica slide), `Cmd/Ctrl+1..4` (Schede), `Cmd/Ctrl+=/- /0` (Zoom).
   - Barra di stato inferiore che mostra il file di progetto / lo stato delle modifiche non salvate, la lingua, le specifiche del target, la profondità della cronologia di annullamento e il badge di conformità.
   - Selettore istantaneo **Tema scuro / chiaro**.
8. **Server MCP per Google Play Console e Apple App Store Connect (`shipapp-mcp`)**
   - Server **Model Context Protocol (MCP)** stdio headless scritto in puro Rust (`rustls`, `ring` RS256, `p256` ES256 — nessuna dipendenza da OpenSSL o GUI), pacchettizzato sia come `shipapp-mcp` sia come `shipapp mcp`.
   - Espone **36 tool**, **3 risorse** e **3 prompt** per coprire Google Play Android Publisher API v3 (modifiche, schede dello store, caricamento di screenshot/icone/Feature Graphic, tracce, bundle AAB, recensioni), Apple App Store Connect API v1 (app, versioni, localizzazioni, caricamento di screenshot in 3 passaggi con verifica MD5, build, gruppi beta TestFlight, recensioni, invii per la revisione) e i bridge ShipApp di validazione/esportazione/sincronizzazione.
   - Impostazioni predefinite sicure: modifiche non confermate (`commit=false`), sincronizzazione asset in modalità simulazione (`dry_run=true`), invii in bozza per App Review (`confirm_submit=false`), nessuna scrittura di segreti nei log e nessun inoltro del token Bearer verso gli URL di caricamento pre-firmati di Apple. Consulta **[docs/MCP.md](../MCP.md)** per la configurazione completa e le configurazioni dei client.

## Specifiche degli asset per gli store 2026

| Piattaforma | Target | Dimensioni | Formato di esportazione |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(obbligatorio)* | `1206 × 2622` | PNG RGB 24 bit / JPEG (senza alfa) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG RGB 24 bit / JPEG (senza alfa) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG RGB 24 bit / JPEG (senza alfa) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG RGB 24 bit / JPEG (senza alfa) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG RGB 24 bit / JPEG (senza alfa) |
| Google Play | Smartphone verticale *(obbligatorio 2–8 immagini)* | `1080 × 1920` | PNG RGB 24 bit / JPEG (`<= 8 MB`) |
| Google Play | Smartphone orizzontale | `1920 × 1080` | PNG RGB 24 bit / JPEG (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG RGB 24 bit / JPEG (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | PNG RGB 24 bit / JPEG (senza alfa) |
| Icone dello store | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (senza alfa) / RGBA8 (`<= 1024 KB`) |

## Requisiti di sistema

- Toolchain **Rust** (edizione 2024, testata con `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Sviluppo di applicazioni desktop con C++).

## Utilizzo

### Avvio dello studio desktop GPUI
```bash
cargo run
```

### CLI headless per CI/CD
```bash
# Genera un progetto demo (inglese en-US predefinito, con traduzione di esempio in VI)
cargo run -- init-demo ./demo.shipapp.json

# Valida rispetto alle regole 2026 di App Store e Google Play (supporta tutti i 20 codici lingua dell'interfaccia)
cargo run -- validate ./demo.shipapp.json --lang en

# Esporta il pacchetto completo di asset (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Integrazione con Fastlane:
- **iOS (`deliver`)**: imposta `screenshots_path` su `<out>/fastlane/screenshots`.
- **Android (`supply`)**: imposta `metadata_path` su `<out>/fastlane/metadata/android`.

### Avvio rapido del server MCP (`shipapp-mcp`)
```bash
# Compila il binario MCP headless (nessuna dipendenza GUI)
cargo build -p shipapp-mcp --release

# Valida in sicurezza le credenziali di Google Play e App Store Connect (nessun segreto stampato)
./target/release/shipapp-mcp --check-auth

# Avvia il server MCP stdio (autonomo o tramite il binario principale)
./target/release/shipapp-mcp
# oppure: cargo run -- mcp
```

Le istruzioni complete di configurazione, le variabili d'ambiente, le configurazioni per Antigravity/Claude/Cursor/VS Code e la documentazione dei 36 tool si trovano in **[docs/MCP.md](../MCP.md)**.

## Test

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI e Release)

Due workflow automatizzati compilano per **macOS (ARM64 e Intel)**, **Windows (x64 & ARM64)** e **Linux (x64)** su **4 runner paralleli**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: viene eseguito ai push su `main`, sulle Pull Request e tramite `workflow_dispatch`.
  - `lint-and-test`: esegue `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` e `cargo test -p shipapp-app --locked`.
  - `build`: compila i binari di release sia per `shipapp` sia per `shipapp-mcp` su `macos-15-intel` (ARM64 + x86_64 con `lipo -archs`), `windows-latest` e `ubuntu-latest`, esegue gli smoke test della CLI e `--check-auth`, e carica gli archivi con checksum `.sha256`.
  - Supporta l'input `macos_runner` per `workflow_dispatch` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: viene eseguito sui tag `v*` (o tramite `workflow_dispatch`), impacchetta gli archivi di `shipapp` + `shipapp-mcp` con `SHA256SUMS.txt` e pubblica una **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Architettura del workspace

- `crates/shipapp-core`: modello di progetto (`.shipapp.json`), specifiche store 2026, internazionalizzazione UI in 20 lingue (inglese predefinito), 32 lingue per gli store, oltre 100 modelli, renderer CPU (`tiny-skia` + `cosmic-text` + `resvg`), validatore di conformità ed esportatore batch/ZIP.
- `crates/shipapp-mcp`: server MCP stdio headless (`shipapp-mcp`) per Google Play Android Publisher API v3, Apple App Store Connect API v1 e i bridge di sincronizzazione asset di ShipApp (in puro Rust: `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: studio desktop GPUI (`gpui-kit`) + CLI (`clap`, incluso `shipapp mcp`).
