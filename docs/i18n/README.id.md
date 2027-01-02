<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Studio App Store & Google Play di GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · **Bahasa Indonesia** · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Panduan Pengguna — Dokumentasi Bergambar Langkah demi Langkah](../guides/USER_GUIDE.id.md)**

**ShipApp** adalah studio desktop Rust lintas platform yang dibangun dengan **GPUI 0.3 / GPUI Kit 1.2** (dilengkapi CLI headless dan **server MCP**) untuk membuat, memvalidasi, dan mempublikasikan paket aset lengkap bagi **Apple App Store Connect** dan **Google Play Console** (spesifikasi dimensi 2026).

<p align="center">
  <img src="../images/id/studio-screenshots.png" alt="ShipApp — Studio Tangkapan Layar di GPUI" width="100%" />
</p>

## Antarmuka Studio

| Galeri 100+ Templat & Desain Kustom (Seret & Lepas) | Pratinjau Etalase Toko (App Store / Google Play) |
| :---: | :---: |
| ![Galeri 100+ Templat](../images/id/studio-templates.png) | ![Pratinjau Etalase Toko](../images/id/studio-storefront.png) |

| Studio Feature Graphic (`1024 × 500`) | Paket Ikon Aplikasi & Mockup Asli |
| :---: | :---: |
| ![Studio Feature Graphic](../images/id/studio-feature-graphic.png) | ![Paket Ikon Aplikasi](../images/id/studio-icon-pack.png) |

### Ekspor, Kesiapan Peluncuran & 32 Lokal Toko
<p align="center">
  <img src="../images/id/studio-export.png" alt="Ekspor, Kesiapan Peluncuran & 32 Lokal Toko" width="100%" />
</p>

## Contoh Aset yang Diekspor Langsung dari ShipApp

### Tangkapan Layar App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/id/output-screenshots.png" alt="Contoh tangkapan layar App Store iPhone 6.3 yang diekspor oleh ShipApp" width="100%" />
</p>

### Google Play Feature Graphic (`1024 × 500 px`, panduan zona aman disembunyikan otomatis)
<p align="center">
  <img src="../images/id/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 yang diekspor oleh ShipApp" width="80%" />
</p>

## Fitur Utama

1. **Studio Tangkapan Layar, 100+ Templat & Kanvas Seret-dan-Lepas**
   - Kelola 1–10 slide: tambah, duplikasi, **atur ulang urutan dengan seret-dan-lepas**, dan hapus; bilah sisi kiri beralih antara `Slides | Presets (100+)`.
   - Bilah mode tengah beralih antara `Editor | App Store | Play | 100+ Presets` dengan HUD zoom mengambang (`Fit / +/-`) dan tombol pengalih seret bingkai.
   - **100 templat bawaan** dalam **10 kategori** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) dengan pencarian, filter gelap/terang, serta **8 pola latar belakang** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Templat Kustom**: simpan slide mana pun sebagai templat yang dapat digunakan kembali atau duplikasi preset apa saja (tersimpan di `.shipapp.json` dan `~/.config/shipapp/custom_templates.json`).
   - **Seret & Lepas ala Canva**: seret templat ke kanvas atau kartu slide; seret **9 elemen overlay** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) dari tab **`Layers`** langsung ke koordinat yang presisi; pindahkan blok teks, bingkai perangkat, dan overlay dengan **panduan snap tengah magnetik** serta hapus cepat.
   - **8 tata letak skematis** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) dengan mode iPhone Dynamic Island, Android punch-hole, iPad/Tablet, dan **Frameless**.
   - Latar belakang Solid, Gradien Linear, dan Mesh Glow dengan `ColorSelect` serta impor gambar **PNG / JPG / WebP** melalui seret-dan-lepas.
2. **Studio Feature Graphic Google Play (`1024 × 500`)**
   - 3 kartu tata letak banner visual, sinkronisasi warna satu klik dari Slide 1, `Textarea` multibaris, `ColorSelect`, dan impor tangkapan layar langsung dengan seret-dan-lepas.
   - Panduan Zona Aman (*Safe-Zone Guides*) **hanya untuk pratinjau** dan disembunyikan secara otomatis saat ekspor.
