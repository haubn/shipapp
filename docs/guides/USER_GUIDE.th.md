# คู่มือผู้ใช้ ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · **ภาษาไทย** · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.th.md) · [เอกสารอ้างอิงการเชื่อมต่อ AI](../AI.md) · [เอกสารอ้างอิงเซิร์ฟเวอร์ MCP](../MCP.md)

ยินดีต้อนรับสู่ **คู่มือผู้ใช้ ShipApp** แบบมีภาพประกอบทีละขั้นตอน ShipApp คือสตูดิโอเดสก์ท็อป Rust แบบข้ามแพลตฟอร์มที่สร้างด้วย **GPUI 0.3 / GPUI Kit 1.2** (พร้อม CLI แบบ headless และ **เซิร์ฟเวอร์ MCP**) สำหรับออกแบบ ตรวจสอบ แปลภาษา และเผยแพร่แอสเซตของ **Apple App Store Connect** และ **Google Play Console** (ข้อกำหนดปี 2026)

## สารบัญ

1. [การเริ่มต้นใช้งานและการติดตั้ง](#1-การเริ่มต้นใช้งานและการติดตั้ง)
2. [ภาพรวมพื้นที่ทำงานและคีย์ลัด](#2-ภาพรวมพื้นที่ทำงานและคีย์ลัด)
3. [การออกแบบภาพหน้าจอ App Store และ Google Play](#3-การออกแบบภาพหน้าจอ-app-store-และ-google-play)
4. [เทมเพลต 100+ แบบ ดีไซน์กำหนดเอง และโอเวอร์เลย์ลากแล้ววาง](#4-เทมเพลต-100-แบบ-ดีไซน์กำหนดเอง-และโอเวอร์เลย์ลากแล้ววาง)
5. [ตัวอย่างหน้าร้าน — App Store และ Google Play](#5-ตัวอย่างหน้าร้าน--app-store-และ-google-play)
6. [สตูดิโอ Google Play Feature Graphic (`1024 × 500`)](#6-สตูดิโอ-google-play-feature-graphic-1024--500)
7. [เครื่องมือสร้างชุดไอคอนแอป](#7-เครื่องมือสร้างชุดไอคอนแอป)
8. [การปรับให้เข้ากับท้องถิ่น (32 ภาษาหน้าร้าน) การตรวจสอบความสอดคล้อง และการส่งออก](#8-การปรับให้เข้ากับท้องถิ่น-32-ภาษาหน้าร้าน-การตรวจสอบความสอดคล้อง-และการส่งออก)
9. [AI Studio — ข้อความ ASO/SEO การแปล ดีไซน์ และพื้นหลัง AI](#9-ai-studio--ข้อความ-asoseo-การแปล-ดีไซน์-และพื้นหลัง-ai)
10. [Headless CLI และระบบอัตโนมัติ CI/CD](#10-headless-cli-และระบบอัตโนมัติ-cicd)
11. [การเผยแพร่อัตโนมัติด้วยเซิร์ฟเวอร์ MCP (`shipapp-mcp`)](#11-การเผยแพร่อัตโนมัติด้วยเซิร์ฟเวอร์-mcp-shipapp-mcp)

---

## 1. การเริ่มต้นใช้งานและการติดตั้ง

### ตัวเลือก A: ดาวน์โหลดรุ่นที่บิลด์ไว้แล้ว (Prebuilt Releases)
ดาวน์โหลดไฟล์บีบอัดสำหรับแพลตฟอร์มของคุณจาก **GitHub Releases** (ทุกไฟล์ประกอบด้วยทั้งสตูดิโอ/CLI `shipapp` เซิร์ฟเวอร์ headless `shipapp-mcp` และ `SHA256SUMS.txt`):
- **macOS (Apple Silicon & Intel)**: `shipapp-<version>-macos-arm64.tar.gz` หรือ `shipapp-<version>-macos-x64.tar.gz` (ประกอบด้วย `ShipApp.app` และ `shipapp-mcp`)
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` และ `shipapp-mcp.exe`)
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` และ `shipapp-mcp`)

### ตัวเลือก B: บิลด์จากซอร์สโค้ด
ความต้องการของระบบ: Rust toolchain (edition 2024, ทดสอบแล้วกับ `rustc 1.100`)
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: `xcode-select --install`
- **Windows**: Visual Studio C++ Build Tools (*Desktop development with C++*)

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### การเปิดใช้งานครั้งแรกและไฟล์โปรเจกต์
1. **เปลี่ยนภาษา UI ของสตูดิโอ** (20 ภาษา ค่าเริ่มต้นคือ **English**): คลิกป้ายภาษา (`EN`) บนแถบส่วนหัวด้านขวาบนเพื่อเปิดป๊อปโอเวอร์เลือกภาษาแบบ 3 คอลัมน์ ค่าที่เลือกจะถูกบันทึกไว้อัตโนมัติแม้ปิดเปิดโปรแกรมใหม่
2. **สลับธีมมืด / สว่าง (Dark / Light)**: คลิกไอคอนดวงอาทิตย์/ดวงจันทร์บนแถบส่วนหัวด้านขวาบน
3. **สร้าง เปิด หรือบันทึกไฟล์โปรเจกต์ `.shipapp.json`**:
   - ใช้ไอคอน **New / Open / Save** บนแถบส่วนหัว หรือกด `Cmd/Ctrl+O` (เปิด), `Cmd/Ctrl+S` (บันทึก) และ `Cmd/Ctrl+Shift+S` (บันทึกเป็น)
   - คุณยังสามารถเริ่มต้นโปรเจกต์ตัวอย่างที่แปลภาษาไว้แล้วจาก CLI ได้โดยตรง:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. ภาพรวมพื้นที่ทำงานและคีย์ลัด

<p align="center">
  <img src="../images/th/studio-screenshots.png" alt="ภาพรวมพื้นที่ทำงานของ ShipApp Studio" width="100%" />
</p>

พื้นที่ทำงานของ ShipApp แบ่งออกเป็น 5 ส่วนหลักอย่างชัดเจน:
1. **แถบส่วนหัวด้านบน (Top Header Bar)**: ชื่อแอป ปุ่ม **Undo / Redo** แท็บหลัก (**Screenshots**, **Feature**, **Icon**, **Export**, **AI Studio**) ป๊อปโอเวอร์ **Content Locale** ที่ใช้งานอยู่ (`en-US`) ปุ่ม **New / Open / Save** ตัวเลือก **UI Language** (`EN`) ปุ่มสลับ **Theme** และปุ่ม **Export** ด่วน
2. **แถบด้านซ้าย (Left Rail)**: สลับระหว่าง `Slides (1–10)` (เพิ่ม ทำซ้ำ ลากแล้ววางเพื่อจัดลำดับใหม่ ลบ) และแถบด่วน `Presets (100+)`
3. **พื้นที่ตรงกลาง (Center Stage)**: แคนวาสแบบสดพร้อมแถบสลับโหมด (`Editor | App Store | Play | 100+ Presets`) ชิปอุปกรณ์เป้าหมาย (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) และ HUD ลอยด้านล่างสำหรับเปลี่ยนสไลด์ **Zoom (`Fit / +/-`)** ปุ่มเปิด/ปิดจุดลาก และ **Pick Image…**
4. **แผงตรวจสอบด้านขวา (Right Inspector)**: การตั้งค่าตามบริบทที่จัดเป็นแท็บ (`Content | Design | Layers | Device` ในหน้า Screenshots; `Content | Design` ในหน้า Feature Graphic)
5. **แถบสถานะด้านล่าง (Bottom Status Bar)**: แสดงไฟล์โปรเจกต์ปัจจุบันและจุดสถานะยังไม่ได้บันทึก ภาษาที่เลือก สไลด์ที่เลือก ขนาดเป้าหมาย จำนวนขั้น Undo และสรุปความสอดคล้องแบบสด (`Pass / Warn / Error`)

### คีย์ลัด

| การทำงาน | macOS | Windows / Linux |
| :--- | :--- | :--- |
| เลิกทำ / ทำซ้ำ (Undo / Redo) | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| บันทึก / บันทึกเป็น | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| เปิดโปรเจกต์ | `Cmd+O` | `Ctrl+O` |
| ส่งออกชุดแอสเซต | `Cmd+E` | `Ctrl+E` |
| เพิ่ม / ทำซ้ำสไลด์ | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| สลับแท็บสตูดิโอ (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| ซูมเข้า / ออก / รีเซ็ต | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(การพิมพ์ข้อความจะถูกรวมกลุ่มใน Undo/Redo อัตโนมัติ เพื่อให้การกด `Cmd/Ctrl+Z` ย้อนกลับการแก้ไขได้อย่างเป็นธรรมชาติ)*

---

## 3. การออกแบบภาพหน้าจอ App Store และ Google Play

1. **จัดการสไลด์ (1–10)**
   - คลิก **+ Add slide** (หรือกด `Cmd/Ctrl+N`) เพื่อสร้างสไลด์ใหม่
   - ลากการ์ดสไลด์ในแถบด้านซ้ายเพื่อจัดลำดับใหม่ ใช้ปุ่มบนการ์ดเพื่อทำซ้ำหรือลบ
   - Apple App Store รองรับ **1–10** ภาพหน้าจอต่อขนาดหน้าจอ ส่วน Google Play แนะนำ **2–8** ภาพหน้าจอต่อประเภทอุปกรณ์
2. **นำเข้าภาพหน้าจอแอป**
   - ลากและวางภาพหน้าจอ **PNG / JPG / WebP** ลงบนแคนวาสตรงกลางโดยตรง หรือคลิก **Pick Image…** ที่ HUD ด้านล่าง
   - ในแท็บ **`Content`** ด้านขวา ใช้ **Base screenshot** สำหรับรูปภาพเริ่มต้นที่ใช้ร่วมกัน หรือใช้ **Locale override** เพื่อกำหนดภาพหน้าจอเฉพาะสำหรับภาษาที่เลือกอยู่
3. **แก้ไขข้อความและรูปแบบตัวอักษร**
   - เลือกภาษาหน้าร้านที่ต้องการจากเมนูลูกโลกด้านบน (เช่น `en-US`, `vi`, `ja`)
   - แก้ไข **Badge**, **Headline** (กด `Enter` เพื่อขึ้นบรรทัดใหม่ด้วยตัวเอง) และ **Subtitle**
   - เลือกฟอนต์แบบ **`Auto (Multilingual)`** (แนะนำ) เพื่อให้ ShipApp เลือกฟอนต์ระบบที่เหมาะสมให้อัตโนมัติสำหรับอักษร CJK, ไทย, เทวนาครี, กรีก, ซีริลลิก, อาหรับ และฮีบรู ปรับขนาด **Headline Size** ด้วยแถบเลื่อน
4. **ปรับแต่งพื้นหลัง (แท็บ `Design`)**
   - สลับระหว่างสไตล์ **Solid**, **Linear Gradient** (พร้อมแถบเลื่อนมุมองศา) และ **Mesh Glow** โดยใช้ตัวเลือกสี `ColorSelect`
   - เลือกใช้ **ลวดลายพื้นหลัง 8 แบบ**: `None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split` และ `Glow Grid`
   - คลิก **Apply to All** เพื่อคัดลอกสไตล์ไปยังทุกสไลด์โดยไม่เขียนทับข้อความแต่ละภาษา
5. **เลือกเลย์เอาต์และกรอบอุปกรณ์ (แท็บ `Device`)**
   - เลือกจาก **8 เลย์เอาต์**: `Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right` และ `Hero Peek`
   - สลับกรอบอุปกรณ์ (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** หรือ **Frameless**) และปรับขนาด เงา รวมถึงระยะเยื้อง X/Y อย่างละเอียด
   - คุณยังสามารถเปิด **จุดลาก (drag handles)** ที่ HUD ด้านล่าง เพื่อลากบล็อกข้อความหรือกรอบอุปกรณ์บนแคนวาสได้โดยตรง พร้อมเส้นไกด์จัดกึ่งกลางแบบแม่เหล็ก

---

## 4. เทมเพลต 100+ แบบ ดีไซน์กำหนดเอง และโอเวอร์เลย์ลากแล้ววาง

<p align="center">
  <img src="../images/th/studio-templates.png" alt="แกลเลอรีเทมเพลต 100+ แบบและดีไซน์กำหนดเองของ ShipApp" width="100%" />
</p>

1. **เรียกดูและกรองพรีเซ็ตในตัว 100 แบบ**
   - คลิก **`100+ Presets`** ที่แถบโหมดตรงกลาง (หรือแท็บ **`Presets (100+)`** ที่แถบด้านซ้าย)
   - กรองตาม **10 หมวดหมู่**: `Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food` และ `Minimal & Luxury`
   - ใช้คำค้นหาร่วมกับปุ่มโทนสี **All / Dark / Light** เพื่อจำกัดสไตล์ที่ต้องการได้อย่างรวดเร็ว
2. **นำเทมเพลตไปใช้หรือลากวางลงบนสไลด์**
   - คลิก **Apply** เพื่อใช้สไตล์กับสไลด์ปัจจุบัน หรือ **All** เพื่อเปลี่ยนธีมให้กับสไลด์ทั้งชุดโดยคงข้อความเดิมไว้
   - ลากการ์ดเทมเพลตใดก็ได้ไปวางบนการ์ดสไลด์ในแถบด้านซ้าย หรือวางลงบนแคนวาสโดยตรง
3. **สร้างและบันทึกเทมเพลตกำหนดเอง**
   - กรอกชื่อในแถบพรีเซ็ตแล้วคลิก **Save Slide Preset** เพื่อบันทึกดีไซน์สไลด์ปัจจุบันเป็นเทมเพลตที่ใช้ซ้ำได้ (บันทึกทั้งใน `.shipapp.json` และ `~/.config/shipapp/custom_templates.json`)
   - คลิกไอคอนปรับแต่ง/ทำซ้ำบนพรีเซ็ตในตัวใดก็ได้ เพื่อคัดลอกไปยังหมวด **Custom** สำหรับแก้ไขเพิ่มเติม
4. **องค์ประกอบโอเวอร์เลย์แบบลากแล้ววาง (แท็บ `Layers`)**
   - เปิดแท็บ **`Layers`** ในแผงตรวจสอบด้านขวาเพื่อเพิ่มหรือลาก **องค์ประกอบโอเวอร์เลย์ 9 แบบ** ลงบนพิกัดแคนวาสที่ต้องการโดยตรง: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` และ `ImageSticker` (PNG/JPG/WebP/SVG)
   - ปรับข้อความ สี ความกว้าง ความทึบ และองศาการหมุนของโอเวอร์เลย์ ลากจัดวางบนแคนวาสพร้อมเส้นไกด์จัดกึ่งกลางแบบแม่เหล็ก หรือคลิกปุ่มลบเพื่อนำออก

---

## 5. ตัวอย่างหน้าร้าน — App Store และ Google Play

<p align="center">
  <img src="../images/th/studio-storefront.png" alt="ตัวอย่างหน้าร้านจำลองของ App Store และ Google Play" width="100%" />
</p>

1. คลิก **`App Store`** หรือ **`Play`** บนแถบโหมดตรงกลาง เพื่อจำลองการแสดงผลภาพหน้าจอแบบเรียงต่อกันบนหน้าสโตร์จริง
2. ตรวจสอบจังหวะและองค์ประกอบภาพรวมระหว่างสไลด์ที่อยู่ติดกัน ทั้งการสลับสีพื้นหลัง ความสมดุลของความยาวพาดหัว และความชัดเจนเมื่อย่อเป็นขนาดภาพขนาดย่อ
3. คลิกที่ภาพหน้าจอใดก็ได้ในแกลเลอรีหน้าร้านจำลองเพื่อกระโดดกลับไปแก้ไขสไลด์นั้นได้ทันที
4. เปลี่ยนภาษาหน้าร้านจากเมนูดร็อปดาวน์ด้านบน เพื่อตรวจดูแกลเลอรีที่แปลภาษาแล้วและการจัดวางแบบ **RTL** (`ar`, `he`) เทียบกันได้

---

## 6. สตูดิโอ Google Play Feature Graphic (`1024 × 500`)

<p align="center">
  <img src="../images/th/studio-feature-graphic.png" alt="สตูดิโอ Google Play Feature Graphic พร้อมเส้นไกด์เขตปลอดภัย" width="100%" />
</p>

1. เปิดแท็บ **`Feature`** (`Cmd/Ctrl+2`)
2. เลือกหนึ่งใน **3 เลย์เอาต์แบนเนอร์** (`Text Left • Phone Right`, `Centered Minimal`, `Phone Left • Text Right`)
3. แก้ไข **Badge**, **Headline** และ **Tagline** สำหรับภาษาหน้าร้านที่เลือกอยู่
4. เปิด/ปิด **Show App Icon** และ **Show Phone Preview** โดยค่าเริ่มต้นภาพบนโทรศัพท์จะใช้สไลด์ที่ 1 อัตโนมัติ แต่สามารถวางหรือเลือกภาพหน้าจอที่กำหนดเองได้
5. สลับไปที่แท็บ **`Design`** เพื่อปรับสี/ลวดลาย หรือคลิก **Sync colors from Slide 1** ด้านล่างเพื่อให้สีเข้าชุดกับภาพหน้าจอของคุณโดยอัตโนมัติ
6. เส้นประ **Safe-Zone Guide** ช่วยให้พาดหัวและไอคอนไม่ถูกครอบตัดใน Google Play — โดยเส้นนี้ใช้ **แสดงตัวอย่างเท่านั้น** และจะ **ไม่มีวัน** ถูกฝังลงในไฟล์ที่ส่งออก

<p align="center">
  <img src="../images/th/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 ที่ส่งออกแล้ว" width="80%" />
</p>

---

## 7. เครื่องมือสร้างชุดไอคอนแอป

<p align="center">
  <img src="../images/th/studio-icon-pack.png" alt="เครื่องมือสร้างชุดไอคอนแอปและม็อกอัปหน้าร้าน" width="100%" />
</p>

1. เปิดแท็บ **`Icon`** (`Cmd/Ctrl+3`)
2. วางหรือเลือกไฟล์ไอคอนต้นฉบับทรงสี่เหลี่ยมจัตุรัส (**PNG / JPG / WebP / SVG** ผ่าน `resvg`) หรือใช้ตราสัญลักษณ์โมโนแกรมในตัวที่ปรับตาม **App Name** และสีของคุณ
3. ตรวจสอบไอคอนภายใต้ **มาสก์ 5 แบบ**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` และ `Adaptive FG` (เขตปลอดภัย 66%)
4. ตรวจดูการแสดงผลจริงในม็อกอัป **iOS Home Screen** และ **Google Play Listing** พร้อมแถบ **ตรวจสอบความคมชัดขนาดเล็ก** (`96px`, `64px`, `48px`, `32px`)
5. เลือกตัวเลือกการส่งออกทางด้านขวา:
   - **Flatten alpha for App Store**: ส่งออก `icons/app_store/AppStore_1024x1024.png` เป็น PNG แบบ 24-bit RGB ทึบแสง (ป้องกันการถูกปฏิเสธจาก App Store Connect)
   - **Export Xcode `AppIcon.appiconset`**: สร้างไอคอน iOS จำนวน 18 ขนาดพร้อม `Contents.json`
   - **Export Android `res/mipmap-*`**: สร้าง `ic_launcher.png`, `ic_launcher_round.png` และ `ic_launcher_foreground.png` ตั้งแต่ `mdpi` → `xxxhdpi`
   - และยังส่งออก `icons/google_play/PlayStore_512x512.png` (PNG แบบ 32-bit RGBA, `<= 1024 KB`) อีกด้วย

---

## 8. การปรับให้เข้ากับท้องถิ่น (32 ภาษาหน้าร้าน) การตรวจสอบความสอดคล้อง และการส่งออก

<p align="center">
  <img src="../images/th/studio-export.png" alt="เป้าหมายการส่งออก 32 ภาษาหน้าร้าน และการตรวจสอบความสอดคล้อง" width="100%" />
</p>

1. เปิดแท็บ **`Export`** (`Cmd/Ctrl+4`)
2. **เลือกเป้าหมายการส่งออก (ข้อกำหนดปี 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, ค่าเริ่มต้นที่จำเป็น), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`)
   - **Google Play Console**: โทรศัพท์แนวตั้ง (`1080×1920`, จำเป็น), โทรศัพท์แนวนอน (`1920×1080`), แท็บเล็ต `7"` (`1200×1920`), แท็บเล็ต `10"` (`1600×2560`)
   - คลิก **Recommended** เพื่อเปิดใช้งานค่าเริ่มต้นมาตรฐานปี 2026 ได้ในคลิกเดียว
3. **เพิ่มและจัดการภาษาหน้าร้านได้สูงสุด 32 ภาษา**:
   - คลิกเลือก **ชุดภาษาตามภูมิภาคแบบคลิกเดียว 5 ชุด**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`
   - หรือคลิกเลือกแต่ละชิปจาก **32 ภาษาหน้าร้านยอดนิยมของ App Store และ Google Play** (รวมถึง `ar` และ `he` พร้อมการจัดวาง **RTL** อัตโนมัติ, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` และภาษายุโรป/อเมริกาอื่น ๆ)
   - แต่ละแถวจะแสดงความครอบคลุมของพาดหัวสไลด์ (เช่น `4/4`) และรหัส Fastlane สำหรับ Apple/Google ที่จับคู่ไว้
4. **ตรวจสอบผลการประเมินความสอดคล้องของสโตร์**:
   - ดูแบนเนอร์ **Launch Readiness** (`Pass / Warn / Error`) และกรองระหว่าง `All`, `Issues` และ `Pass`
   - ShipApp ตรวจสอบจำนวนสไลด์ เป้าหมายอุปกรณ์ที่จำเป็น ช่องสี 24-bit RGB แบบทึบแสง (ไม่โดนตีกลับเรื่อง alpha) ขีดจำกัดขนาดไฟล์ Google Play ขนาดภาพ Feature Graphic และพาธไฟล์ต้นฉบับที่สูญหาย
   - คลิก **Re-check** ได้ทุกเมื่อหลังจากแก้ไขข้อมูล
5. **ส่งออกชุดแอสเซตเต็มรูปแบบ**:
   - คลิก **Export Full Asset Pack** (หรือกด `Cmd/Ctrl+E`) และติดตามแถบความคืบหน้าแบบเรียลไทม์
   - ShipApp จะบันทึกทั้งโครงสร้าง **`Standard`** (`app_store/`, `google_play/`, `icons/`), **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` และไฟล์ข้อความ SEO เมื่อมี `store_listings`), **`validation_report.json`** และไฟล์บีบอัดเสริม **`<app>_store_assets.zip`**
   - คลิก **Reveal Folder** เพื่อเปิดตรวจสอบไฟล์ที่ส่งออก

<p align="center">
  <img src="../images/th/output-screenshots.png" alt="ตัวอย่างภาพหน้าจอ App Store iPhone 6.3 ที่ส่งออกจาก ShipApp" width="100%" />
</p>

---

## 9. AI Studio — ข้อความ ASO/SEO การแปล ดีไซน์ และพื้นหลัง AI

<p align="center">
  <img src="../images/th/studio-ai.png" alt="พื้นที่ทำงาน ShipApp AI Studio" width="100%" />
</p>

เปิดแท็บ **`AI Studio`** (`Cmd/Ctrl+5`) เพื่อเชื่อมต่อผู้ให้บริการ AI ที่คุณต้องการ และช่วยงานเขียนคำโฆษณา การแปลภาษา การเลือกดีไซน์ รวมถึงการสร้างภาพพื้นหลังโดยอัตโนมัติ *(ดูตัวแปรสภาพแวดล้อมและรายละเอียดโมเดลทั้งหมดได้ที่ [เอกสารอ้างอิงการเชื่อมต่อ AI](../AI.md))*

### ขั้นตอนที่ 1: ตั้งค่าผู้ให้บริการ (จัดเก็บในเครื่องอย่างปลอดภัย)
- **แผงด้านซ้าย → AI Provider Settings**: เลือก `OpenAI`, `Gemini`, `Claude`, `Ollama` (รันในเครื่อง ไม่ต้องใช้ API key) หรือ `Custom` (endpoint ใดก็ได้ที่เข้ากันได้กับ OpenAI เช่น OpenRouter, Groq หรือ vLLM)
- กรอก **API Key**, **Base URL** และ **Model**
- สำหรับผู้ให้บริการที่รองรับเฉพาะข้อความ (`Claude`, `Ollama`) ให้ตั้งค่า **Image Provider Override** เป็น `OpenAI` หรือ `Gemini` หากต้องการสร้างรูปภาพด้วย AI ด้วย
- คลิก **Save Settings** — ข้อมูลรับรองจะถูกเก็บไว้อย่างเคร่งครัดใน `~/.config/shipapp/ai_config.json` ด้วยสิทธิ์ **`0600`** บน Unix **API key จะไม่ถูกเขียนลงใน `.shipapp.json` เด็ดขาด**
- คลิก **Test Connection** เพื่อตรวจสอบให้ขึ้นป้ายสีเขียว `READY`

### ขั้นตอนที่ 2: กรอกข้อมูลย่อของแอปและโทนเสียงแบรนด์
- อธิบายฟีเจอร์หลัก กลุ่มเป้าหมาย และจุดเด่นของแอปของคุณในช่อง **What does your app do?**
- เลือกชิป **Brand Tone**: `Professional`, `Playful`, `Minimal` หรือ `Bold`

### ขั้นตอนที่ 3: รันเวิร์กโฟลว์ AI ทั้ง 4 รูปแบบ
1. **ASO Copywriter**: เขียนป้ายกำกับ พาดหัว และคำบรรยายใหม่สำหรับทุกสไลด์รวมถึง Feature Graphic ในภาษาที่เลือกอยู่ พร้อมบันทึกเมตาดาตา SEO ของหน้าร้าน (`store_listings[locale]` แสดงตัวนับอักขระสด `Play /30 • Short /80 • iOS KW /100`)
2. **1-Click Translate & SEO Pack**: เลือกชุดภาษา (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`) จากนั้นคลิก:
   - **Translate** เพื่อแปลสไลด์ที่มีอยู่ Feature Graphic และรายการ SEO
   - **Full SEO Pack** (เปิด/ปิด **With AI BG** เพิ่มได้) เพื่อเขียนข้อความ SEO แบบเป็นธรรมชาติพร้อมภาพพื้นหลัง AI ที่เหมาะกับวัฒนธรรมของแต่ละภาษา
3. **AI Design Director**: เลือกเทมเพลตที่เหมาะสมที่สุดจาก **เทมเพลตในตัว 100 แบบ** ของ ShipApp สร้างชุดสี hex ที่กลมกลืนและเลย์เอาต์แต่ละสไลด์ แล้วนำไปใช้ใน **ขั้นตอนเดียวที่สามารถเลิกทำได้** (`Cmd/Ctrl+Z`)
4. **AI Image Generator**: เลือก `Slide BG`, `Feature BG` หรือ `App Icon` เลือก **`All Locales`** หรือ **`Only <active_locale>`** (`localized_background_images[locale]`) ป้อนพรอมต์ภาพ (หลีกเลี่ยงการใส่ตัวอักษรในพื้นหลัง) แล้วคลิก **Generate & Apply** ใช้ **Clear BG** เพื่อย้อนกลับ

เมตาดาตา SEO เหตุผลการออกแบบ และสรุปการแปลทั้งหมดจะปรากฏขึ้นทันทีในแผง **AI Output Preview**

---

## 10. Headless CLI และระบบอัตโนมัติ CI/CD

ใช้งาน `shipapp` CLI โดยตรงในสคริปต์หรือไปป์ไลน์ CI/CD:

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

ไดเรกทอรี Fastlane ที่สร้างให้อัตโนมัติเมื่อใช้ `--layout both` (หรือ `fastlane`):
- **iOS (`deliver`)**: ตั้งค่า `screenshots_path` ไปที่ `<out>/fastlane/screenshots`
- **Android (`supply`)**: ตั้งค่า `metadata_path` ไปที่ `<out>/fastlane/metadata/android`

---

## 11. การเผยแพร่อัตโนมัติด้วยเซิร์ฟเวอร์ MCP (`shipapp-mcp`)

ShipApp มาพร้อมเซิร์ฟเวอร์ **Model Context Protocol (MCP)** แบบ stdio และ headless ที่เขียนด้วย Rust ล้วน (`shipapp-mcp` หรือ `shipapp mcp`) พร้อม **45 เครื่องมือ (tools)**, **4 ทรัพยากร (resources)** และ **4 พรอมต์ (prompts)** เพื่อเชื่อมต่อผู้ช่วย AI (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) เข้ากับ **Google Play Console** และ **Apple App Store Connect** โดยตรง

### การตรวจสอบอย่างรวดเร็ว
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### เวิร์กโฟลว์การเผยแพร่อย่างปลอดภัย
1. ตั้งค่าไฟล์ JSON ของ Google Play Service Account (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) และคีย์ `.p8` ของ Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`)
2. เพิ่ม `shipapp-mcp` ลงในไฟล์ตั้งค่าไคลเอนต์ MCP ของคุณ (ดูตัวอย่าง JSON ได้ที่ [เอกสารอ้างอิงเซิร์ฟเวอร์ MCP](../MCP.md))
3. รันแบบ **dry-run ก่อนเสมอ** (`dry_run=true`, ค่าเริ่มต้น): ตรวจสอบชื่อแอป คีย์เวิร์ด คำอธิบาย ขนาดภาพ และรายการเรียก API ที่วางแผนไว้
4. รันการอัปโหลดจริงเมื่อพร้อมเท่านั้น (`dry_run=false` หรือแฟล็ก `--live` ใน CLI) โดยการแก้ไขใน Google Play จะยังไม่ถูกคอมมิตโดยค่าเริ่มต้น (`commit_google_play=false` / ไม่ใส่ `--commit-play`) และการส่งตรวจ Apple App Review จะยังเป็นฉบับร่าง (`confirm_submit=false`) จนกว่าคุณจะยืนยันอย่างชัดเจน

---

### เอกสารที่เกี่ยวข้อง
- **[README](../i18n/README.th.md)** — ภาพรวมโปรเจกต์ ตารางข้อกำหนดสโตร์ปี 2026 และป้ายสถานะ CI/CD
- **[เอกสารอ้างอิงการเชื่อมต่อ AI](../AI.md)** — ผู้ให้บริการ AI ทั้ง 5 ราย ตัวแปรสภาพแวดล้อม `ai_config.json` (`0600`) และแฟล็ก CLI
- **[เอกสารอ้างอิงเซิร์ฟเวอร์ MCP](../MCP.md)** — การตั้งค่าข้อมูลรับรอง การกำหนดค่า IDE/เอเจนต์ และเอกสารอ้างอิงครบทั้ง 45 เครื่องมือ
