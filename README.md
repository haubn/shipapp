# ShipApp — Studio tạo bộ ảnh App Store & Google Play trên GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

**ShipApp** là ứng dụng desktop đa nền tảng (macOS / Linux / Windows) viết bằng Rust trên nền **GPUI 0.3 / GPUI Kit 1.2**, giúp nhà phát triển tạo trọn bộ ảnh chuẩn bị upload lên **Apple App Store Connect** và **Google Play Console** (cập nhật chuẩn kích thước 2026).

> **English summary:** ShipApp is a cross-platform Rust desktop studio built with **GPUI / GPUI Kit** (plus a headless CLI) that generates complete App Store & Google Play store asset packs: marketing screenshots with vector device frames, Google Play Feature Graphic (`1024×500`), iOS/Android App Icon packs (`AppIcon.appiconset` + `res/mipmap-*`), multi-language localizations, `.shipapp.json` projects, automated compliance validation, Fastlane (`deliver`/`supply`) folder structures, and `.zip` archives.

<p align="center">
  <img src="docs/images/studio-screenshots.png" alt="ShipApp — Screenshot Studio trên GPUI" width="100%" />
</p>

## Giao diện Studio

| Storefront Preview (App Store / Google Play) | Feature Graphic Studio (`1024 × 500`) |
| :---: | :---: |
| ![Storefront Preview](docs/images/studio-storefront.png) | ![Feature Graphic Studio](docs/images/studio-feature-graphic.png) |

| App Icon Pack & Mockup thực tế | Export, Launch Readiness & Kiểm tra chuẩn Store |
| :---: | :---: |
| ![App Icon Pack](docs/images/studio-icon-pack.png) | ![Export & Launch Readiness](docs/images/studio-export.png) |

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

1. **Screenshot Studio**
   - Quản lý nhiều slide (1–10 slide): thêm, nhân bản, đổi thứ tự, xóa; thanh trái chia tab `Slides | Templates`.
   - Chế độ xem trung tâm chuyển nhanh `Editor | App Store | Google Play` (mô phỏng trang Store thực tế kèm thanh HUD nổi zoom `Fit / +/-` và ẩn/hiện tùy chọn).
   - Khung thiết bị vector sắc nét: iPhone Dynamic Island (Titanium Dark / Silver), Android punch-hole (Dark / Light), iPad / Tablet, và chế độ không khung (**Frameless**).
   - 5 bố cục minh họa bằng thẻ schematic trực quan: Chữ trên (`Text Top`), Chữ dưới (`Text Bottom`), Chỉ máy (`Centered`), Nghiêng trái (`Tilt Left`), Nghiêng phải (`Tilt Right`).
   - Nền đa dạng: Màu đơn (`Solid`), Gradient tuyến tính tùy góc (`Linear Gradient`), và `Mesh Glow` kèm tùy chọn lưới trang trí; chọn màu trực tiếp bằng `ColorSelect` và áp dụng nhanh style sang mọi slide.
   - Nhập tiêu đề / phụ đề nhiều dòng bằng `Textarea`, kéo-thả trực tiếp ảnh **PNG / JPG / WebP** vào vùng canvas hoặc thẻ Drop Zone.
   - 6 mẫu thiết kế (Templates) dựng sẵn, áp dụng cho 1 slide hoặc toàn bộ dự án.
   - Hỗ trợ tiếng Việt có dấu đầy đủ nhờ `cosmic-text`.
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
4. **Đa ngôn ngữ & Ma trận độ phủ (Localizations Coverage Matrix)**
   - Mặc định `vi` và `en-US`; thêm nhanh `ja`, `ko`, `zh-Hans`, `fr-FR`, `de-DE`, `es-ES` hoặc mã locale tùy chỉnh.
   - Hỗ trợ nội dung chữ riêng và ảnh chụp màn hình override theo từng ngôn ngữ, kèm bảng theo dõi độ phủ bản địa hóa trước khi xuất.
5. **Kiểm tra chuẩn Store tự động (Validator & Launch Readiness)**
   - Banner tổng quan mức độ sẵn sàng (Launch Readiness), danh sách kiểm tra có bộ lọc (`All / Error / Warn / Pass`) và xác minh header file thực tế sau khi xuất (kích thước, kênh alpha RGB8/RGBA8, giới hạn dung lượng, đường dẫn ảnh nguồn).
   - Lưu báo cáo `validation_report.json` cùng bộ ảnh xuất.
6. **Xuất Standard / Fastlane (`deliver` & `supply`) / Both + ZIP**
   - Thanh tiến trình xuất theo thời gian thực ngay trong tab Export.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` và `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Đóng gói tùy chọn `<app>_store_assets.zip`.
7. **Trải nghiệm studio desktop: Undo/Redo, Phím tắt, Status Bar, VI/EN & Theme**
   - Lịch sử **Undo / Redo** có giới hạn và gộp thao tác gõ phím liên tiếp (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Phím tắt nhanh: `Cmd/Ctrl+S` (Lưu), `Cmd/Ctrl+Shift+S` (Lưu thành), `Cmd/Ctrl+O` (Mở), `Cmd/Ctrl+E` (Xuất), `Cmd/Ctrl+N` (Thêm slide), `Cmd/Ctrl+D` (Nhân bản slide), `Cmd/Ctrl+1..4` (Chuyển tab), `Cmd/Ctrl+=/- /0` (Zoom).
   - Thanh trạng thái (Status Bar) dưới cùng hiển thị tệp dự án/trạng thái chưa lưu, locale, thông số target, số bước undo và nút kiểm tra chuẩn Store.
   - Song ngữ giao diện **VI / EN** & **Dark / Light theme** chuyển trực tiếp trên thanh tiêu đề.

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
