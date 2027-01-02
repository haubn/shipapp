<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Studio dla App Store i Google Play oparte na GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · **Polski** · [Bahasa Melayu](README.ms.md)

📖 **[Podręcznik użytkownika — Ilustrowana instrukcja krok po kroku](../guides/USER_GUIDE.pl.md)**

**ShipApp** to wieloplatformowe studio desktopowe napisane w języku Rust z użyciem **GPUI 0.3 / GPUI Kit 1.2** (wraz z CLI w trybie headless i **serwerem MCP**), które generuje, waliduje i publikuje kompletne pakiety zasobów dla **Apple App Store Connect** oraz **Google Play Console** (wymiary na rok 2026).

<p align="center">
  <img src="../images/pl/studio-screenshots.png" alt="ShipApp — Studio zrzutów ekranu na GPUI" width="100%" />
</p>

## Interfejs studia

| Galeria 100+ szablonów i własne projekty (przeciągnij i upuść) | Podgląd strony w sklepie (App Store / Google Play) |
| :---: | :---: |
| ![Galeria 100+ szablonów](../images/pl/studio-templates.png) | ![Podgląd strony w sklepie](../images/pl/studio-storefront.png) |

| Studio grafiki promocyjnej (Feature Graphic, `1024 × 500`) | Pakiet ikon aplikacji i realistyczne makiety |
| :---: | :---: |
| ![Studio grafiki promocyjnej](../images/pl/studio-feature-graphic.png) | ![Pakiet ikon aplikacji](../images/pl/studio-icon-pack.png) |

### Eksport, gotowość do publikacji i 32 lokalizacje sklepów
<p align="center">
  <img src="../images/pl/studio-export.png" alt="Eksport, gotowość do publikacji i 32 lokalizacje sklepów" width="100%" />
</p>

## Przykładowe zasoby wyeksportowane bezpośrednio z ShipApp

### Zrzuty ekranu App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/pl/output-screenshots.png" alt="Przykładowe zrzuty ekranu App Store dla iPhone 6.3 wyeksportowane przez ShipApp" width="100%" />
</p>

### Grafika promocyjna Google Play (`1024 × 500 px`, linie strefy bezpiecznej automatycznie ukryte)
<p align="center">
  <img src="../images/pl/output-feature-graphic.png" alt="Grafika promocyjna Google Play 1024x500 wyeksportowana przez ShipApp" width="80%" />
</p>

## Najważniejsze funkcje

1. **Studio zrzutów ekranu, ponad 100 szablonów i płótno „przeciągnij i upuść”**
   - Zarządzanie 1–10 slajdami: dodawanie, duplikowanie, **zmiana kolejności metodą przeciągnij i upuść** oraz usuwanie; lewy pasek boczny przełącza między `Slides | Presets (100+)`.
   - Środkowy pasek trybów przełącza między `Editor | App Store | Play | 100+ Presets` i zawiera pływający HUD powiększenia (`Fit / +/-`) oraz przełącznik przeciągania ramki.
   - **100 wbudowanych szablonów** w **10 kategoriach** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) z wyszukiwaniem, filtrami motywu ciemnego/jasnego oraz **8 wzorami tła** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Własne szablony**: zapisz dowolny slajd jako szablon wielokrotnego użytku lub zduplikuj dowolny preset (zapisywane w `.shipapp.json` oraz `~/.config/shipapp/custom_templates.json`).
   - **Przeciąganie i upuszczanie w stylu Canva**: przeciągaj szablony na płótno lub karty slajdów; przeciągaj **9 elementów nakładkowych** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) z zakładki **`Layers`** dokładnie w wybrane współrzędne; przesuwaj bloki tekstu, ramki urządzeń i nakładki z **magnetycznym przyciąganiem do linii środkowych** oraz szybkim usuwaniem.
   - **8 układów schematycznych** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) z trybami iPhone Dynamic Island, Android z wycięciem punch-hole, iPad/Tablet oraz **bezramkowym** (`Frameless`).
   - Tła jednolite, gradient liniowy oraz Mesh Glow z `ColorSelect` i importem obrazów **PNG / JPG / WebP** metodą przeciągnij i upuść.
2. **Studio grafiki promocyjnej Google Play (Feature Graphic, `1024 × 500`)**
   - 3 wizualne karty układów banera, synchronizacja kolorów ze slajdem 1 jednym kliknięciem, wielowierszowe pole `Textarea`, `ColorSelect` oraz bezpośredni import zrzutów ekranu metodą przeciągnij i upuść.
   - Linie strefy bezpiecznej (Safe-Zone Guides) są widoczne **wyłącznie w podglądzie** i automatycznie ukrywane podczas eksportu.
