<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — สตูดิโอสำหรับ App Store & Google Play บน GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · **ภาษาไทย** · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[คู่มือการใช้งาน — เอกสารประกอบภาพทีละขั้นตอน](../guides/USER_GUIDE.th.md)**

**ShipApp** คือสตูดิโอเดสก์ท็อป Rust แบบข้ามแพลตฟอร์มที่สร้างด้วย **GPUI 0.3 / GPUI Kit 1.2** (พร้อม CLI แบบ headless และ **เซิร์ฟเวอร์ MCP**) สำหรับสร้าง ตรวจสอบ และเผยแพร่ชุดแอสเซตครบวงจรสำหรับ **Apple App Store Connect** และ **Google Play Console** (ขนาดมาตรฐานปี 2026)

<p align="center">
  <img src="../images/th/studio-screenshots.png" alt="ShipApp — สตูดิโอสร้างภาพหน้าจอบน GPUI" width="100%" />
</p>

## อินเทอร์เฟซสตูดิโอ

| แกลเลอรีเทมเพลต 100+ แบบและดีไซน์กำหนดเอง (ลากแล้ววาง) | ตัวอย่างหน้าร้าน (App Store / Google Play) |
| :---: | :---: |
| ![แกลเลอรีเทมเพลต 100+ แบบ](../images/th/studio-templates.png) | ![ตัวอย่างหน้าร้าน](../images/th/studio-storefront.png) |

| สตูดิโอ Feature Graphic (`1024 × 500`) | ชุดไอคอนแอปและม็อกอัปเสมือนจริง |
| :---: | :---: |
| ![สตูดิโอ Feature Graphic](../images/th/studio-feature-graphic.png) | ![ชุดไอคอนแอป](../images/th/studio-icon-pack.png) |

### การส่งออก ความพร้อมเปิดใช้งาน และ 32 ภาษาหน้าร้าน
<p align="center">
  <img src="../images/th/studio-export.png" alt="การส่งออก ความพร้อมเปิดใช้งาน และ 32 ภาษาหน้าร้าน" width="100%" />
</p>

## ตัวอย่างแอสเซตที่ส่งออกจาก ShipApp โดยตรง

### ภาพหน้าจอ App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/th/output-screenshots.png" alt="ตัวอย่างภาพหน้าจอ App Store iPhone 6.3 ที่ส่งออกจาก ShipApp" width="100%" />
</p>

### Google Play Feature Graphic (`1024 × 500 px`, ซ่อนเส้นไกด์เขตปลอดภัยอัตโนมัติ)
<p align="center">
  <img src="../images/th/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 ที่ส่งออกจาก ShipApp" width="80%" />
</p>

## ฟีเจอร์เด่น

