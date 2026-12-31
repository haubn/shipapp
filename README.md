# ShipApp — Studio tạo bộ ảnh App Store & Google Play trên GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

**ShipApp** là ứng dụng desktop đa nền tảng (macOS / Linux / Windows) viết bằng Rust trên nền **GPUI 0.3 / GPUI Kit 1.2**, giúp nhà phát triển tạo trọn bộ ảnh chuẩn bị upload lên **Apple App Store Connect** và **Google Play Console** (cập nhật chuẩn kích thước 2026).

> **English summary:** ShipApp is a cross-platform Rust desktop studio built with **GPUI / GPUI Kit** (plus a headless CLI) that generates complete App Store & Google Play store asset packs: **100 built-in templates** across 10 categories + **custom reusable templates** with a full **drag-and-drop canvas**, Google Play Feature Graphic (`1024×500`), iOS/Android App Icon packs (`AppIcon.appiconset` + `res/mipmap-*`), a **12-language Studio UI**, **25 popular App Store & Google Play locales** (with one-click regional packs, starter copy, Fastlane mapping, and multi-script/RTL rendering), `.shipapp.json` projects, automated compliance validation, Fastlane (`deliver`/`supply`) folder structures, and `.zip` archives.

<p align="center">
  <img src="docs/images/studio-screenshots.png" alt="ShipApp — Screenshot Studio trên GPUI" width="100%" />
</p>

## Giao diện Studio

| Thư viện 100+ Mẫu & Mẫu tự thiết kế (Kéo thả) | Storefront Preview (App Store / Google Play) |
| :---: | :---: |
| ![100+ Template Gallery](docs/images/studio-templates.png) | ![Storefront Preview](docs/images/studio-storefront.png) |

| Feature Graphic Studio (`1024 × 500`) | App Icon Pack & Mockup thực tế |
| :---: | :---: |
| ![Feature Graphic Studio](docs/images/studio-feature-graphic.png) | ![App Icon Pack](docs/images/studio-icon-pack.png) |

### Export, Launch Readiness & Quản lý 25 ngôn ngữ Store
<p align="center">
  <img src="docs/images/studio-export.png" alt="Export, Launch Readiness & 25 Store Locales" width="100%" />
</p>

## Ảnh mẫu xuất trực tiếp từ ShipApp

### Bộ ảnh App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="docs/images/output-screenshots.png" alt="Bộ 4 ảnh App Store iPhone 6.3 xuất trực tiếp từ ShipApp" width="100%" />
</p>

### Google Play Feature Graphic (`1024 × 500 px`, tự ẩn đường lưới vùng an toàn)
<p align="center">
  <img src="docs/images/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 xuất trực tiếp từ ShipApp" width="80%" />
</p>

## Tính năng chính

1. **Screenshot Studio, 100+ Mẫu & Kéo thả Canvas**
   - Quản lý nhiều slide (1–10 slide): thêm, nhân bản, **kéo thả đổi thứ tự slide**, xóa; thanh trái chia tab `Slides | Mẫu (100+)`.
   - Chế độ xem trung tâm chuyển nhanh `Thiết kế | App Store | Play | 100+ Mẫu` kèm thanh HUD nổi zoom `Fit / +/-` và nút bật/tắt khung kéo thả.
   - **100 mẫu thiết kế dựng sẵn** chia đều cho **10 nhóm ngành** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) với tìm kiếm nhanh, lọc sáng/tối và **8 họa tiết nền** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Mẫu tự thiết kế (Custom Templates)**: lưu slide đang chỉnh thành mẫu dùng lại hoặc nhân bản mẫu bất kỳ để tùy biến (lưu đồng thời trong `.shipapp.json` và thư viện máy `~/.config/shipapp/custom_templates.json`).
   - **Kéo thả trực tiếp kiểu Canva**: kéo mẫu thả vào canvas hoặc thẻ Slide; kéo **9 thành phần thiết kế** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) từ tab **`Lớp`** thả đúng tọa độ; kéo trực tiếp khối chữ, khung thiết bị và các lớp overlay kèm đường gióng **bắt dính trung tâm (magnetic center-snap)** và phím xóa nhanh.
   - **8 bố cục** minh họa bằng thẻ schematic trực quan (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) cùng khung iPhone Dynamic Island, Android punch-hole, iPad/Tablet và chế độ không khung (**Frameless**).
   - Nền đa dạng: Màu đơn (`Solid`), Gradient tuyến tính tùy góc, và `Mesh Glow`; chọn màu trực tiếp bằng `ColorSelect` và kéo-thả ảnh **PNG / JPG / WebP** vào canvas.