3. **Generator pakietu ikon aplikacji**
   - Przeciągnij i upuść lub wybierz plik źródłowy PNG / JPG / WebP / **SVG** (`resvg`).
   - Natychmiastowy podgląd na 5 maskach (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **makietach ekranu głównego iOS i Google Play Store** oraz pasku czytelności w małych rozmiarach.
   - Eksportuje:
     - `icons/app_store/AppStore_1024x1024.png` (24-bitowy RGB PNG, bez kanału alfa)
     - `icons/google_play/PlayStore_512x512.png` (32-bitowy RGBA PNG, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` z plikiem Xcode `Contents.json` (18 rozmiarów)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Wielojęzyczność: 32 popularne lokalizacje sklepów oraz renderowanie wielu pism i RTL**
   - Obsługuje **32 popularne lokalizacje App Store Connect i Google Play Console** (domyślnie `en-US`, a także `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) oraz własne tagi BCP-47.
   - **5 pakietów regionalnych jednym kliknięciem**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Gotowe teksty startowe dla każdej lokalizacji, **mapowanie kodów Fastlane dla iOS/Play**, macierz pokrycia slajdów oraz nadpisywanie zrzutów ekranu dla konkretnych lokalizacji.
   - Automatyczny wybór czcionek systemowych dla pism **CJK**, **tajskiego**, **dewanagari**, **greckiego**, **cyrylicy** i **wietnamskiego**, a także automatyczne wyrównanie **RTL** dla języka **arabskiego** (`ar`) i **hebrajskiego** (`he`).
5. **Automatyczny walidator zgodności i gotowości do publikacji**
   - Baner gotowości do publikacji (Launch Readiness) z filtrami `All / Error / Warn / Pass` oraz weryfikacją nagłówków binarnych po eksporcie (wymiary, kanały alfa RGB8/RGBA8, limity rozmiaru plików, ścieżki obrazów źródłowych).
   - Zapisuje `validation_report.json` obok wyeksportowanych zasobów.
6. **Eksport Standard / Fastlane (`deliver` i `supply`) / Oba + ZIP**
   - Pasek postępu eksportu w czasie rzeczywistym w zakładce eksportu.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` oraz `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Opcjonalne archiwum `<app>_store_assets.zip`.
7. **UX aplikacji desktopowej: 20 języków interfejsu (domyślnie angielski), cofanie/ponawianie, skróty, pasek stanu i motywy**
   - **20 języków interfejsu studia** (domyślnie **angielski**) dostępnych w 3-kolumnowym oknie wyskakującym w nagłówku, z aktualizacją tekstów zastępczych na żywo i zapisywaniem wyboru: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Ograniczona historia **cofania / ponawiania** (Undo / Redo) z grupowaniem wpisywanego tekstu (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Skróty klawiszowe: `Cmd/Ctrl+S` (Zapisz), `Cmd/Ctrl+Shift+S` (Zapisz jako), `Cmd/Ctrl+O` (Otwórz), `Cmd/Ctrl+E` (Eksportuj), `Cmd/Ctrl+N` (Nowy slajd), `Cmd/Ctrl+D` (Duplikuj slajd), `Cmd/Ctrl+1..4` (Zakładki), `Cmd/Ctrl+=/- /0` (Powiększenie).
   - Dolny pasek stanu prezentujący plik projektu / stan niezapisanych zmian, lokalizację, docelową specyfikację, głębokość historii cofania oraz plakietkę zgodności.
   - Natychmiastowy przełącznik motywu **Ciemny / Jasny**.
8. **Serwer MCP dla Google Play Console i Apple App Store Connect (`shipapp-mcp`)**
   - Czysto rustowy serwer stdio **Model Context Protocol (MCP)** w trybie headless (`rustls`, `ring` RS256, `p256` ES256 — bez zależności od OpenSSL czy GUI), dostępny zarówno jako `shipapp-mcp`, jak i `shipapp mcp`.
   - Udostępnia **36 narzędzi**, **3 zasoby** i **3 prompty** obejmujące Google Play Android Publisher API v3 (edycje, opisy w sklepie, przesyłanie zrzutów ekranu / ikon / grafiki promocyjnej, ścieżki wydań, pakiety AAB, opinie), Apple App Store Connect API v1 (aplikacje, wersje, lokalizacje, 3-etapowe przesyłanie zrzutów ekranu z weryfikacją MD5, kompilacje, grupy beta TestFlight, opinie, zgłoszenia do weryfikacji) oraz pomosty walidacji / eksportu / synchronizacji ShipApp.
   - Bezpieczne ustawienia domyślne: niezatwierdzone edycje (`commit=false`), próbna synchronizacja zasobów (`dry_run=true`), szkice zgłoszeń do App Review (`confirm_submit=false`), brak logowania sekretów oraz brak przekazywania tokenu Bearer do wstępnie podpisanych adresów URL Apple do przesyłania plików. Pełna instrukcja konfiguracji i przykłady dla klientów znajdują się w **[docs/MCP.md](../MCP.md)**.

## Specyfikacje zasobów sklepów 2026

| Platforma | Cel | Wymiary | Format eksportu |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(wymagany)* | `1206 × 2622` | 24-bitowy RGB PNG / JPEG (bez kanału alfa) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-bitowy RGB PNG / JPEG (bez kanału alfa) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-bitowy RGB PNG / JPEG (bez kanału alfa) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-bitowy RGB PNG / JPEG (bez kanału alfa) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-bitowy RGB PNG / JPEG (bez kanału alfa) |
| Google Play | Telefon — pionowo *(wymagane 2–8 obrazów)* | `1080 × 1920` | 24-bitowy RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Telefon — poziomo | `1920 × 1080` | 24-bitowy RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-bitowy RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Grafika promocyjna (Feature Graphic) | `1024 × 500` | 24-bitowy RGB PNG / JPEG (bez kanału alfa) |
| Ikony sklepów | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (bez kanału alfa) / RGBA8 (`<= 1024 KB`) |

## Wymagania systemowe

- Łańcuch narzędzi **Rust** (edycja 2024, testowano z `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Tworzenie aplikacji klasycznych w języku C++).

## Użycie

### Uruchomienie desktopowego studia GPUI
```bash
cargo run
```

### CLI w trybie headless dla CI/CD
```bash
# Wygeneruj projekt demonstracyjny (domyślnie angielski en-US, z przykładowym tłumaczeniem VI)
cargo run -- init-demo ./demo.shipapp.json

# Zwaliduj pod kątem zasad App Store i Google Play na 2026 r. (obsługuje kody wszystkich 20 języków interfejsu)
cargo run -- validate ./demo.shipapp.json --lang en

# Wyeksportuj pełny pakiet zasobów (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Integracja z Fastlane:
- **iOS (`deliver`)**: ustaw `screenshots_path` na `<out>/fastlane/screenshots`.
- **Android (`supply`)**: ustaw `metadata_path` na `<out>/fastlane/metadata/android`.

### Szybki start serwera MCP (`shipapp-mcp`)
```bash
# Zbuduj plik binarny MCP w trybie headless (bez zależności GUI)
cargo build -p shipapp-mcp --release

# Bezpiecznie zweryfikuj poświadczenia Google Play i App Store Connect (bez wypisywania sekretów)
./target/release/shipapp-mcp --check-auth

# Uruchom serwer MCP stdio (samodzielnie lub przez główny plik binarny)
./target/release/shipapp-mcp
# lub: cargo run -- mcp
```

Pełna instrukcja konfiguracji, zmienne środowiskowe, pliki konfiguracyjne dla Antigravity/Claude/Cursor/VS Code oraz dokumentacja 36 narzędzi znajdują się w **[docs/MCP.md](../MCP.md)**.

## Testowanie

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI i wydania)

Dwa zautomatyzowane przepływy pracy budują wersje dla **macOS (ARM64 i Intel)**, **Windows (x64 & ARM64)** oraz **Linux (x64)** na **4 równoległych runnerach**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: Uruchamiany przy wypchnięciach (push) do `main`, Pull Requestach oraz `workflow_dispatch`.
  - `lint-and-test`: uruchamia `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` oraz `cargo test -p shipapp-app --locked`.
  - `build`: kompiluje wydania binarne dla `shipapp` i `shipapp-mcp` na `macos-15-intel` (ARM64 + x86_64 z użyciem `lipo -archs`), `windows-latest` oraz `ubuntu-latest`, uruchamia testy dymne (smoke tests) CLI i `--check-auth`, a następnie przesyła archiwa z sumami kontrolnymi `.sha256`.
  - Obsługuje parametr wejściowy `workflow_dispatch` o nazwie `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: Uruchamiany na tagach `v*` (lub przez `workflow_dispatch`), pakuje archiwa `shipapp` + `shipapp-mcp` wraz z `SHA256SUMS.txt` i publikuje **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Architektura przestrzeni roboczej

- `crates/shipapp-core`: Model projektu (`.shipapp.json`), specyfikacje sklepów na 2026 r., wielojęzyczność interfejsu w 20 językach (domyślnie angielski), 32 lokalizacje sklepów, ponad 100 szablonów, renderer CPU (`tiny-skia` + `cosmic-text` + `resvg`), walidator zgodności oraz eksporter wsadowy / ZIP.
- `crates/shipapp-mcp`: Serwer stdio MCP w trybie headless (`shipapp-mcp`) dla Google Play Android Publisher API v3, Apple App Store Connect API v1 oraz pomosty synchronizacji zasobów ShipApp (czysty Rust: `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: Desktopowe studio GPUI (`gpui-kit`) + CLI (`clap`, w tym `shipapp mcp`).