1. **สตูดิโอภาพหน้าจอ เทมเพลต 100+ แบบ และแคนวาสลากแล้ววาง**
   - จัดการสไลด์ได้ 1–10 หน้า: เพิ่ม ทำซ้ำ **ลากแล้ววางเพื่อจัดลำดับใหม่** และลบได้ โดยแถบด้านซ้ายสลับระหว่าง `Slides | Presets (100+)`
   - แถบโหมดตรงกลางสลับระหว่าง `Editor | App Store | Play | 100+ Presets` พร้อม HUD ซูมแบบลอย (`Fit / +/-`) และปุ่มสลับการลากกรอบอุปกรณ์
   - **เทมเพลตในตัว 100 แบบ** ครอบคลุม **10 หมวดหมู่** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) พร้อมระบบค้นหา ตัวกรองธีมมืด/สว่าง และ **ลวดลายพื้นหลัง 8 แบบ** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`)
   - **เทมเพลตกำหนดเอง**: บันทึกสไลด์ใดก็ได้เป็นเทมเพลตที่ใช้ซ้ำได้ หรือทำซ้ำพรีเซ็ตที่มีอยู่ (จัดเก็บใน `.shipapp.json` และ `~/.config/shipapp/custom_templates.json`)
   - **ลากแล้ววางสไตล์ Canva**: ลากเทมเพลตลงบนแคนวาสหรือการ์ดสไลด์; ลาก **องค์ประกอบโอเวอร์เลย์ 9 แบบ** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) จากแท็บ **`Layers`** ไปยังพิกัดที่ต้องการได้โดยตรง; ย้ายบล็อกข้อความ กรอบอุปกรณ์ และโอเวอร์เลย์พร้อม **เส้นไกด์จัดกึ่งกลางแบบแม่เหล็ก** และปุ่มลบด่วน
   - **เลย์เอาต์แบบแผนผัง 8 แบบ** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) พร้อมโหมด iPhone Dynamic Island, Android punch-hole, iPad/Tablet และ **Frameless**
   - พื้นหลังแบบสีทึบ (Solid), ไล่ระดับเชิงเส้น (Linear Gradient) และ Mesh Glow พร้อม `ColorSelect` และการนำเข้ารูปภาพ **PNG / JPG / WebP** แบบลากแล้ววาง
2. **สตูดิโอ Google Play Feature Graphic (`1024 × 500`)**
   - การ์ดเลย์เอาต์แบนเนอร์แบบเห็นภาพ 3 แบบ ซิงก์สีจากสไลด์ที่ 1 ได้ในคลิกเดียว ช่องข้อความหลายบรรทัด `Textarea`, `ColorSelect` และการลากแล้ววางเพื่อนำเข้าภาพหน้าจอโดยตรง
   - เส้นไกด์เขตปลอดภัย (Safe-Zone Guides) ใช้สำหรับ **แสดงตัวอย่างเท่านั้น** และจะถูกซ่อนโดยอัตโนมัติเมื่อส่งออก
3. **เครื่องมือสร้างชุดไอคอนแอป (App Icon Pack Generator)**
   - ลากแล้ววางหรือเลือกไฟล์ต้นฉบับ PNG / JPG / WebP / **SVG** (`resvg`)
   - ดูตัวอย่างทันทีด้วยมาสก์ 5 แบบ (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **ม็อกอัปหน้าจอหลัก iOS และ Google Play Store** และแถบตรวจสอบความคมชัดในขนาดเล็ก
   - ไฟล์ที่ส่งออก:
     - `icons/app_store/AppStore_1024x1024.png` (PNG แบบ 24-bit RGB, ไม่มีช่อง alpha)
     - `icons/google_play/PlayStore_512x512.png` (PNG แบบ 32-bit RGBA, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` พร้อม `Contents.json` สำหรับ Xcode (18 ขนาด)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **หลายภาษา: 32 ภาษาหน้าร้านยอดนิยม และการเรนเดอร์หลายสคริปต์ / RTL**
   - รองรับ **32 ภาษาหน้าร้านยอดนิยมของ App Store Connect และ Google Play Console** (`en-US` ค่าเริ่มต้น, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) รวมถึงแท็ก BCP-47 แบบกำหนดเอง
   - **ชุดภาษาตามภูมิภาคแบบคลิกเดียว 5 ชุด**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`
   - ข้อความเริ่มต้นแยกตามภาษา **การจับคู่รหัส Fastlane สำหรับ iOS/Play** ตารางตรวจสอบความครอบคลุมของสไลด์ และการกำหนดภาพหน้าจอเฉพาะแต่ละภาษา
   - เลือกฟอนต์ระบบอัตโนมัติสำหรับ **CJK**, **ไทย**, **เทวนาครี (Devanagari)**, **กรีก**, **ซีริลลิก**, **เวียดนาม** พร้อมการจัดวางแบบ **RTL** อัตโนมัติสำหรับ **อาหรับ** (`ar`) และ **ฮีบรู** (`he`)
5. **ตัวตรวจสอบความสอดคล้องอัตโนมัติและความพร้อมเปิดใช้งาน**
   - แบนเนอร์ Launch Readiness พร้อมตัวกรอง `All / Error / Warn / Pass` และการตรวจสอบส่วนหัวไฟล์ไบนารีหลังการส่งออก (ขนาดภาพ ช่อง alpha ของ RGB8/RGBA8 ขีดจำกัดขนาดไฟล์ และพาธไฟล์ต้นฉบับ)
   - บันทึกไฟล์ `validation_report.json` ไว้คู่กับแอสเซตที่ส่งออก
6. **Standard / Fastlane (`deliver` & `supply`) / ทั้งสองแบบ + ส่งออกเป็น ZIP**
   - แถบความคืบหน้าการส่งออกแบบเรียลไทม์ภายในแท็บ Export
   - แบบ Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - แบบ Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` และ `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - รองรับการสร้างไฟล์บีบอัด `<app>_store_assets.zip` เพิ่มเติมได้
7. **UX สตูดิโอเดสก์ท็อป: ภาษา UI 20 ภาษา (ค่าเริ่มต้นภาษาอังกฤษ), Undo/Redo, คีย์ลัด, แถบสถานะ และธีม**
   - **ภาษา UI ของสตูดิโอ 20 ภาษา** (ค่าเริ่มต้นคือ **English**) ผ่านป๊อปโอเวอร์ 3 คอลัมน์ที่ส่วนหัว พร้อมอัปเดตข้อความตัวอย่างแบบเรียลไทม์และจดจำค่าที่เลือก: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`
   - **Undo / Redo** แบบจำกัดขอบเขตพร้อมการรวมจังหวะการพิมพ์ (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`)
   - คีย์ลัด: `Cmd/Ctrl+S` (บันทึก), `Cmd/Ctrl+Shift+S` (บันทึกเป็น), `Cmd/Ctrl+O` (เปิด), `Cmd/Ctrl+E` (ส่งออก), `Cmd/Ctrl+N` (สไลด์ใหม่), `Cmd/Ctrl+D` (ทำซ้ำสไลด์), `Cmd/Ctrl+1..4` (สลับแท็บ), `Cmd/Ctrl+=/- /0` (ซูม)
   - แถบสถานะด้านล่างแสดงไฟล์โปรเจกต์ / สถานะการแก้ไขที่ยังไม่บันทึก ภาษา สเปกเป้าหมาย จำนวนขั้น Undo และป้ายสถานะความสอดคล้อง
   - สลับ **ธีมมืด / สว่าง (Dark / Light)** ได้ทันที
8. **เซิร์ฟเวอร์ MCP สำหรับ Google Play Console และ Apple App Store Connect (`shipapp-mcp`)**
   - เซิร์ฟเวอร์ **Model Context Protocol (MCP)** แบบ stdio และ headless ที่เขียนด้วย Rust ล้วน (`rustls`, `ring` RS256, `p256` ES256 — ไม่พึ่งพา OpenSSL หรือ GUI) บรรจุมาทั้งในรูปแบบ `shipapp-mcp` และ `shipapp mcp`
   - ให้บริการ **36 เครื่องมือ (tools)**, **3 ทรัพยากร (resources)** และ **3 พรอมต์ (prompts)** ครอบคลุม Google Play Android Publisher API v3 (edits, listings, การอัปโหลดภาพหน้าจอ/ไอคอน/Feature Graphic, tracks, บันเดิล AAB, รีวิว), Apple App Store Connect API v1 (apps, versions, localizations, การอัปโหลดภาพหน้าจอ 3 ขั้นตอนพร้อมตรวจสอบ MD5, builds, กลุ่มเบต้า TestFlight, รีวิว, การส่งขอรีวิวแอป) และสะพานเชื่อมต่อการตรวจสอบ/ส่งออก/ซิงก์ของ ShipApp
   - ค่าเริ่มต้นที่ปลอดภัย: ไม่คอมมิตการแก้ไขอัตโนมัติ (`commit=false`), ซิงก์แอสเซตแบบจำลอง (`dry_run=true`), สร้างร่างการส่งขอรีวิวแอป (`confirm_submit=false`), ไม่บันทึกความลับลง log และไม่ส่งต่อ Bearer token ไปยัง URL อัปโหลดแบบ pre-signed ของ Apple ดูรายละเอียดการตั้งค่าและการกำหนดค่าไคลเอนต์ทั้งหมดได้ที่ **[docs/MCP.md](../MCP.md)**

## ข้อกำหนดแอสเซตสโตร์ปี 2026

| แพลตฟอร์ม | เป้าหมาย | ขนาดภาพ | รูปแบบการส่งออก |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(จำเป็น)* | `1206 × 2622` | 24-bit RGB PNG / JPEG (ไม่มี alpha) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-bit RGB PNG / JPEG (ไม่มี alpha) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-bit RGB PNG / JPEG (ไม่มี alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-bit RGB PNG / JPEG (ไม่มี alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-bit RGB PNG / JPEG (ไม่มี alpha) |
| Google Play | โทรศัพท์แนวตั้ง *(จำเป็น 2–8 ภาพ)* | `1080 × 1920` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | โทรศัพท์แนวนอน | `1920 × 1080` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | แท็บเล็ต 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | 24-bit RGB PNG / JPEG (ไม่มี alpha) |
| ไอคอนสโตร์ | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (ไม่มี alpha) / RGBA8 (`<= 1024 KB`) |

## ความต้องการของระบบ

- **Rust** toolchain (edition 2024, ทดสอบแล้วกับ `rustc 1.100`)
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`)
- **Windows**: Visual Studio C++ Build Tools (Desktop development with C++)

