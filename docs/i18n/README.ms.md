<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Studio App Store & Google Play pada GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · **Bahasa Melayu**

📖 **[Panduan Pengguna — Dokumentasi Bergambar Langkah demi Langkah](../guides/USER_GUIDE.ms.md)**

**ShipApp** ialah studio desktop Rust merentas platform yang dibina dengan **GPUI 0.3 / GPUI Kit 1.2** (serta CLI headless dan **pelayan MCP**) yang menjana, mengesahkan dan menerbitkan pakej aset lengkap untuk **Apple App Store Connect** dan **Google Play Console** (dimensi 2026).

<p align="center">
  <img src="../images/ms/studio-screenshots.png" alt="ShipApp — Studio Tangkapan Skrin pada GPUI" width="100%" />
</p>

## Antara Muka Studio

| Galeri 100+ Templat & Reka Bentuk Tersuai (Seret & Lepas) | Pratonton Gedung Aplikasi (App Store / Google Play) |
| :---: | :---: |
| ![Galeri 100+ Templat](../images/ms/studio-templates.png) | ![Pratonton Gedung Aplikasi](../images/ms/studio-storefront.png) |

| Studio Grafik Ciri (`1024 × 500`) | Pakej Ikon Aplikasi & Mockup Sebenar |
| :---: | :---: |
| ![Studio Grafik Ciri](../images/ms/studio-feature-graphic.png) | ![Pakej Ikon Aplikasi](../images/ms/studio-icon-pack.png) |

### Eksport, Kesediaan Pelancaran & 32 Lokal Gedung
<p align="center">
  <img src="../images/ms/studio-export.png" alt="Eksport, Kesediaan Pelancaran & 32 Lokal Gedung" width="100%" />
</p>

## Contoh Aset yang Dieksport Terus dari ShipApp

### Tangkapan Skrin App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/ms/output-screenshots.png" alt="Contoh tangkapan skrin App Store iPhone 6.3 yang dieksport oleh ShipApp" width="100%" />
</p>

### Grafik Ciri Google Play (`1024 × 500 px`, panduan zon selamat disembunyikan secara automatik)
<p align="center">
  <img src="../images/ms/output-feature-graphic.png" alt="Grafik Ciri Google Play 1024x500 yang dieksport oleh ShipApp" width="80%" />
</p>

## Ciri-ciri Utama

1. **Studio Tangkapan Skrin, 100+ Templat & Kanvas Seret-dan-Lepas**
   - Urus 1–10 slaid: tambah, pendua, **susun semula secara seret-dan-lepas** dan padam; bar sisi kiri bertukar antara `Slaid | Pratetap (100+)`.
   - Bar mod tengah bertukar antara `Editor | App Store | Play | 100+ Pratetap` dengan HUD zum terapung (`Muat / +/-`) dan togol seret bingkai.
   - **100 templat terbina dalam** merangkumi **10 kategori** (`Fintech`, `Sosial`, `Produktiviti`, `AI & Teknologi`, `E-Dagang`, `Kesihatan`, `Permainan`, `Pendidikan`, `Pelancongan & Makanan`, `Minimal & Mewah`) dengan carian, penapis gelap/cerah dan **8 corak latar belakang** (`Tiada`, `Titik`, `Jalur`, `Gelang`, `Orb`, `Ombak`, `Belah`, `Grid Bercahaya`).
   - **Templat Tersuai**: simpan mana-mana slaid sebagai templat boleh guna semula atau pendua mana-mana pratetap (disimpan secara kekal dalam `.shipapp.json` dan `~/.config/shipapp/custom_templates.json`).
   - **Seret & Lepas gaya Canva**: seret templat ke atas kanvas atau kad slaid; seret **9 elemen tindanan** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) dari tab **`Lapisan`** terus ke koordinat tepat; gerakkan blok teks, bingkai peranti dan tindanan dengan **panduan lekap tengah magnetik** serta pemadaman pantas.
   - **8 susun atur skematik** (`Teks Atas`, `Teks Bawah`, `Tengah`, `Condong Kiri`, `Condong Kanan`, `Belah Kiri`, `Belah Kanan`, `Intipan Hero`) dengan mod iPhone Dynamic Island, Android punch-hole, iPad/Tablet dan **Tanpa Bingkai**.
   - Latar belakang Pepejal, Gradien Linear dan Cahaya Mesh dengan `ColorSelect` serta import imej **PNG / JPG / WebP** secara seret-dan-lepas.