2. **Google Play Feature Graphic Studio (`1024 × 500`)**
   - Bố cục banner 3 kiểu hiển thị bằng thẻ schematic trực quan, đồng bộ màu từ Slide 1, `Textarea` nhiều dòng, `ColorSelect` và kéo-thả ảnh màn hình xem trước trực tiếp vào stage.
   - Đường lưới vùng an toàn (Safe-Zone Guide) **chỉ hiển thị khi xem trước**, tự động ẩn khi xuất file thật.
3. **App Icon Pack Generator**
   - Kéo-thả hoặc chọn ảnh nguồn PNG / JPG / WebP / **SVG** (`resvg`).
   - Xem trước tức thì với 5 mặt nạ (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **mockup iOS Home Screen & Google Play Listing**, cùng dải kiểm tra độ rõ ở kích thước nhỏ.
   - Tự động xuất:
     - `icons/app_store/AppStore_1024x1024.png` (PNG **24-bit RGB**, không kênh alpha)
     - `icons/google_play/PlayStore_512x512.png` (PNG **32-bit RGBA**, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` kèm `Contents.json` chuẩn Xcode (18 kích thước)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Đa ngôn ngữ: 25 ngôn ngữ Store phổ biến & Render đa chữ viết / RTL**
   - Hỗ trợ **25 ngôn ngữ phổ biến** trên App Store Connect & Google Play Console (`vi`, `en-US`, `en-GB`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `fr-FR`, `de-DE`, `pt-BR`, `pt-PT`, `it`, `ru`, `id`, `th`, `ms`, `ar`, `hi`, `tr`, `nl-NL`, `pl`, `uk`, `sv`) cùng mã BCP-47 tùy chỉnh.
   - **4 gói thêm nhanh 1 chạm**: `Global Top 5`, `Southeast Asia`, `Europe`, `East Asia`.
   - Tự động điền nội dung mẫu bản địa hóa (starter copy) cho từng ngôn ngữ, hiển thị ánh xạ mã **Fastlane iOS/Play**, theo dõi ma trận độ phủ slide và hỗ trợ override ảnh chụp màn hình riêng theo ngôn ngữ.
   - Tự động chọn font hệ thống phù hợp cho chữ **CJK (Nhật/Hàn/Trung)**, **Thái**, **Devanagari**, **Cyrillic**, **tiếng Việt** và tự động căn phải (**RTL**) cho **tiếng Ả Rập** (`ar`).
5. **Kiểm tra chuẩn Store tự động (Validator & Launch Readiness)**
   - Banner tổng quan mức độ sẵn sàng (Launch Readiness), danh sách kiểm tra có bộ lọc (`All / Error / Warn / Pass`) và xác minh header file thực tế sau khi xuất (kích thước, kênh alpha RGB8/RGBA8, giới hạn dung lượng, đường dẫn ảnh nguồn).
   - Lưu báo cáo `validation_report.json` cùng bộ ảnh xuất.
6. **Xuất Standard / Fastlane (`deliver` & `supply`) / Both + ZIP**
   - Thanh tiến trình xuất theo thời gian thực ngay trong tab Export.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` và `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Đóng gói tùy chọn `<app>_store_assets.zip`.
7. **Trải nghiệm studio desktop: 12 ngôn ngữ giao diện, Undo/Redo, Phím tắt, Status Bar & Theme**
   - **12 ngôn ngữ giao diện Studio** chọn qua menu Popover trên header (tự lưu cấu hình): `Tiếng Việt`, `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Français`, `Deutsch`, `Português`, `Bahasa Indonesia`, `ภาษาไทย`.
   - Lịch sử **Undo / Redo** có giới hạn và gộp thao tác gõ phím liên tiếp (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Phím tắt nhanh: `Cmd/Ctrl+S` (Lưu), `Cmd/Ctrl+Shift+S` (Lưu thành), `Cmd/Ctrl+O` (Mở), `Cmd/Ctrl+E` (Xuất), `Cmd/Ctrl+N` (Thêm slide), `Cmd/Ctrl+D` (Nhân bản slide), `Cmd/Ctrl+1..4` (Chuyển tab), `Cmd/Ctrl+=/- /0` (Zoom).
   - Thanh trạng thái (Status Bar) dưới cùng hiển thị tệp dự án/trạng thái chưa lưu, locale, thông số target, số bước undo và nút kiểm tra chuẩn Store.
   - Chuyển nhanh **Dark / Light theme** trực tiếp trên thanh tiêu đề.

## Bảng kích thước chuẩn 2026

| Nền tảng | Target | Kích thước | Định dạng xuất |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(bắt buộc)* | `1206 × 2622` | PNG RGB 24-bit / JPEG (no alpha) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG RGB 24-bit / JPEG (no alpha) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG RGB 24-bit / JPEG (no alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG RGB 24-bit / JPEG (no alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG RGB 24-bit / JPEG (no alpha) |
| Google Play | Phone Portrait *(bắt buộc 2–8 ảnh)* | `1080 × 1920` | PNG RGB 24-bit / JPEG (`<= 8 MB`) |
| Google Play | Phone Landscape | `1920 × 1080` | PNG RGB 24-bit / JPEG (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG RGB 24-bit / JPEG (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | PNG RGB 24-bit / JPEG (no alpha) |
| Store Icons | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (no alpha) / RGBA8 (`<= 1024 KB`) |

## Yêu cầu hệ thống

- **Rust** toolchain mới (edition 2024, đã kiểm thử với `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Desktop development with C++).

## Cách sử dụng

### Chạy ứng dụng desktop GPUI
```bash
cargo run
```

### Chạy chế độ dòng lệnh (CLI) cho CI/CD
```bash
# Tạo file dự án mẫu song ngữ VI / EN
cargo run -- init-demo ./demo.shipapp.json

# Kiểm tra tuân thủ chuẩn App Store & Google Play
cargo run -- validate ./demo.shipapp.json --lang vi

# Xuất trọn bộ ảnh (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Tích hợp Fastlane sau khi xuất:
- **iOS (`deliver`)**: trỏ `screenshots_path` tới `<out>/fastlane/screenshots`.
- **Android (`supply`)**: trỏ `metadata_path` tới `<out>/fastlane/metadata/android`.

## Kiểm thử

```bash
cargo test --workspace
cargo clippy --workspace --all-targets
```

## GitHub Actions (CI & Release)

Dự án đã cấu hình sẵn 2 workflow tự động build cho **macOS (ARM64 & Intel)**, **Windows (x64)** và **Linux (x64)** trên **3 runner** (giảm tải hàng đợi macOS):

- **[.github/workflows/ci.yml](.github/workflows/ci.yml)**: Chạy khi push lên `main`, mở Pull Request hoặc kích hoạt thủ công (`workflow_dispatch`).
  - `lint-and-test`: chạy `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked` và `cargo test -p shipapp-app --locked` trên `ubuntu-latest`.
  - `build`: build bản release trên 3 runner (`macos-15` build native `aarch64-apple-darwin` và cross-compile `x86_64-apple-darwin` kèm kiểm tra `lipo -archs`; `windows-latest` cho `x86_64-pc-windows-msvc`; `ubuntu-latest` cho `x86_64-unknown-linux-gnu`), chạy smoke-test CLI và upload artifact kèm checksum `.sha256` (macOS đóng gói `ShipApp.app` trong `.tar.gz`, Linux `.tar.gz`, Windows `.zip`).
  - Khi kích hoạt thủ công qua `workflow_dispatch`, có thể chọn pool runner macOS (`macos_runner`: `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](.github/workflows/release.yml)**: Chạy khi push tag `v*` (hoặc `workflow_dispatch` kèm tùy chọn `macos_runner`), dùng cùng cấu hình 3 runner để xuất cả 4 gói release kèm version trong `Info.plist`, tạo `SHA256SUMS.txt` và tự động phát hành **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Kiến trúc Workspace

- `crates/shipapp-core`: Mô hình dự án (`.shipapp.json`), spec kích thước 2026, i18n VI/EN, 6 template thiết kế, bộ render CPU `tiny-skia` + `cosmic-text` + `resvg`, validator và batch exporter/ZIP.
- `crates/shipapp-app`: Ứng dụng desktop GPUI (`gpui-kit`) + CLI (`clap`).