## วิธีใช้งาน

### เปิดใช้งานสตูดิโอเดสก์ท็อป GPUI
```bash
cargo run
```

### Headless CLI สำหรับ CI/CD
```bash
# สร้างโปรเจกต์ตัวอย่าง (ค่าเริ่มต้นภาษาอังกฤษ en-US พร้อมตัวอย่างคำแปล VI)
cargo run -- init-demo ./demo.shipapp.json

# ตรวจสอบตามกฎของ App Store & Google Play ปี 2026 (รองรับรหัสภาษา UI ทั้ง 20 ภาษา)
cargo run -- validate ./demo.shipapp.json --lang en

# ส่งออกชุดแอสเซตเต็มรูปแบบ (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

การเชื่อมต่อกับ Fastlane:
- **iOS (`deliver`)**: ตั้งค่า `screenshots_path` ไปที่ `<out>/fastlane/screenshots`
- **Android (`supply`)**: ตั้งค่า `metadata_path` ไปที่ `<out>/fastlane/metadata/android`

### เริ่มต้นใช้งานเซิร์ฟเวอร์ MCP อย่างรวดเร็ว (`shipapp-mcp`)
```bash
# บิลด์ไบนารี MCP แบบ headless (ไม่พึ่งพา GUI)
cargo build -p shipapp-mcp --release

