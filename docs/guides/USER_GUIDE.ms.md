# Panduan Pengguna ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · **Bahasa Melayu**

[README](../i18n/README.ms.md) · [Rujukan Integrasi AI](../AI.md) · [Rujukan Pelayan MCP](../MCP.md)

Selamat datang ke **Panduan Pengguna ShipApp** bergambar langkah demi langkah. ShipApp ialah studio desktop Rust merentas platform yang dibina dengan **GPUI 0.3 / GPUI Kit 1.2** (serta CLI headless dan **pelayan MCP**) untuk mereka bentuk, mengesahkan, menterjemah dan menerbitkan aset **Apple App Store Connect** serta **Google Play Console** (spesifikasi 2026).

## Isi Kandungan

1. [Bermula & Pemasangan](#1-bermula--pemasangan)
2. [Gambaran Keseluruhan Ruang Kerja & Pintasan Papan Kekunci](#2-gambaran-keseluruhan-ruang-kerja--pintasan-papan-kekunci)
3. [Mereka Bentuk Tangkapan Skrin App Store & Google Play](#3-mereka-bentuk-tangkapan-skrin-app-store--google-play)
4. [100+ Templat, Reka Bentuk Tersuai & Tindanan Seret-dan-Lepas](#4-100-templat-reka-bentuk-tersuai--tindanan-seret-dan-lepas)
5. [Pratonton Gedung Aplikasi — App Store & Google Play](#5-pratonton-gedung-aplikasi--app-store--google-play)
6. [Studio Grafik Ciri Google Play (`1024 × 500`)](#6-studio-grafik-ciri-google-play-1024--500)
7. [Penjana Pakej Ikon Aplikasi](#7-penjana-pakej-ikon-aplikasi)
8. [Penyetempatan (32 Lokal Gedung), Semakan Pematuhan & Eksport](#8-penyetempatan-32-lokal-gedung-semakan-pematuhan--eksport)
9. [Studio AI — Teks ASO/SEO, Terjemahan, Reka Bentuk & Latar Belakang AI](#9-studio-ai--teks-asoseo-terjemahan-reka-bentuk--latar-belakang-ai)
10. [Headless CLI & Automasi CI/CD](#10-headless-cli--automasi-cicd)
11. [Penerbitan Automatik dengan Pelayan MCP (`shipapp-mcp`)](#11-penerbitan-automatik-dengan-pelayan-mcp-shipapp-mcp)

---

## 1. Bermula & Pemasangan

### Pilihan A: Muat Turun Keluaran Prabinari
Muat turun arkib untuk platform anda daripada **GitHub Releases** (setiap arkib menyertakan Studio/CLI `shipapp` serta pelayan headless `shipapp-mcp`, dan juga `SHA256SUMS.txt`):
- **macOS (Apple Silicon & Intel)**: `shipapp-<version>-macos-arm64.tar.gz` atau `shipapp-<version>-macos-x64.tar.gz` (mengandungi `ShipApp.app` dan `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` dan `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` dan `shipapp-mcp`).

### Pilihan B: Bina daripada Kod Sumber
Keperluan: toolchain Rust (edisi 2024, diuji dengan `rustc 1.100`).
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

### Pelancaran Pertama & Fail Projek
1. **Tukar bahasa antara muka Studio** (20 bahasa, lalai **English**): klik lencana bahasa (`EN`) di bahagian atas kanan bar pengepala untuk membuka popover bahasa 3 lajur. Pilihan anda disimpan secara automatik selepas dimulakan semula.
2. **Togol tema Gelap / Cerah**: klik ikon matahari/bulan di bahagian atas kanan bar pengepala.
3. **Cipta, buka atau simpan projek `.shipapp.json`**:
   - Gunakan ikon **Baharu / Buka / Simpan** pada bar pengepala atau tekan `Cmd/Ctrl+O` (Buka), `Cmd/Ctrl+S` (Simpan), dan `Cmd/Ctrl+Shift+S` (Simpan sebagai).
   - Anda juga boleh memulakan projek permulaan setempat terus melalui CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Gambaran Keseluruhan Ruang Kerja & Pintasan Papan Kekunci

<p align="center">
  <img src="../images/ms/studio-screenshots.png" alt="Gambaran Keseluruhan Ruang Kerja ShipApp Studio" width="100%" />
</p>

Ruang kerja ShipApp disusun kepada lima bahagian yang jelas:
1. **Bar Pengepala Atas**: tajuk aplikasi, butang **Buat asal / Ulang semula**, tab utama (**Tangkapan Skrin**, **Sepanduk**, **Ikon**, **Eksport**, **Studio AI**), popover **Lokal Kandungan** aktif (`en-US`), butang **Baharu / Buka / Simpan**, pemilih **Bahasa UI** (`EN`), togol **Tema** dan butang pantas **Eksport**.
2. **Bar Sisi Kiri**: bertukar antara `Slaid (1–10)` (tambah, pendua, susun semula secara seret-dan-lepas, padam) dan palet pantas `Templat (100+)`.
3. **Pentas Tengah**: kanvas langsung dengan penukar mod (`Editor | App Store | Play | 100+ Templat`), cip sasaran peranti (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`), serta HUD terapung di bahagian bawah untuk navigasi slaid, **Zum (`Fit / +/-`)**, togol pemegang seret dan **Pilih Imej…**.
4. **Inspektor Kanan**: kawalan mengikut konteks yang disusun dalam tab (`Isi | Reka | Lapisan | Peranti` pada Tangkapan Skrin; `Isi | Reka` pada Grafik Ciri).
5. **Bar Status Bawah**: memaparkan fail projek semasa dan titik perubahan belum disimpan, lokal aktif, slaid dipilih, dimensi sasaran, kedalaman sejarah buat asal, serta ringkasan pematuhan langsung (`Lulus / Amaran / Ralat`).

### Pintasan Papan Kekunci

| Tindakan | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Buat asal / Ulang semula | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Simpan / Simpan sebagai | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Buka Projek | `Cmd+O` | `Ctrl+O` |
| Eksport Pakej Aset | `Cmd+E` | `Ctrl+E` |
| Tambah / Pendua Slaid | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Tukar Tab Studio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Zum Masuk / Keluar / Set Semula | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Taipan teks digabungkan secara automatik dalam sejarah Buat asal / Ulang semula supaya menekan `Cmd/Ctrl+Z` membalikkan suntingan logik dengan lancar.)*

---

## 3. Mereka Bentuk Tangkapan Skrin App Store & Google Play

1. **Urus slaid (1–10)**
   - Klik **+ Tambah slaid** (atau tekan `Cmd/Ctrl+N`) untuk mencipta slaid baharu.
   - Seret mana-mana kad slaid pada bar sisi kiri untuk menyusun semula; gunakan butang pada kad untuk mendua atau memadam.
   - Apple App Store menerima **1–10** tangkapan skrin bagi setiap saiz paparan; Google Play mengesyorkan **2–8** tangkapan skrin bagi setiap jenis peranti.
2. **Import tangkapan skrin aplikasi**
   - Seret dan lepas tangkapan skrin **PNG / JPG / WebP** terus ke kanvas tengah, atau klik **Pilih Imej…** pada HUD bawah.
   - Dalam tab **`Isi`** di sebelah kanan, gunakan **Tangkapan asas** untuk imej lalai yang dikongsi, atau **Imej ikut bahasa** untuk menetapkan tangkapan skrin setempat yang berbeza bagi bahasa aktif.
3. **Sunting teks setempat & tipografi**
   - Pilih lokal gedung aktif daripada menu juntai ikon glob di bar pengepala (contohnya `en-US`, `vi`, `ja`).
   - Sunting **Lencana**, **Tajuk Utama** (tekan `Enter` untuk pemisah baris manual) dan **Sari kata**.
   - Pilih tipografi **`Auto (Berbilang bahasa)`** (disyorkan) supaya ShipApp memilih fon sistem natif secara automatik bagi skrip CJK, Thai, Devanagari, Greek, Cyrillic, Arab dan Ibrani. Laraskan **Saiz Tajuk** dengan pelungsur.
4. **Sesuaikan latar belakang (tab `Reka`)**
   - Bertukar antara gaya **Padat**, **Gradien Linear** (dengan pelungsur sudut) dan **Cahaya Mesh** menggunakan pemilih warna `ColorSelect`.
   - Gunakan mana-mana daripada **8 corak latar belakang**: `Tiada`, `Titik`, `Jalur`, `Gelung`, `Bebola`, `Ombak`, `Terpisah` dan `Grid Cahaya`.
   - Klik **Gunakan semua** untuk menyalin gaya ke semua slaid tanpa menulis ganti teks setempat.
5. **Pilih susun atur & bingkai peranti (tab `Peranti`)**
   - Pilih daripada **8 susun atur**: `Teks Atas`, `Teks Bawah`, `Tengah`, `Condong Kiri`, `Condong Kanan`, `Bahagi Kiri`, `Bahagi Kanan` dan `Zum Hero`.
   - Tukar bingkai peranti (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** atau **Tanpa bingkai**) serta laraskan skala, bayang dan anjakan X/Y secara terperinci.
   - Anda juga boleh menogol **pemegang seret** di HUD bawah dan menyeret blok teks atau bingkai peranti terus pada kanvas dengan panduan lekap tengah magnetik.

---

## 4. 100+ Templat, Reka Bentuk Tersuai & Tindanan Seret-dan-Lepas

<p align="center">
  <img src="../images/ms/studio-templates.png" alt="Galeri 100+ Templat & Reka Bentuk Tersuai ShipApp" width="100%" />
</p>

1. **Semak imbas & tapis 100 templat terbina dalam**
   - Klik **`100+ Templat`** pada bar mod tengah (atau tab **`Templat (100+)`** di bar sisi kiri).
   - Tapis mengikut **10 kategori**: `Fintech`, `Sosial`, `Produktiviti`, `AI & Tech`, `E-Dagang`, `Kesihatan`, `Permainan`, `Pendidikan`, `Pelancongan & Makanan` dan `Minimalis & Mewah`.
   - Gabungkan kata kunci carian dengan pil tona **Semua / Gelap / Cerah** untuk mengecilkan pilihan gaya dengan pantas.
2. **Guna atau seret templat ke atas slaid**
   - Klik **Guna** untuk menggayakan slaid semasa, atau **Gunakan semua** untuk mengenakan tema pada keseluruhan dek slaid sambil mengekalkan teks anda.
   - Seret mana-mana kad templat terus ke kad slaid di bar sisi kiri atau ke editor kanvas.
3. **Cipta & simpan templat tersuai**
   - Masukkan nama pada bar pratetap dan klik **Simpan templat** untuk menyimpan reka bentuk slaid semasa sebagai templat boleh guna semula (disimpan kekal dalam kedua-dua `.shipapp.json` dan `~/.config/shipapp/custom_templates.json`).
   - Klik ikon sesuaikan/pendua pada mana-mana templat terbina dalam untuk menyalinnya ke templat **Tersuai** bagi pengubahsuaian lanjut.
4. **Elemen tindanan seret-dan-lepas (tab `Lapisan`)**
   - Buka tab **`Lapisan`** pada inspektor kanan untuk menambah atau menyeret mana-mana daripada **9 elemen tindanan** terus ke koordinat kanvas yang tepat: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` dan `ImageSticker` (PNG/JPG/WebP/SVG).
   - Laraskan teks, warna, lebar, kelegapan dan putaran tindanan; seret elemen pada kanvas dengan panduan lekap tengah magnetik; atau klik padam untuk membuangnya.

---

## 5. Pratonton Gedung Aplikasi — App Store & Google Play

<p align="center">
  <img src="../images/ms/studio-storefront.png" alt="Simulasi Pratonton Gedung Aplikasi App Store & Google Play" width="100%" />
</p>

1. Klik **`App Store`** atau **`Play`** pada bar mod tengah untuk mensimulasikan rupa karusel tangkapan skrin penuh anda pada halaman penyenaraian gedung sebenar.
2. Semak rentak visual antara slaid bersebelahan: selang-seli warna latar belakang, keseimbangan panjang tajuk utama dan kebolehbacaan pada saiz lakaran kecil.
3. Klik mana-mana tangkapan skrin dalam galeri gedung simulasi untuk terus melompat kembali ke penyuntingan slaid tersebut.
4. Tukar lokal gedung aktif dalam menu juntai pengepala atas untuk memeriksa galeri terjemahan dan susun atur **RTL** (`ar`, `he`) bersebelahan.

---

## 6. Studio Grafik Ciri Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/ms/studio-feature-graphic.png" alt="Studio Grafik Ciri Google Play dengan Panduan Zon Selamat" width="100%" />
</p>

1. Buka tab **`Sepanduk`** (`Cmd/Ctrl+2`).
2. Pilih salah satu daripada **3 susun atur sepanduk** (`Teks kiri • Tel kanan`, `Minimal tengah`, `Tel kiri • Teks kanan`).
3. Sunting **Lencana**, **Tajuk Utama** dan **Slogan** setempat bagi lokal gedung aktif.
4. Togol **Papar Ikon** dan **Papar Telefon**. Secara lalai, pratonton telefon menggunakan Slaid 1 secara automatik; lepas atau pilih tangkapan skrin tersuai jika dikehendaki.
5. Beralih ke tab **`Reka`** untuk menyesuaikan warna/corak, atau klik **Segerak warna Slaid 1** di bahagian bawah untuk memadankannya dengan tangkapan skrin anda secara automatik.
6. **Panduan Zon Selamat** bergaris putus-putus membantu memastikan tajuk utama dan ikon kekal di luar kawasan pemangkasan Google Play — ia adalah **untuk pratonton sahaja** dan **tidak pernah** dimasukkan ke dalam fail eksport.

<p align="center">
  <img src="../images/ms/output-feature-graphic.png" alt="Grafik Ciri Google Play 1024x500 yang Dieksport" width="80%" />
</p>

---

## 7. Penjana Pakej Ikon Aplikasi

<p align="center">
  <img src="../images/ms/studio-icon-pack.png" alt="Penjana Pakej Ikon Aplikasi dan Mockup Gedung" width="100%" />
</p>

1. Buka tab **`Ikon`** (`Cmd/Ctrl+3`).
2. Seret atau semak imbas ikon sumber berbentuk segi empat sama (**PNG / JPG / WebP / SVG** melalui `resvg`), atau kekalkan lambang monogram terbina dalam yang disesuaikan dengan **Nama Aplikasi** dan warna anda.
3. Periksa ikon anda merentas **5 topeng**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` dan `Adaptive FG` (zon selamat 66%).
4. Semak penampilan dunia sebenar pada mockup **Skrin Utama iOS** dan **Penyenaraian Google Play**, serta jalur **Semak saiz kecil** (`96px`, `64px`, `48px`, `32px`).
5. Togol pilihan eksport di sebelah kanan:
   - **Ratakan alfa (App Store)**: mengeksport `icons/app_store/AppStore_1024x1024.png` sebagai PNG RGB 24-bit legap (mengelakkan penolakan App Store Connect).
   - **Eksport `AppIcon.appiconset` Xcode**: menjana 18 saiz ikon iOS bersama `Contents.json`.
   - **Eksport `res/mipmap-*` Android**: menjana `ic_launcher.png`, `ic_launcher_round.png` dan `ic_launcher_foreground.png` merentas `mdpi` → `xxxhdpi`.
   - Turut mengeksport `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32-bit, `<= 1024 KB`).

---

## 8. Penyetempatan (32 Lokal Gedung), Semakan Pematuhan & Eksport

<p align="center">
  <img src="../images/ms/studio-export.png" alt="Sasaran Eksport, 32 Lokal Gedung & Semakan Pematuhan" width="100%" />
</p>

1. Buka tab **`Eksport`** (`Cmd/Ctrl+4`).
2. **Pilih Sasaran Eksport (Spesifikasi 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, lalai wajib), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Telefon Potret (`1080×1920`, wajib), Telefon Landskap (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Klik **Disyorkan** untuk mengaktifkan tetapan lalai standard 2026 dengan satu klik.
3. **Tambah & urus sehingga 32 Lokal Gedung**:
   - Klik mana-mana daripada **5 pek serantau satu klik**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Atau klik cip individu daripada **32 lokal App Store & Google Play yang popular** (termasuk `ar` dan `he` dengan penjajaran **RTL** automatik, serta `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` dan lokal Eropah/Amerika).
   - Setiap baris memaparkan liputan tajuk utama slaid (contohnya `4/4`) serta kod Fastlane Apple/Google yang dipetakan.
4. **Semak Pemeriksaan Pematuhan Gedung**:
   - Periksa sepanduk **Kesediaan Pelancaran** (`Lulus / Amaran / Ralat`) dan tapis antara `Semua`, `Isu` dan `Lulus`.
   - ShipApp mengesahkan bilangan slaid, sasaran peranti wajib, saluran RGB 24-bit legap (sifar penolakan alfa), had saiz bait Google Play, dimensi Grafik Ciri dan laluan sumber yang hilang.
   - Klik **Semak semula** pada bila-bila masa selepas membuat suntingan.
5. **Eksport Pek Aset Penuh**:
   - Klik **Eksport Pek Penuh** (atau tekan `Cmd/Ctrl+E`) dan pantau bar kemajuan secara langsung.
   - ShipApp menulis kedua-dua susun atur **`Standard`** (`app_store/`, `google_play/`, `icons/`), **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` dan fail teks SEO apabila `store_listings` wujud), **`validation_report.json`** serta fail pilihan **`<app>_store_assets.zip`**.
   - Klik **Buka Folder** untuk memeriksa fail yang telah dieksport.

<p align="center">
  <img src="../images/ms/output-screenshots.png" alt="Contoh Tangkapan Skrin App Store iPhone 6.3 yang Dieksport oleh ShipApp" width="100%" />
</p>

---

## 9. Studio AI — Teks ASO/SEO, Terjemahan, Reka Bentuk & Latar Belakang AI

<p align="center">
  <img src="../images/ms/studio-ai.png" alt="Ruang Kerja Studio AI ShipApp" width="100%" />
</p>

Buka tab **`Studio AI`** (`Cmd/Ctrl+5`) untuk menyambungkan pembekal AI pilihan anda dan mengautomasikan penulisan teks, penyetempatan, pemilihan reka bentuk serta seni latar belakang. *(Untuk pembolehubah persekitaran penuh dan butiran model, lihat [Rujukan Integrasi AI](../AI.md).)*

### Langkah 1: Konfigurasikan Pembekal (Storan Setempat Selamat)
- **Panel kiri → Tetapan Pembekal AI**: pilih `OpenAI`, `Gemini`, `Claude`, `Ollama` (setempat, tidak memerlukan kunci API) atau `Custom` (mana-mana titik akhir yang serasi dengan OpenAI seperti OpenRouter, Groq atau vLLM).
- Masukkan **Kunci API**, **Base URL** dan **Model** anda.
- Untuk pembekal teks sahaja (`Claude`, `Ollama`), tetapkan **Pembekal Imej Gantian** kepada `OpenAI` atau `Gemini` jika anda turut mahu menjana imej AI.
- Klik **Simpan Tetapan** — kelayakan disimpan secara ketat dalam `~/.config/shipapp/ai_config.json` dengan keizinan **`0600`** pada Unix. **Kunci API tidak pernah ditulis ke dalam `.shipapp.json`.**
- Klik **Uji Sambungan** untuk mengesahkan lencana hijau `READY`.

### Langkah 2: Lengkapkan Penerangan Aplikasi & Nada Jenama
- Terangkan ciri teras aplikasi, khalayak sasaran dan kelebihan utama anda dalam ruangan **Apakah fungsi aplikasi anda?**.
- Pilih cip **Nada Jenama**: `Profesional`, `Ceria`, `Minimal` atau `Tegas`.

### Langkah 3: Jalankan Mana-mana daripada 4 Aliran Kerja AI
1. **Penulis ASO**: menulis semula lencana, tajuk utama dan sari kata untuk semua slaid serta Grafik Ciri dalam lokal aktif, dan menyimpan metadata penyenaraian SEO gedung (`store_listings[locale]`, memaparkan had aksara langsung `Play /30 • Short /80 • iOS KW /100`).
2. **Terjemahan 1 Klik & Pakej SEO**: pilih pek lokal (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`), kemudian klik:
   - **Terjemah** untuk menterjemah slaid sedia ada, Grafik Ciri dan penyenaraian SEO.
   - **Pakej SEO Penuh** (togol **Dengan latar AI** secara pilihan) untuk menghasilkan teks SEO asli serta latar belakang AI mengikut lokal yang bersesuaian dengan budaya setempat.
3. **Pengarah Reka Bentuk AI**: memilih padanan terbaik daripada **100 templat terbina dalam** ShipApp, menjana palet warna hex yang serasi serta susun atur setiap slaid, dan menerapkannya dalam **satu langkah yang boleh dibuat asal** (`Cmd/Ctrl+Z`).
4. **Penjana Imej AI**: pilih `Latar Slaid`, `Latar Sepanduk` atau `Ikon Aplikasi`, pilih **`Semua Bahasa`** atau **`Hanya <active_locale>`** (`localized_background_images[locale]`), masukkan prom visual (elakkan meletakkan teks dalam latar belakang) dan klik **Jana & Guna**. Gunakan **Kosong Latar** untuk mengembalikan keadaan asal.

Semua metadata SEO, rasional reka bentuk dan ringkasan terjemahan yang dijana akan dipaparkan serta-merta dalam panel **Pratonton Output AI**.

---

## 10. Headless CLI & Automasi CI/CD

Gunakan CLI `shipapp` secara terus dalam skrip atau saluran paip CI/CD:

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

Direktori Fastlane yang dijana secara automatik dengan `--layout both` (atau `fastlane`):
- **iOS (`deliver`)**: tetapkan `screenshots_path` kepada `<out>/fastlane/screenshots`.
- **Android (`supply`)**: tetapkan `metadata_path` kepada `<out>/fastlane/metadata/android`.

---

## 11. Penerbitan Automatik dengan Pelayan MCP (`shipapp-mcp`)

ShipApp menyertakan pelayan stdio **Model Context Protocol (MCP)** headless yang ditulis sepenuhnya dalam Rust (`shipapp-mcp` atau `shipapp mcp`) dengan **45 alat**, **4 sumber** dan **4 prom** yang menghubungkan pembantu AI (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) secara terus ke **Google Play Console** dan **Apple App Store Connect**.

### Pengesahan Pantas
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Aliran Kerja Penerbitan yang Selamat
1. Konfigurasikan JSON Akaun Perkhidmatan Google Play (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) dan kunci `.p8` Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Tambahkan `shipapp-mcp` pada konfigurasi klien MCP anda (lihat coretan JSON tepat dalam [Rujukan Pelayan MCP](../MCP.md)).
3. Sentiasa jalankan **simulasi (dry-run) terlebih dahulu** (`dry_run=true`, lalai): semak tajuk, kata kunci, penerangan, dimensi imej dan panggilan API yang dirancang.
4. Jalankan muat naik langsung hanya apabila sedia (`dry_run=false` atau `--live` pada CLI). Suntingan Google Play kekal belum dikomit secara lalai (`commit_google_play=false` / tinggalkan `--commit-play`), dan penghantaran Apple App Review kekal sebagai draf (`confirm_submit=false`) sehingga anda mengesahkannya secara eksplisit.

---

### Dokumentasi Berkaitan
- **[README](../i18n/README.ms.md)** — Gambaran keseluruhan projek, jadual spesifikasi gedung 2026 dan lencana CI/CD.
- **[Rujukan Integrasi AI](../AI.md)** — Kesemua 5 pembekal AI, pembolehubah persekitaran, `ai_config.json` (`0600`) dan flag CLI.
- **[Rujukan Pelayan MCP](../MCP.md)** — Persediaan kelayakan, konfigurasi IDE/ejen dan rujukan penuh 45 alat.