2. **Studio Grafik Ciri Google Play (`1024 × 500`)**
   - 3 kad susun atur sepanduk visual, penyegerakan warna satu klik daripada Slaid 1, `Textarea` berbilang baris, `ColorSelect` dan import tangkapan skrin secara seret-dan-lepas terus.
   - Panduan Zon Selamat adalah **untuk pratonton sahaja** dan disembunyikan secara automatik semasa eksport.
3. **Penjana Pakej Ikon Aplikasi**
   - Seret-dan-lepas atau semak imbas imej sumber PNG / JPG / WebP / **SVG** (`resvg`).
   - Pratonton segera merentas 5 topeng (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **mockup Skrin Utama iOS & Google Play Store** serta jalur ujian kebolehbacaan saiz kecil.
   - Eksport:
     - `icons/app_store/AppStore_1024x1024.png` (PNG RGB 24-bit, tanpa alfa)
     - `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32-bit, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` dengan `Contents.json` Xcode (18 saiz)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Pelbagai Bahasa: 32 Lokal Gedung Popular & Pemaparan Berbilang Skrip / RTL**
   - Menyokong **32 lokal popular App Store Connect & Google Play Console** (`en-US` lalai, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) serta tag BCP-47 tersuai.
   - **5 pakej serantau satu klik**: `Global Top 5`, `Amerika`, `Asia Tenggara`, `Eropah`, `Asia Timur`.
   - Teks permulaan bagi setiap lokal, **pemetaan kod Fastlane iOS/Play**, matriks liputan slaid dan penggantian tangkapan skrin mengikut lokal.
   - Pemilihan fon sistem secara automatik untuk **CJK**, **Thai**, **Devanagari**, **Greek**, **Cyrillic**, **Vietnam**, serta penjajaran **RTL** automatik untuk **bahasa Arab** (`ar`) dan **bahasa Ibrani** (`he`).
5. **Pengesah Pematuhan Automatik & Kesediaan Pelancaran**
   - Sepanduk Kesediaan Pelancaran dengan penapis `Semua / Ralat / Amaran / Lulus` dan semakan pengepala binari selepas eksport (dimensi, saluran alfa RGB8/RGBA8, had bait, laluan imej sumber).
   - Menulis `validation_report.json` bersama aset yang dieksport.
6. **Eksport Standard / Fastlane (`deliver` & `supply`) / Kedua-duanya + ZIP**
   - Bar kemajuan eksport masa nyata di dalam tab Eksport.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` dan `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Arkib pilihan `<app>_store_assets.zip`.
7. **UX Studio Desktop: 20 Bahasa UI (Lalai Bahasa Inggeris), Buat Asal/Buat Semula, Pintasan, Bar Status & Tema**
   - **20 bahasa UI Studio** (lalai **Bahasa Inggeris**) melalui pop timbul pengepala 3 lajur dengan kemas kini pemegang tempat secara langsung dan penyimpanan kekal: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - **Buat Asal / Buat Semula** terhad dengan penggabungan input penaipan (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Pintasan: `Cmd/Ctrl+S` (Simpan), `Cmd/Ctrl+Shift+S` (Simpan Sebagai), `Cmd/Ctrl+O` (Buka), `Cmd/Ctrl+E` (Eksport), `Cmd/Ctrl+N` (Slaid baharu), `Cmd/Ctrl+D` (Pendua slaid), `Cmd/Ctrl+1..4` (Tab), `Cmd/Ctrl+=/- /0` (Zum).
   - Bar Status bawah yang memaparkan fail projek / keadaan belum disimpan, lokal, spesifikasi sasaran, kedalaman buat asal dan lencana pematuhan.
   - Penukar **tema Gelap / Cerah** segera.
8. **Pelayan MCP untuk Google Play Console & Apple App Store Connect (`shipapp-mcp`)**
   - Pelayan stdio **Model Context Protocol (MCP)** headless Rust tulen (`rustls`, `ring` RS256, `p256` ES256 — sifar kebergantungan OpenSSL atau GUI) yang dibungkus sebagai `shipapp-mcp` dan `shipapp mcp`.
   - Mendedahkan **36 alat**, **3 sumber** dan **3 gesaan** yang merangkumi Google Play Android Publisher API v3 (suntingan, penyenaraian, muat naik tangkapan skrin/ikon/Grafik Ciri, trek, pakej AAB, ulasan), Apple App Store Connect API v1 (aplikasi, versi, penyetempatan, muat naik tangkapan skrin 3 langkah dengan pengesahan MD5, binaan, kumpulan beta TestFlight, ulasan, penghantaran semakan) serta jambatan pengesahan/eksport/penyegerakan ShipApp.
   - Tetapan lalai yang selamat: suntingan belum dikomit (`commit=false`), penyegerakan aset secara simulasi (`dry_run=true`), draf penghantaran App Review (`confirm_submit=false`), sifar pengelogan rahsia dan sifar penghantaran token Bearer ke URL muat naik pra-tandatangan Apple. Lihat **[docs/MCP.md](../MCP.md)** untuk persediaan lengkap dan konfigurasi klien.

## Spesifikasi Aset Gedung 2026

| Platform | Sasaran | Dimensi | Format Eksport |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(wajib)* | `1206 × 2622` | PNG / JPEG RGB 24-bit (tanpa alfa) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG / JPEG RGB 24-bit (tanpa alfa) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG / JPEG RGB 24-bit (tanpa alfa) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG / JPEG RGB 24-bit (tanpa alfa) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG / JPEG RGB 24-bit (tanpa alfa) |
| Google Play | Telefon Potret *(wajib 2–8 imej)* | `1080 × 1920` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Telefon Landskap | `1920 × 1080` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Grafik Ciri | `1024 × 500` | PNG / JPEG RGB 24-bit (tanpa alfa) |
| Ikon Gedung | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (tanpa alfa) / RGBA8 (`<= 1024 KB`) |

## Keperluan Sistem

- Rangkaian alat **Rust** (edisi 2024, diuji dengan `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Desktop development with C++).

## Penggunaan

### Lancarkan Studio Desktop GPUI
```bash
cargo run
```

### CLI Headless untuk CI/CD
```bash
# Jana projek demo (lalai bahasa Inggeris en-US, dengan contoh terjemahan VI)
cargo run -- init-demo ./demo.shipapp.json

# Sahkan mengikut peraturan App Store & Google Play 2026 (menyokong kesemua 20 kod bahasa UI)
cargo run -- validate ./demo.shipapp.json --lang en

# Eksport pakej aset lengkap (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Integrasi Fastlane:
- **iOS (`deliver`)**: tetapkan `screenshots_path` kepada `<out>/fastlane/screenshots`.
- **Android (`supply`)**: tetapkan `metadata_path` kepada `<out>/fastlane/metadata/android`.

### Mula Pantas Pelayan MCP (`shipapp-mcp`)
```bash
# Bina binari MCP headless (tanpa kebergantungan GUI)
cargo build -p shipapp-mcp --release

# Sahkan bukti kelayakan Google Play & App Store Connect dengan selamat (tiada rahsia dipaparkan)
./target/release/shipapp-mcp --check-auth

# Jalankan pelayan stdio MCP (berdiri sendiri atau melalui binari utama)
./target/release/shipapp-mcp
# atau: cargo run -- mcp
```

Arahan persediaan lengkap, pembolehubah persekitaran, konfigurasi Antigravity/Claude/Cursor/VS Code serta rujukan 36 alat terdapat di **[docs/MCP.md](../MCP.md)**.

## Pengujian

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & Keluaran)

Dua aliran kerja automatik membina **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)** dan **Linux (x64)** merentas **4 `runner` selari**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: Dijalankan pada `push` ke `main`, Pull Request dan `workflow_dispatch`.
  - `lint-and-test`: menjalankan `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` dan `cargo test -p shipapp-app --locked`.
  - `build`: mengkompilasi binari keluaran untuk `shipapp` dan `shipapp-mcp` pada `macos-15-intel` (ARM64 + x86_64 dengan `lipo -archs`), `windows-latest` dan `ubuntu-latest`, menjalankan ujian asas (smoke test) CLI + `--check-auth`, serta memuat naik arkib bersama jumlah semak `.sha256`.
  - Menyokong input `workflow_dispatch` `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: Dijalankan pada tag `v*` (atau `workflow_dispatch`), membungkus arkib `shipapp` + `shipapp-mcp` bersama `SHA256SUMS.txt` dan menerbitkan **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Seni Bina Ruang Kerja

- `crates/shipapp-core`: Model projek (`.shipapp.json`), spesifikasi gedung 2026, i18n UI 20 bahasa (lalai bahasa Inggeris), 32 lokal gedung, 100+ templat, pemapar CPU (`tiny-skia` + `cosmic-text` + `resvg`), pengesah pematuhan serta pengeksport berkelompok/ZIP.
- `crates/shipapp-mcp`: Pelayan stdio MCP headless (`shipapp-mcp`) untuk Google Play Android Publisher API v3, Apple App Store Connect API v1 dan jambatan penyegerakan aset ShipApp (Rust tulen `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: Studio desktop GPUI (`gpui-kit`) + CLI (`clap`, termasuk `shipapp mcp`).