# ตรวจสอบข้อมูลรับรอง Google Play & App Store Connect อย่างปลอดภัย (ไม่พิมพ์ข้อมูลลับ)
./target/release/shipapp-mcp --check-auth

# รันเซิร์ฟเวอร์ stdio MCP (แบบสแตนด์อโลนหรือผ่านไบนารีหลัก)
./target/release/shipapp-mcp
# หรือ: cargo run -- mcp
```

ดูคำแนะนำการตั้งค่าฉบับเต็ม ตัวแปรสภาพแวดล้อม การกำหนดค่าสำหรับ Antigravity/Claude/Cursor/VS Code และเอกสารอ้างอิงทั้ง 36 เครื่องมือได้ที่ **[docs/MCP.md](../MCP.md)**

## การทดสอบ

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI และ Release)

เวิร์กโฟลว์อัตโนมัติสองตัวจะบิลด์สำหรับ **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)** และ **Linux (x64)** บน **4 runners แบบขนาน**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: ทำงานเมื่อ push ไปยัง `main`, เปิด Pull Request และสั่งรันผ่าน `workflow_dispatch`
  - `lint-and-test`: รัน `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` และ `cargo test -p shipapp-app --locked`
  - `build`: คอมไพล์ไบนารี release สำหรับทั้ง `shipapp` และ `shipapp-mcp` บน `macos-15-intel` (ARM64 + x86_64 พร้อมตรวจสอบด้วย `lipo -archs`), `windows-latest` และ `ubuntu-latest`, รัน smoke test ของ CLI และ `--check-auth` พร้อมอัปโหลดไฟล์บีบอัดคู่กับเช็กซัม `.sha256`
  - รองรับอินพุต `macos_runner` ของ `workflow_dispatch` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`)
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: ทำงานเมื่อมีแท็ก `v*` (หรือ `workflow_dispatch`), บรรจุไฟล์บีบอัด `shipapp` + `shipapp-mcp` พร้อม `SHA256SUMS.txt` และเผยแพร่เป็น **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## สถาปัตยกรรมเวิร์กสเปซ

- `crates/shipapp-core`: โมเดลโปรเจกต์ (`.shipapp.json`), ข้อกำหนดสโตร์ปี 2026, ระบบ i18n ของ UI 20 ภาษา (ค่าเริ่มต้นภาษาอังกฤษ), 32 ภาษาหน้าร้าน, เทมเพลต 100+ แบบ, CPU renderer (`tiny-skia` + `cosmic-text` + `resvg`), ตัวตรวจสอบความสอดคล้อง และตัวส่งออกเป็นชุด/ZIP
- `crates/shipapp-mcp`: เซิร์ฟเวอร์ MCP แบบ stdio และ headless (`shipapp-mcp`) สำหรับ Google Play Android Publisher API v3, Apple App Store Connect API v1 และสะพานเชื่อมต่อการซิงก์แอสเซตของ ShipApp (Rust ล้วน `rustls` + `ring` + `p256`)
- `crates/shipapp-app`: สตูดิโอเดสก์ท็อป GPUI (`gpui-kit`) + CLI (`clap`, รวมถึง `shipapp mcp`)