3. **Generator Paket Ikon Aplikasi**
   - Seret-dan-lepas atau telusuri aset sumber PNG / JPG / WebP / **SVG** (`resvg`).
   - Pratinjau instan pada 5 *mask* (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **mockup Layar Utama iOS & Google Play Store**, serta strip uji keterbacaan ukuran kecil.
   - Hasil ekspor:
     - `icons/app_store/AppStore_1024x1024.png` (PNG RGB 24-bit, tanpa alpha)
     - `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32-bit, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` dengan `Contents.json` Xcode (18 ukuran)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Multibahasa: 32 Lokal Toko Populer & Rendering Multi-Aksara / RTL**
   - Mendukung **32 lokal populer App Store Connect & Google Play Console** (`en-US` default, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) ditambah tag BCP-47 kustom.
   - **5 paket regional satu klik**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Teks awal per lokal, **pemetaan kode Fastlane iOS/Play**, matriks cakupan slide, dan penimpaan (*override*) tangkapan layar per lokal.
   - Pemilihan font sistem otomatis untuk aksara **CJK**, **Thai**, **Devanagari**, **Yunani**, **Sirilik**, **Vietnam**, serta perataan **RTL** otomatis untuk **Bahasa Arab** (`ar`) dan **Bahasa Ibrani** (`he`).
5. **Validator Kepatuhan Otomatis & Kesiapan Peluncuran**
   - Banner Kesiapan Peluncuran dengan filter `All / Error / Warn / Pass` serta pemeriksaan header biner pascaekspor (dimensi, saluran alpha RGB8/RGBA8, batas ukuran byte, path gambar sumber).
   - Menulis `validation_report.json` bersama aset yang diekspor.
6. **Ekspor Standard / Fastlane (`deliver` & `supply`) / Keduanya + ZIP**
   - Bilah progres ekspor waktu nyata (*real-time*) di dalam tab Ekspor.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` dan `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Arsip opsional `<app>_store_assets.zip`.
7. **UX Studio Desktop: 20 Bahasa UI (Default Bahasa Inggris), Undo/Redo, Pintasan, Bilah Status & Tema**
   - **20 bahasa UI Studio** (default **English**) melalui popover header 3 kolom dengan pembaruan placeholder langsung dan penyimpanan preferensi: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - **Undo / Redo** terbatas dengan penggabungan pengetikan (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Pintasan: `Cmd/Ctrl+S` (Simpan), `Cmd/Ctrl+Shift+S` (Simpan Sebagai), `Cmd/Ctrl+O` (Buka), `Cmd/Ctrl+E` (Ekspor), `Cmd/Ctrl+N` (Slide baru), `Cmd/Ctrl+D` (Duplikasi slide), `Cmd/Ctrl+1..4` (Tab), `Cmd/Ctrl+=/- /0` (Zoom).
   - Bilah Status di bagian bawah yang menampilkan file proyek / status belum disimpan (*dirty*), lokal, spesifikasi target, kedalaman riwayat undo, dan lencana kepatuhan.
   - Pengalih **tema Gelap / Terang** instan.
8. **Server MCP untuk Google Play Console & Apple App Store Connect (`shipapp-mcp`)**
   - Server stdio **Model Context Protocol (MCP)** headless berbasis Rust murni (`rustls`, `ring` RS256, `p256` ES256 — tanpa ketergantungan OpenSSL atau GUI) yang dikemas sebagai `shipapp-mcp` maupun `shipapp mcp`.
   - Menyediakan **36 tool**, **3 resource**, dan **3 prompt** yang mencakup Google Play Android Publisher API v3 (edit, listing, unggah tangkapan layar/ikon/Feature Graphic, track, bundle AAB, ulasan), Apple App Store Connect API v1 (aplikasi, versi, lokalisasi, unggah tangkapan layar 3 langkah dengan verifikasi MD5, build, grup beta TestFlight, ulasan, pengajuan peninjauan), serta jembatan validasi/ekspor/sinkronisasi ShipApp.
   - Default aman: edit belum dikomit (`commit=false`), sinkronisasi aset simulasi (`dry_run=true`), draf pengajuan App Review (`confirm_submit=false`), tanpa pencatatan rahasia di log, dan tanpa penerusan token Bearer ke URL unggah Apple yang sudah ditandatangani sebelumnya (*pre-signed*). Lihat **[docs/MCP.md](../MCP.md)** untuk panduan penyiapan lengkap dan konfigurasi klien.

## Spesifikasi Aset Toko 2026

| Platform | Target | Dimensi | Format Ekspor |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(wajib)* | `1206 × 2622` | PNG / JPEG RGB 24-bit (tanpa alpha) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG / JPEG RGB 24-bit (tanpa alpha) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG / JPEG RGB 24-bit (tanpa alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG / JPEG RGB 24-bit (tanpa alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG / JPEG RGB 24-bit (tanpa alpha) |
| Google Play | Ponsel Potret *(wajib 2–8 gambar)* | `1080 × 1920` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Ponsel Lanskap | `1920 × 1080` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | PNG / JPEG RGB 24-bit (tanpa alpha) |
| Ikon Toko | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (tanpa alpha) / RGBA8 (`<= 1024 KB`) |

## Persyaratan Sistem

- Toolchain **Rust** (edisi 2024, telah diuji dengan `rustc 1.100`).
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

### Menjalankan Studio Desktop GPUI
```bash
cargo run
```

### CLI Headless untuk CI/CD
```bash
# Buat proyek demo (default bahasa Inggris en-US, dengan contoh terjemahan VI)
cargo run -- init-demo ./demo.shipapp.json

# Validasi terhadap aturan App Store & Google Play 2026 (mendukung semua 20 kode bahasa UI)
cargo run -- validate ./demo.shipapp.json --lang en

# Ekspor paket aset lengkap (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Integrasi Fastlane:
- **iOS (`deliver`)**: atur `screenshots_path` ke `<out>/fastlane/screenshots`.
- **Android (`supply`)**: atur `metadata_path` ke `<out>/fastlane/metadata/android`.

### Mulai Cepat Server MCP (`shipapp-mcp`)
```bash
# Bangun biner MCP headless (tanpa ketergantungan GUI)
cargo build -p shipapp-mcp --release

# Validasi kredensial Google Play & App Store Connect dengan aman (tidak ada rahasia yang dicetak)
./target/release/shipapp-mcp --check-auth

# Jalankan server MCP stdio (mandiri atau melalui biner utama)
./target/release/shipapp-mcp
# atau: cargo run -- mcp
```

Petunjuk penyiapan lengkap, variabel lingkungan, konfigurasi Antigravity/Claude/Cursor/VS Code, serta referensi 36 tool tersedia di **[docs/MCP.md](../MCP.md)**.

## Pengujian

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & Rilis)

Dua alur kerja otomatis membangun **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)**, dan **Linux (x64)** di **4 runner paralel**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: Berjalan pada push ke `main`, Pull Request, dan `workflow_dispatch`.
  - `lint-and-test`: menjalankan `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked`, dan `cargo test -p shipapp-app --locked`.
  - `build`: mengompilasi biner rilis untuk `shipapp` dan `shipapp-mcp` di `macos-15-intel` (ARM64 + x86_64 dengan `lipo -archs`), `windows-latest`, dan `ubuntu-latest`, menjalankan smoke test CLI + `--check-auth`, serta mengunggah arsip beserta checksum `.sha256`.
  - Mendukung input `workflow_dispatch` `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: Berjalan pada tag `v*` (atau `workflow_dispatch`), mengemas arsip `shipapp` + `shipapp-mcp` beserta `SHA256SUMS.txt`, lalu mempublikasikan **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Arsitektur Workspace

- `crates/shipapp-core`: Model proyek (`.shipapp.json`), spesifikasi toko 2026, i18n UI 20 bahasa (default bahasa Inggris), 32 lokal toko, 100+ templat, renderer CPU (`tiny-skia` + `cosmic-text` + `resvg`), validator kepatuhan, serta pengekspor batch/ZIP.
- `crates/shipapp-mcp`: Server stdio MCP headless (`shipapp-mcp`) untuk Google Play Android Publisher API v3, Apple App Store Connect API v1, dan jembatan sinkronisasi aset ShipApp (Rust murni `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: Studio desktop GPUI (`gpui-kit`) + CLI (`clap`, termasuk `shipapp mcp`).
