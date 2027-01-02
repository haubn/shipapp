# Panduan Pengguna ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · **Bahasa Indonesia** · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.id.md) · [Referensi Integrasi AI](../AI.md) · [Referensi Server MCP](../MCP.md)

Selamat datang di **Panduan Pengguna ShipApp** bergambar langkah demi langkah. ShipApp adalah studio desktop Rust lintas platform yang dibangun dengan **GPUI 0.3 / GPUI Kit 1.2** (dilengkapi CLI headless dan **server MCP**) untuk merancang, memvalidasi, menerjemahkan, dan mempublikasikan aset **Apple App Store Connect** serta **Google Play Console** (spesifikasi 2026).

## Daftar Isi

1. [Memulai & Instalasi](#1-memulai--instalasi)
2. [Ringkasan Ruang Kerja & Pintasan Keyboard](#2-ringkasan-ruang-kerja--pintasan-keyboard)
3. [Merancang Tangkapan Layar App Store & Google Play](#3-merancang-tangkapan-layar-app-store--google-play)
4. [100+ Templat, Desain Kustom & Overlay Seret-dan-Lepas](#4-100-templat-desain-kustom--overlay-seret-dan-lepas)
5. [Pratinjau Etalase Toko — App Store & Google Play](#5-pratinjau-etalase-toko--app-store--google-play)
6. [Studio Feature Graphic Google Play (`1024 × 500`)](#6-studio-feature-graphic-google-play-1024--500)
7. [Generator Paket Ikon Aplikasi](#7-generator-paket-ikon-aplikasi)
8. [Lokalisasi (32 Lokal Toko), Pemeriksaan Kepatuhan & Ekspor](#8-lokalisasi-32-lokal-toko-pemeriksaan-kepatuhan--ekspor)
9. [AI Studio — Teks ASO/SEO, Terjemahan, Desain & Latar Belakang AI](#9-ai-studio--teks-asoseo-terjemahan-desain--latar-belakang-ai)
10. [CLI Headless & Otomatisasi CI/CD](#10-cli-headless--otomatisasi-cicd)
11. [Publikasi Otomatis dengan Server MCP (`shipapp-mcp`)](#11-publikasi-otomatis-dengan-server-mcp-shipapp-mcp)

---

## 1. Memulai & Instalasi

### Opsi A: Unduh Rilis Siap Pakai
Unduh arsip untuk platform Anda dari **GitHub Releases** (setiap arsip menyertakan Studio/CLI `shipapp`, server headless `shipapp-mcp`, dan `SHA256SUMS.txt`):
- **macOS (Apple Silicon & Intel)**: `shipapp-<version>-macos-arm64.tar.gz` atau `shipapp-<version>-macos-x64.tar.gz` (berisi `ShipApp.app` dan `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` dan `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` dan `shipapp-mcp`).

### Opsi B: Bangun dari Kode Sumber
Persyaratan: toolchain Rust (edisi 2024, telah diuji dengan `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: `xcode-select --install`
- **Windows**: Visual Studio C++ Build Tools (*Desktop development with C++*).

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### Peluncuran Pertama & File Proyek
1. **Ganti bahasa UI Studio** (20 bahasa, default **English**): klik lencana bahasa (`EN`) di bilah header kanan atas untuk membuka popover bahasa 3 kolom. Pilihan Anda disimpan secara otomatis setiap kali aplikasi dijalankan ulang.
2. **Beralih tema Gelap / Terang**: klik ikon matahari/bulan di bilah header kanan atas.
3. **Buat, buka, atau simpan proyek `.shipapp.json`**:
   - Gunakan ikon **New / Open / Save** di bilah header atau tekan `Cmd/Ctrl+O` (Buka), `Cmd/Ctrl+S` (Simpan), dan `Cmd/Ctrl+Shift+S` (Simpan Sebagai).
   - Anda juga dapat memulai proyek awal yang sudah dilokalisasi langsung dari CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Ringkasan Ruang Kerja & Pintasan Keyboard

<p align="center">
  <img src="../images/id/studio-screenshots.png" alt="Ringkasan Ruang Kerja ShipApp Studio" width="100%" />
</p>

Ruang kerja ShipApp tersusun menjadi lima area yang jelas:
1. **Bilah Header Atas**: Judul aplikasi, tombol **Undo / Redo**, tab utama (**Screenshots**, **Feature**, **Icon**, **Export**, **AI Studio**), popover **Content Locale** aktif (`en-US`), tombol **New / Open / Save**, pemilih **UI Language** (`EN`), pengalih **Theme**, dan tombol cepat **Export**.
2. **Panel Kiri (Left Rail)**: Beralih antara `Slides (1–10)` (tambah, duplikasi, atur ulang dengan seret-dan-lepas, hapus) dan palet cepat `Presets (100+)`.
3. **Panggung Tengah (Center Stage)**: Kanvas langsung dengan pengalih mode (`Editor | App Store | Play | 100+ Presets`), chip target perangkat (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`), serta HUD bawah mengambang untuk navigasi slide, **Zoom (`Fit / +/-`)**, pengalih gagang seret (*drag-handle*), dan **Pick Image…**.
4. **Inspektor Kanan (Right Inspector)**: Kontrol kontekstual yang dikelompokkan ke dalam tab (`Content | Design | Layers | Device` di Screenshots; `Content | Design` di Feature Graphic).
5. **Bilah Status Bawah**: Menampilkan file proyek saat ini dan titik tanda belum disimpan, lokal aktif, slide terpilih, dimensi target, kedalaman riwayat undo, dan ringkasan kepatuhan langsung (`Pass / Warn / Error`).

### Pintasan Keyboard

| Tindakan | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Undo / Redo | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Simpan / Simpan Sebagai | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Buka Proyek | `Cmd+O` | `Ctrl+O` |
| Ekspor Paket Aset | `Cmd+E` | `Ctrl+E` |
| Tambah / Duplikasi Slide | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Beralih Tab Studio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Perbesar / Perkecil / Atur Ulang Zoom | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Pengetikan teks digabungkan secara otomatis di dalam Undo/Redo sehingga menekan `Cmd/Ctrl+Z` membatalkan suntingan logis dengan mulus.)*

---

## 3. Merancang Tangkapan Layar App Store & Google Play

1. **Kelola slide (1–10)**
   - Klik **+ Add slide** (atau tekan `Cmd/Ctrl+N`) untuk membuat slide baru.
   - Seret kartu slide mana pun di panel kiri untuk mengatur ulang urutannya; gunakan tombol pada kartu untuk menduplikasi atau menghapus.
   - Apple App Store menerima **1–10** tangkapan layar per ukuran layar; Google Play merekomendasikan **2–8** tangkapan layar per jenis perangkat.
2. **Impor tangkapan layar aplikasi**
   - Seret dan lepas tangkapan layar **PNG / JPG / WebP** langsung ke kanvas tengah, atau klik **Pick Image…** pada HUD bawah.
   - Pada tab **`Content`** di sebelah kanan, gunakan **Base screenshot** untuk gambar default bersama, atau **Locale override** untuk menyediakan tangkapan layar aplikasi lokal terpisah bagi bahasa aktif.
3. **Edit teks lokal & tipografi**
   - Pilih lokal toko yang aktif dari dropdown bola dunia di header (misalnya `en-US`, `vi`, `ja`).
   - Edit **Badge**, **Headline** (tekan `Enter` untuk jeda baris manual), dan **Subtitle**.
   - Pilih tipografi **`Auto (Multilingual)`** (direkomendasikan) agar ShipApp secara otomatis memilih font sistem asli untuk CJK, Thai, Devanagari, Yunani, Sirilik, Arab, dan Ibrani. Sesuaikan **Headline Size** menggunakan penggeser.
4. **Kustomisasi latar belakang (tab `Design`)**
   - Beralih antara gaya **Solid**, **Linear Gradient** (dengan penggeser sudut), dan **Mesh Glow** menggunakan pemilih `ColorSelect`.
   - Terapkan salah satu dari **8 pola latar belakang**: `None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, dan `Glow Grid`.
   - Klik **Apply to All** untuk menyalin gaya ke seluruh slide tanpa menimpa teks lokal.
5. **Pilih tata letak & bingkai perangkat (tab `Device`)**
   - Pilih dari **8 tata letak**: `Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, dan `Hero Peek`.
   - Ganti bingkai perangkat (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet**, atau **Frameless**) serta atur skala, bayangan, dan offset X/Y secara presisi.
   - Anda juga dapat mengaktifkan **gagang seret** (*drag handles*) di HUD bawah dan menyeret blok teks atau bingkai perangkat langsung di kanvas dengan panduan snap tengah magnetik.

---

## 4. 100+ Templat, Desain Kustom & Overlay Seret-dan-Lepas

<p align="center">
  <img src="../images/id/studio-templates.png" alt="Galeri 100+ Templat & Desain Kustom ShipApp" width="100%" />
</p>

1. **Telusuri & filter 100 preset bawaan**
   - Klik **`100+ Presets`** pada bilah mode tengah (atau tab **`Presets (100+)`** di panel kiri).
   - Filter berdasarkan **10 kategori**: `Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, dan `Minimal & Luxury`.
   - Gabungkan kata kunci pencarian dengan tombol nada **All / Dark / Light** untuk mempersempit gaya dengan cepat.
2. **Terapkan atau seret templat ke slide**
   - Klik **Apply** untuk menerapkan gaya ke slide saat ini, atau **All** untuk memberi tema pada seluruh rangkaian slide tanpa mengubah teks Anda.
   - Seret kartu templat mana pun langsung ke kartu slide di panel kiri atau ke editor kanvas.
3. **Buat & simpan templat kustom**
   - Masukkan nama di bilah preset dan klik **Save Slide Preset** untuk menyimpan desain slide Anda saat ini sebagai templat yang dapat digunakan kembali (disimpan di `.shipapp.json` dan `~/.config/shipapp/custom_templates.json`).
   - Klik ikon kustomisasi/duplikasi pada preset bawaan mana pun untuk menyalinnya ke templat **Custom** agar dapat disempurnakan lebih lanjut.
4. **Elemen overlay seret-dan-lepas (tab `Layers`)**
   - Buka tab **`Layers`** di inspektor kanan untuk menambahkan atau menyeret salah satu dari **9 elemen overlay** langsung ke koordinat kanvas yang presisi: `BadgePill`, `MetricCard`, `TextCallout`, `Shape`, dan `ImageSticker` (PNG/JPG/WebP/SVG).
   - Sesuaikan teks overlay, warna, lebar, opasitas, dan rotasi; seret elemen di kanvas dengan panduan snap tengah magnetik; atau klik hapus untuk menghilangkannya.

---

## 5. Pratinjau Etalase Toko — App Store & Google Play

<p align="center">
  <img src="../images/id/studio-storefront.png" alt="Pratinjau Etalase Simulasi App Store & Google Play" width="100%" />
</p>

1. Klik **`App Store`** atau **`Play`** di bilah mode tengah untuk mensimulasikan tampilan keseluruhan karusel tangkapan layar Anda pada halaman listing toko yang sebenarnya.
2. Periksa ritme visual di antara slide yang berdampingan: warna latar yang bergantian, keseimbangan panjang judul, dan keterbacaan pada ukuran *thumbnail*.
3. Klik tangkapan layar mana pun pada galeri etalase simulasi untuk langsung kembali mengedit slide tersebut.
4. Ganti lokal toko aktif di dropdown header atas untuk meninjau galeri terjemahan dan tata letak **RTL** (`ar`, `he`) secara berdampingan.

---

## 6. Studio Feature Graphic Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/id/studio-feature-graphic.png" alt="Studio Feature Graphic Google Play dengan Panduan Zona Aman" width="100%" />
</p>

1. Buka tab **`Feature`** (`Cmd/Ctrl+2`).
2. Pilih salah satu dari **3 tata letak banner** (`Text Left • Phone Right`, `Centered Minimal`, `Phone Left • Text Right`).
3. Edit **Badge**, **Headline**, dan **Tagline** lokal untuk lokal toko yang aktif.
4. Aktifkan atau nonaktifkan **Show App Icon** dan **Show Phone Preview**. Secara default, pratinjau ponsel otomatis menggunakan Slide 1; jatuhkan atau pilih tangkapan layar kustom jika diperlukan.
5. Beralih ke tab **`Design`** untuk menyesuaikan warna/pola, atau klik **Sync colors from Slide 1** di bagian bawah agar warnanya selaras otomatis dengan tangkapan layar Anda.
6. Garis putus-putus **Safe-Zone Guide** membantu menjaga judul dan ikon tetap berada di luar area pemotongan Google Play — panduan ini **hanya untuk pratinjau** dan **tidak pernah** ikut tersimpan ke dalam file hasil ekspor.

<p align="center">
  <img src="../images/id/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 yang Diekspor" width="80%" />
</p>

---

## 7. Generator Paket Ikon Aplikasi

<p align="center">
  <img src="../images/id/studio-icon-pack.png" alt="Generator Paket Ikon Aplikasi dan Mockup Toko" width="100%" />
</p>

1. Buka tab **`Icon`** (`Cmd/Ctrl+3`).
2. Seret atau telusuri ikon sumber berbentuk persegi (**PNG / JPG / WebP / SVG** melalui `resvg`), atau gunakan emblem monogram bawaan yang disesuaikan dengan **App Name** dan warna Anda.
3. Periksa ikon Anda pada **5 *mask***: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, dan `Adaptive FG` (zona aman 66%).
4. Tinjau penempatan nyata pada mockup **iOS Home Screen** dan **Google Play Listing**, serta strip **pemeriksaan keterbacaan ukuran kecil** (`96px`, `64px`, `48px`, `32px`).
5. Atur opsi ekspor di sebelah kanan:
   - **Flatten alpha for App Store**: mengekspor `icons/app_store/AppStore_1024x1024.png` sebagai PNG RGB 24-bit buram (mencegah penolakan dari App Store Connect).
   - **Export Xcode `AppIcon.appiconset`**: menghasilkan 18 ukuran ikon iOS beserta `Contents.json`.
   - **Export Android `res/mipmap-*`**: menghasilkan `ic_launcher.png`, `ic_launcher_round.png`, dan `ic_launcher_foreground.png` untuk `mdpi` → `xxxhdpi`.
   - Turut mengekspor `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32-bit, `<= 1024 KB`).

---

## 8. Lokalisasi (32 Lokal Toko), Pemeriksaan Kepatuhan & Ekspor

<p align="center">
  <img src="../images/id/studio-export.png" alt="Target Ekspor, 32 Lokal Toko & Pemeriksaan Kepatuhan" width="100%" />
</p>

1. Buka tab **`Export`** (`Cmd/Ctrl+4`).
2. **Pilih Target Ekspor (Spesifikasi 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, default wajib), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Ponsel Potret (`1080×1920`, wajib), Ponsel Lanskap (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Klik **Recommended** untuk mengaktifkan default standar 2026 dalam satu klik.
3. **Tambah & kelola hingga 32 Lokal Toko**:
   - Klik salah satu dari **5 paket regional satu klik**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Atau klik chip satuan dari **32 lokal populer App Store & Google Play** (termasuk `ar` dan `he` dengan perataan **RTL** otomatis, ditambah `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el`, serta lokal Eropa/Amerika lainnya).
   - Setiap baris menampilkan cakupan judul slide (misalnya `4/4`) dan pemetaan kode Fastlane Apple/Google.
4. **Tinjau Pemeriksaan Kepatuhan Toko**:
   - Periksa banner **Launch Readiness** (`Pass / Warn / Error`) dan filter antara `All`, `Issues`, dan `Pass`.
   - ShipApp memverifikasi jumlah slide, target perangkat wajib, saluran RGB 24-bit buram (tanpa penolakan alpha), batas ukuran byte Google Play, dimensi Feature Graphic, dan path file sumber yang hilang.
   - Klik **Re-check** kapan saja setelah melakukan perubahan.
5. **Ekspor Paket Aset Lengkap**:
   - Klik **Export Full Asset Pack** (atau tekan `Cmd/Ctrl+E`) dan pantau bilah progres waktu nyata.
   - ShipApp menulis **`Standard`** (`app_store/`, `google_play/`, `icons/`), **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` dan file teks SEO jika `store_listings` tersedia), **`validation_report.json`**, serta arsip opsional **`<app>_store_assets.zip`**.
   - Klik **Reveal Folder** untuk memeriksa file yang telah diekspor.

<p align="center">
  <img src="../images/id/output-screenshots.png" alt="Contoh Tangkapan Layar App Store iPhone 6.3 yang Diekspor oleh ShipApp" width="100%" />
</p>

---

## 9. AI Studio — Teks ASO/SEO, Terjemahan, Desain & Latar Belakang AI

<p align="center">
  <img src="../images/id/studio-ai.png" alt="Ruang Kerja ShipApp AI Studio" width="100%" />
</p>

Buka tab **`AI Studio`** (`Cmd/Ctrl+5`) untuk menghubungkan penyedia AI pilihan Anda dan mengotomatiskan penulisan teks, lokalisasi, pemilihan desain, serta pembuatan gambar latar belakang. *(Untuk variabel lingkungan lengkap dan detail model, lihat [Referensi Integrasi AI](../AI.md).)*

### Langkah 1: Konfigurasi Penyedia (Penyimpanan Lokal Aman)
- **Panel kiri → AI Provider Settings**: pilih `OpenAI`, `Gemini`, `Claude`, `Ollama` (lokal, tanpa kunci API), atau `Custom` (endpoint apa pun yang kompatibel dengan OpenAI seperti OpenRouter, Groq, atau vLLM).
- Masukkan **API Key**, **Base URL**, dan **Model** Anda.
- Untuk penyedia khusus teks (`Claude`, `Ollama`), atur **Image Provider Override** ke `OpenAI` atau `Gemini` jika Anda juga ingin membuat gambar dengan AI.
- Klik **Save Settings** — kredensial hanya disimpan di `~/.config/shipapp/ai_config.json` dengan izin **`0600`** di Unix. **Kunci API tidak pernah ditulis ke dalam `.shipapp.json`.**
- Klik **Test Connection** untuk memastikan munculnya lencana hijau `READY`.

### Langkah 2: Isi Ringkasan Aplikasi & Nada Merek Anda
- Jelaskan fitur utama, target pengguna, dan keunggulan pembeda aplikasi Anda pada kolom **What does your app do?**.
- Pilih chip **Brand Tone**: `Professional`, `Playful`, `Minimal`, atau `Bold`.

### Langkah 3: Jalankan Salah Satu dari 4 Alur Kerja AI
1. **ASO Copywriter**: menulis ulang badge, judul, dan subjudul untuk seluruh slide beserta Feature Graphic dalam lokal aktif, lalu menyimpan metadata listing toko SEO (`store_listings[locale]`, menampilkan batas karakter langsung `Play /30 • Short /80 • iOS KW /100`).
2. **1-Click Translate & SEO Pack**: pilih paket lokal (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`), lalu klik:
   - **Translate** untuk menerjemahkan slide yang ada, Feature Graphic, dan listing SEO.
   - **Full SEO Pack** (aktifkan opsional **With AI BG**) untuk menulis teks SEO alami dan latar belakang AI per lokal yang sesuai secara budaya.
3. **AI Design Director**: memilih kecocokan terbaik dari **100 templat bawaan** ShipApp, menghasilkan palet hex yang serasi dan tata letak per slide, lalu menerapkannya dalam **satu langkah yang dapat dibatalkan** (`Cmd/Ctrl+Z`).
4. **AI Image Generator**: pilih `Slide BG`, `Feature BG`, atau `App Icon`, tentukan **`All Locales`** atau **`Only <active_locale>`** (`localized_background_images[locale]`), masukkan prompt visual (hindari menaruh teks di dalam latar belakang), lalu klik **Generate & Apply**. Gunakan **Clear BG** untuk mengembalikan seperti semula.

Semua metadata SEO, alasan pemilihan desain, dan ringkasan terjemahan yang dihasilkan langsung muncul di panel **AI Output Preview**.

---

## 10. CLI Headless & Otomatisasi CI/CD

Gunakan CLI `shipapp` langsung di dalam skrip atau pipeline CI/CD:

```bash
# 1. Create a localized demo project
shipapp init-demo ./demo.shipapp.json --locale en-US

# 2. Validate against 2026 App Store & Google Play rules (supports all 20 UI lang codes)
shipapp validate ./demo.shipapp.json --lang en

# 3. Export Standard + Fastlane layouts + ZIP archive
shipapp export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip

# 4. Inspect redacted AI configuration status (no secrets printed)
shipapp ai status

# 5. Generate ASO copy & SEO metadata for one locale and save back to project
shipapp ai aso ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks" \
  --locale en-US --tone Professional --apply

# 6. Batch-translate slides, Feature Graphic & SEO listings
shipapp ai translate ./demo.shipapp.json \
  --locales global_top5 --source en-US --apply

# 7. Generate native localized SEO pack + optional per-locale AI background images
shipapp ai seo-pack ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks" \
  --locales en-US,vi,ja --with-images --apply

# 8. End-to-end automated pipeline (dry-run by default; add --live after reviewing!)
shipapp ai publish ./demo.shipapp.json \
  --description "Smart habit tracker with daily streaks" \
  --locales en-US,vi --platform both \
  --version-id <APPLE_VERSION_ID> --with-images
```

Direktori Fastlane yang dibuat otomatis dengan `--layout both` (atau `fastlane`):
- **iOS (`deliver`)**: atur `screenshots_path` ke `<out>/fastlane/screenshots`.
- **Android (`supply`)**: atur `metadata_path` ke `<out>/fastlane/metadata/android`.

---

## 11. Publikasi Otomatis dengan Server MCP (`shipapp-mcp`)

ShipApp menyertakan server stdio **Model Context Protocol (MCP)** headless berbasis Rust murni (`shipapp-mcp` atau `shipapp mcp`) dengan **45 tool**, **4 resource**, dan **4 prompt** yang menghubungkan asisten AI (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) langsung ke **Google Play Console** dan **Apple App Store Connect**.

### Verifikasi Cepat
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Alur Kerja Publikasi Aman
1. Konfigurasikan JSON Service Account Google Play (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) dan kunci `.p8` Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Tambahkan `shipapp-mcp` ke konfigurasi klien MCP Anda (lihat cuplikan JSON persisnya di [Referensi Server MCP](../MCP.md)).
3. Selalu jalankan **simulasi (*dry-run*) terlebih dahulu** (`dry_run=true`, default): tinjau judul, kata kunci, deskripsi, dimensi gambar, dan panggilan API yang direncanakan.
4. Jalankan unggahan langsung hanya saat Anda siap (`dry_run=false` atau flag CLI `--live`). Edit Google Play tetap belum dikomit secara default (`commit_google_play=false` / tanpa `--commit-play`), dan pengajuan Apple App Review tetap berstatus draf (`confirm_submit=false`) hingga Anda mengonfirmasi secara eksplisit.

---

### Dokumentasi Terkait
- **[README](../i18n/README.id.md)** — Ringkasan proyek, tabel spesifikasi toko 2026, dan lencana CI/CD.
- **[Referensi Integrasi AI](../AI.md)** — Semua 5 penyedia AI, variabel lingkungan, `ai_config.json` (`0600`), dan flag CLI.
- **[Referensi Server MCP](../MCP.md)** — Penyiapan kredensial, konfigurasi IDE/agen, dan referensi lengkap 45 tool.
