# Hướng dẫn sử dụng ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · **Tiếng Việt** · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.vi.md) · [Tài liệu tích hợp AI](../AI.md) · [Tài liệu máy chủ MCP](../MCP.md)

Chào mừng bạn đến với **Hướng dẫn sử dụng ShipApp** từng bước có hình ảnh minh họa. ShipApp là ứng dụng studio desktop đa nền tảng viết bằng Rust, xây dựng trên **GPUI 0.3 / GPUI Kit 1.2** (kèm theo headless CLI và **máy chủ MCP**) giúp thiết kế, kiểm tra tính hợp lệ, dịch thuật và xuất bản tài nguyên cho **Apple App Store Connect** và **Google Play Console** (theo thông số kỹ thuật năm 2026).

## Mục lục

1. [Bắt đầu & Cài đặt](#1-bắt-đầu--cài-đặt)
2. [Tổng quan không gian làm việc & Phím tắt](#2-tổng-quan-không-gian-làm-việc--phím-tắt)
3. [Thiết kế ảnh chụp màn hình App Store & Google Play](#3-thiết-kế-ảnh-chụp-màn-hình-app-store--google-play)
4. [100+ mẫu, thiết kế tùy chỉnh & lớp phủ kéo thả](#4-100-mẫu-thiết-kế-tùy-chỉnh--lớp-phủ-kéo-thả)
5. [Xem trước trang cửa hàng — App Store & Google Play](#5-xem-trước-trang-cửa-hàng--app-store--google-play)
6. [Studio Feature Graphic Google Play (`1024 × 500`)](#6-studio-feature-graphic-google-play-1024--500)
7. [Trình tạo bộ biểu tượng ứng dụng](#7-trình-tạo-bộ-biểu-tượng-ứng-dụng)
8. [Bản địa hóa (32 ngôn ngữ cửa hàng), kiểm tra tuân thủ & xuất](#8-bản-địa-hóa-32-ngôn-ngữ-cửa-hàng-kiểm-tra-tuân-thủ--xuất)
9. [AI Studio — Nội dung ASO/SEO, dịch thuật, thiết kế & hình nền AI](#9-ai-studio--nội-dung-asoseo-dịch-thuật-thiết-kế--hình-nền-ai)
10. [Headless CLI & tự động hóa CI/CD](#10-headless-cli--tự-động-hóa-cicd)
11. [Tự động xuất bản với máy chủ MCP (`shipapp-mcp`)](#11-tự-động-xuất-bản-với-máy-chủ-mcp-shipapp-mcp)

---

## 1. Bắt đầu & Cài đặt

### Tùy chọn A: Tải bản phát hành dựng sẵn
Tải gói nén dành cho nền tảng của bạn từ **GitHub Releases** (mỗi gói đều bao gồm cả ứng dụng Studio/CLI `shipapp` lẫn máy chủ headless `shipapp-mcp`, kèm theo tệp `SHA256SUMS.txt`):
- **macOS (Apple Silicon & Intel)**: `shipapp-<version>-macos-arm64.tar.gz` hoặc `shipapp-<version>-macos-x64.tar.gz` (chứa `ShipApp.app` và `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` và `shipapp-mcp.exe`).
- **Windows ARM64**: `shipapp-<version>-windows-arm64.zip`.
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` và `shipapp-mcp`).

> [!NOTE]
> **macOS Gatekeeper ("ShipApp is damaged and can't be opened")**: Các bản phát hành dựng khi chưa cấu hình Apple Developer ID & Notarization được ký ad-hoc. Nếu macOS hiện cảnh báo này sau khi tải về, hãy gỡ cờ quarantine một lần bằng Terminal:
> ```bash
> xattr -cr /Applications/ShipApp.app
> xattr -cr /path/to/shipapp-mcp
> ```

### Tùy chọn B: Biên dịch từ mã nguồn
Yêu cầu: bộ công cụ Rust (edition 2024, đã kiểm thử với `rustc 1.100`).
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

### Khởi chạy lần đầu & tệp dự án
1. **Đổi ngôn ngữ giao diện Studio** (20 ngôn ngữ, mặc định **English**): nhấp vào nhãn ngôn ngữ (`EN`) ở góc trên bên phải thanh tiêu đề để mở bảng chọn 3 cột. Lựa chọn của bạn sẽ được tự động lưu lại cho các lần mở sau.
2. **Chuyển đổi giao diện Sáng / Tối**: nhấp vào biểu tượng mặt trời/mặt trăng ở góc trên bên phải thanh tiêu đề.
3. **Tạo, mở hoặc lưu dự án `.shipapp.json`**:
   - Dùng các biểu tượng **Mới / Mở / Lưu** trên thanh tiêu đề hoặc nhấn `Cmd/Ctrl+O` (Mở), `Cmd/Ctrl+S` (Lưu) và `Cmd/Ctrl+Shift+S` (Lưu thành).
   - Bạn cũng có thể khởi tạo trực tiếp một dự án mẫu đã bản địa hóa từ CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Tổng quan không gian làm việc & Phím tắt

<p align="center">
  <img src="../images/vi/studio-screenshots.png" alt="Tổng quan không gian làm việc ShipApp Studio" width="100%" />
</p>

Không gian làm việc của ShipApp được chia thành năm khu vực rõ ràng:
1. **Thanh tiêu đề trên cùng**: Tên ứng dụng, nút **Hoàn tác / Làm lại**, các thẻ chính (**Ảnh chụp màn hình**, **Feature Graphic**, **Biểu tượng**, **Xuất**, **AI Studio**), menu **Ngôn ngữ nội dung** đang hoạt động (`en-US`), nút **Mới / Mở / Lưu**, bộ chọn **Ngôn ngữ giao diện** (`EN`), nút chuyển **Chủ đề** và nút **Xuất** nhanh.
2. **Thanh bên trái**: Chuyển đổi giữa `Slides (1–10)` (thêm, nhân bản, kéo thả sắp xếp lại, xóa) và bảng chọn nhanh `Presets (100+)`.
3. **Khu vực trung tâm**: Khung vẽ trực tiếp với bộ chuyển chế độ (`Editor | App Store | Play | 100+ Presets`), các chip thiết bị đích (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) và thanh HUD nổi ở dưới cùng để điều hướng slide, **Thu phóng (`Fit / +/-`)**, bật/tắt điểm kéo và **Chọn ảnh…**.
4. **Bảng kiểm tra bên phải**: Các điều khiển theo ngữ cảnh được chia thành từng thẻ (`Content | Design | Layers | Device` đối với Ảnh chụp màn hình; `Content | Design` đối với Feature Graphic).
5. **Thanh trạng thái dưới cùng**: Hiển thị tệp dự án hiện tại cùng dấu chấm chưa lưu, ngôn ngữ đang hoạt động, slide đang chọn, kích thước đích, số bước hoàn tác và tóm tắt tuân thủ trực tiếp (`Pass / Warn / Error`).

### Phím tắt

| Thao tác | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Hoàn tác / Làm lại | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Lưu / Lưu thành | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Mở dự án | `Cmd+O` | `Ctrl+O` |
| Xuất gói tài nguyên | `Cmd+E` | `Ctrl+E` |
| Thêm / Nhân bản slide | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Chuyển thẻ Studio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Phóng to / Thu nhỏ / Đặt lại | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Việc gõ văn bản được tự động gộp nhóm trong lịch sử Hoàn tác/Làm lại nên khi nhấn `Cmd/Ctrl+Z`, các thay đổi được hoàn tác theo từng bước hợp lý và mượt mà.)*

---

## 3. Thiết kế ảnh chụp màn hình App Store & Google Play

1. **Quản lý slide (1–10)**
   - Nhấp **+ Add slide** (hoặc nhấn `Cmd/Ctrl+N`) để tạo slide mới.
   - Kéo bất kỳ thẻ slide nào ở thanh bên trái để sắp xếp lại thứ tự; dùng các nút trên thẻ để nhân bản hoặc xóa.
   - Apple App Store chấp nhận **1–10** ảnh chụp màn hình cho mỗi kích thước hiển thị; Google Play khuyến nghị **2–8** ảnh chụp màn hình cho mỗi loại thiết bị.
2. **Nhập ảnh chụp màn hình ứng dụng**
   - Kéo và thả ảnh chụp màn hình **PNG / JPG / WebP** trực tiếp vào khung vẽ trung tâm, hoặc nhấp **Pick Image…** trên thanh HUD dưới cùng.
   - Trong thẻ **`Content`** ở bên phải, dùng **Base screenshot** cho ảnh mặc định dùng chung, hoặc **Locale override** để cung cấp ảnh chụp màn hình ứng dụng riêng theo từng ngôn ngữ đang hoạt động.
3. **Chỉnh sửa nội dung bản địa hóa & kiểu chữ**
   - Chọn ngôn ngữ cửa hàng đang hoạt động từ menu biểu tượng quả địa cầu trên thanh tiêu đề (ví dụ: `en-US`, `vi`, `ja`).
   - Chỉnh sửa **Nhãn (Badge)**, **Tiêu đề (Headline)** (nhấn `Enter` để ngắt dòng thủ công) và **Phụ đề (Subtitle)**.
   - Chọn kiểu chữ **`Auto (Multilingual)`** (khuyến nghị) để ShipApp tự động chọn phông chữ hệ thống gốc cho CJK, tiếng Thái, Devanagari, Hy Lạp, Kirin, Ả Rập và Do Thái. Điều chỉnh **Kích thước tiêu đề** bằng thanh trượt.
4. **Tùy chỉnh hình nền (thẻ `Design`)**
   - Chuyển đổi giữa các kiểu **Solid** (màu đơn), **Linear Gradient** (chuyển sắc tuyến tính kèm thanh trượt góc) và **Mesh Glow** (hiệu ứng ánh sáng lưới) bằng bộ chọn màu `ColorSelect`.
   - Áp dụng bất kỳ **8 họa tiết nền** nào: `None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split` và `Glow Grid`.
   - Nhấp **Apply to All** để sao chép phong cách cho tất cả slide mà không ghi đè nội dung văn bản đã bản địa hóa.
5. **Chọn bố cục & khung thiết bị (thẻ `Device`)**
   - Chọn từ **8 bố cục**: `Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right` và `Hero Peek`.
   - Chuyển đổi khung thiết bị (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** hoặc **Frameless** không khung) và tinh chỉnh tỷ lệ, đổ bóng cùng độ lệch X/Y.
   - Bạn cũng có thể bật **điểm kéo (drag handles)** ở thanh HUD dưới cùng và kéo trực tiếp khối văn bản hoặc khung thiết bị trên khung vẽ với đường dẫn căn giữa từ tính.

---

## 4. 100+ mẫu, thiết kế tùy chỉnh & lớp phủ kéo thả

<p align="center">
  <img src="../images/vi/studio-templates.png" alt="Thư viện 100+ mẫu và thiết kế tùy chỉnh của ShipApp" width="100%" />
</p>

1. **Duyệt & lọc 100 mẫu dựng sẵn**
   - Nhấp **`100+ Presets`** trên thanh chế độ ở giữa (hoặc thẻ **`Presets (100+)`** ở thanh bên trái).
   - Lọc theo **10 danh mục**: `Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food` và `Minimal & Luxury`.
   - Kết hợp từ khóa tìm kiếm với các nút chọn tông màu **All / Dark / Light** để thu hẹp nhanh phong cách mong muốn.
2. **Áp dụng hoặc kéo mẫu vào slide**
   - Nhấp **Apply** để áp dụng phong cách cho slide hiện tại, hoặc **All** để đồng bộ giao diện cho toàn bộ bộ slide mà vẫn giữ nguyên nội dung văn bản.
   - Kéo bất kỳ thẻ mẫu nào thả trực tiếp lên một thẻ slide ở thanh bên trái hoặc vào khung biên tập ở giữa.
3. **Tạo & lưu mẫu tùy chỉnh**
   - Nhập tên trên thanh mẫu và nhấp **Save Slide Preset** để lưu thiết kế slide hiện tại thành mẫu tái sử dụng (được lưu ở cả `.shipapp.json` lẫn `~/.config/shipapp/custom_templates.json`).
   - Nhấp biểu tượng tùy chỉnh/nhân bản trên bất kỳ mẫu dựng sẵn nào để sao chép sang mục **Custom** nhằm tiếp tục tinh chỉnh.
4. **Phần tử lớp phủ kéo thả (thẻ `Layers`)**
   - Mở thẻ **`Layers`** trong bảng kiểm tra bên phải để thêm hoặc kéo bất kỳ **9 phần tử lớp phủ** nào đặt đúng tọa độ trên khung vẽ: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` và `ImageSticker` (PNG/JPG/WebP/SVG).
   - Điều chỉnh văn bản, màu sắc, chiều rộng, độ mờ và góc xoay của lớp phủ; kéo phần tử trên khung vẽ với đường dẫn căn giữa từ tính; hoặc nhấp xóa để gỡ bỏ.

---

## 5. Xem trước trang cửa hàng — App Store & Google Play

<p align="center">
  <img src="../images/vi/studio-storefront.png" alt="Xem trước trang cửa hàng mô phỏng App Store và Google Play" width="100%" />
</p>

1. Nhấp **`App Store`** hoặc **`Play`** trên thanh chế độ trung tâm để mô phỏng cách toàn bộ băng chuyền ảnh chụp màn hình hiển thị trên trang giới thiệu thực tế.
2. Kiểm tra nhịp thị giác giữa các slide liền kề: sự xen kẽ màu nền, cân đối độ dài tiêu đề và khả năng đọc ở kích thước ảnh thu nhỏ.
3. Nhấp vào bất kỳ ảnh chụp màn hình nào trong trang cửa hàng mô phỏng để quay ngay về chỉnh sửa slide đó.
4. Thay đổi ngôn ngữ cửa hàng đang hoạt động ở menu trên cùng để kiểm tra song song các bộ sưu tập đã dịch cũng như bố cục **RTL** (`ar`, `he`).

---

## 6. Studio Feature Graphic Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/vi/studio-feature-graphic.png" alt="Studio Feature Graphic Google Play với đường dẫn vùng an toàn" width="100%" />
</p>

1. Mở thẻ **`Feature`** (`Cmd/Ctrl+2`).
2. Chọn một trong **3 bố cục banner** (`Text Left • Phone Right`, `Centered Minimal`, `Phone Left • Text Right`).
3. Chỉnh sửa **Badge**, **Headline** và **Tagline** bản địa hóa cho ngôn ngữ cửa hàng đang hoạt động.
4. Bật/tắt **Show App Icon** và **Show Phone Preview**. Mặc định, khung điện thoại xem trước tự động dùng Slide 1; bạn có thể kéo thả hoặc chọn ảnh chụp màn hình riêng nếu muốn.
5. Chuyển sang thẻ **`Design`** để tùy chỉnh màu sắc/họa tiết, hoặc nhấp **Sync colors from Slide 1** ở phía dưới để tự động đồng bộ theo ảnh chụp màn hình của bạn.
6. Đường nét đứt **Vùng an toàn (Safe-Zone Guide)** giúp giữ tiêu đề và biểu tượng không bị cắt ở các khu vực Google Play có thể xén — đường này **chỉ hiển thị khi xem trước** và **không bao giờ** xuất hiện trong tệp xuất ra.

<p align="center">
  <img src="../images/vi/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 đã xuất" width="80%" />
</p>

---

## 7. Trình tạo bộ biểu tượng ứng dụng

<p align="center">
  <img src="../images/vi/studio-icon-pack.png" alt="Trình tạo bộ biểu tượng ứng dụng và mockup cửa hàng" width="100%" />
</p>

1. Mở thẻ **`Icon`** (`Cmd/Ctrl+3`).
2. Kéo thả hoặc chọn biểu tượng nguồn hình vuông (**PNG / JPG / WebP / SVG** qua `resvg`), hoặc dùng biểu trưng chữ cái tích hợp sẵn được tùy chỉnh bằng **Tên ứng dụng** và màu sắc của bạn.
3. Kiểm tra biểu tượng trên **5 mặt nạ**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` và `Adaptive FG` (vùng an toàn 66%).
4. Xem trước khả năng hiển thị thực tế trong mockup **Màn hình chính iOS** và **Trang Google Play**, cùng dải **Kiểm tra độ rõ ở kích thước nhỏ** (`96px`, `64px`, `48px`, `32px`).
5. Bật/tắt các tùy chọn xuất ở bên phải:
   - **Flatten alpha for App Store**: xuất `icons/app_store/AppStore_1024x1024.png` dưới dạng PNG RGB 24-bit không trong suốt (tránh bị App Store Connect từ chối).
   - **Export Xcode `AppIcon.appiconset`**: tạo 18 biểu tượng iOS theo từng kích thước cùng tệp `Contents.json`.
   - **Export Android `res/mipmap-*`**: tạo `ic_launcher.png`, `ic_launcher_round.png` và `ic_launcher_foreground.png` từ `mdpi` → `xxxhdpi`.
   - Đồng thời xuất `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32-bit, `<= 1024 KB`).

---

## 8. Bản địa hóa (32 ngôn ngữ cửa hàng), kiểm tra tuân thủ & xuất

<p align="center">
  <img src="../images/vi/studio-export.png" alt="Cấu hình xuất, 32 ngôn ngữ cửa hàng và kiểm tra tuân thủ" width="100%" />
</p>

1. Mở thẻ **`Export`** (`Cmd/Ctrl+4`).
2. **Chọn đích xuất (Thông số năm 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, mặc định bắt buộc), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Phone Portrait (`1080×1920`, bắt buộc), Phone Landscape (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Nhấp **Recommended** để bật nhanh các mặc định chuẩn năm 2026 chỉ bằng một cú nhấp chuột.
3. **Thêm & quản lý tối đa 32 ngôn ngữ cửa hàng**:
   - Nhấp vào bất kỳ **5 gói khu vực một chạm** nào: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Hoặc chọn từng chip trong **32 ngôn ngữ App Store & Google Play phổ biến** (bao gồm `ar` và `he` tự động căn chỉnh **RTL**, cùng `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` và các ngôn ngữ châu Âu/châu Mỹ).
   - Mỗi hàng hiển thị mức độ bao phủ tiêu đề slide (ví dụ: `4/4`) và mã Fastlane Apple/Google được ánh xạ tương ứng.
4. **Xem kết quả kiểm tra tuân thủ cửa hàng**:
   - Theo dõi biểu ngữ **Mức độ sẵn sàng phát hành (Launch Readiness)** (`Pass / Warn / Error`) và lọc theo `All`, `Issues` hoặc `Pass`.
   - ShipApp kiểm tra số lượng slide, thiết bị đích bắt buộc, kênh RGB 24-bit không trong suốt (tránh lỗi bị từ chối do kênh alpha), giới hạn dung lượng Google Play, kích thước Feature Graphic và đường dẫn ảnh nguồn bị thiếu.
   - Nhấp **Re-check** bất cứ lúc nào sau khi chỉnh sửa.
5. **Xuất trọn bộ tài nguyên**:
   - Nhấp **Export Full Asset Pack** (hoặc nhấn `Cmd/Ctrl+E`) và theo dõi thanh tiến trình trực tiếp.
   - ShipApp xuất đồng thời cấu trúc **`Standard`** (`app_store/`, `google_play/`, `icons/`), **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` và các tệp văn bản SEO khi có `store_listings`), tệp **`validation_report.json`** và tùy chọn gói **`<app>_store_assets.zip`**.
   - Nhấp **Reveal Folder** để mở thư mục chứa các tệp đã xuất.

<p align="center">
  <img src="../images/vi/output-screenshots.png" alt="Mẫu ảnh chụp màn hình App Store iPhone 6.3 xuất bởi ShipApp" width="100%" />
</p>

---

## 9. AI Studio — Nội dung ASO/SEO, dịch thuật, thiết kế & hình nền AI

<p align="center">
  <img src="../images/vi/studio-ai.png" alt="Không gian làm việc ShipApp AI Studio" width="100%" />
</p>

Mở thẻ **`AI Studio`** (`Cmd/Ctrl+5`) để kết nối nhà cung cấp AI ưa thích của bạn và tự động hóa việc viết nội dung, bản địa hóa, chọn thiết kế cũng như tạo hình nền. *(Để biết đầy đủ biến môi trường và thông tin mô hình, hãy xem [Tài liệu tích hợp AI](../AI.md).)*

### Bước 1: Cấu hình nhà cung cấp (Lưu trữ cục bộ an toàn)
- **Bảng bên trái → AI Provider Settings**: chọn `OpenAI`, `Gemini`, `Claude`, `Ollama` (chạy cục bộ, không cần API key) hoặc `Custom` (mọi endpoint tương thích OpenAI như OpenRouter, Groq hoặc vLLM).
- Nhập **API Key**, **Base URL** và **Model**.
- Với các nhà cung cấp chỉ xử lý văn bản (`Claude`, `Ollama`), hãy đặt **Image Provider Override** thành `OpenAI` hoặc `Gemini` nếu bạn cũng muốn tạo hình ảnh bằng AI.
- Nhấp **Save Settings** — thông tin xác thực được lưu riêng trong `~/.config/shipapp/ai_config.json` với quyền **`0600`** trên Unix. **API key không bao giờ được ghi vào tệp `.shipapp.json`.**
- Nhấp **Test Connection** để xác nhận huy hiệu `READY` màu xanh lá.

### Bước 2: Điền mô tả ứng dụng & giọng điệu thương hiệu
- Mô tả các tính năng cốt lõi, đối tượng người dùng mục tiêu và điểm khác biệt chính trong mục **What does your app do?**.
- Chọn chip **Brand Tone**: `Professional`, `Playful`, `Minimal` hoặc `Bold`.

### Bước 3: Chạy bất kỳ luồng làm việc AI nào trong 4 luồng
1. **ASO Copywriter**: viết lại badge, headline và subtitle cho toàn bộ slide cùng Feature Graphic theo ngôn ngữ đang hoạt động, đồng thời lưu metadata cửa hàng SEO (`store_listings[locale]`, kèm bộ đếm giới hạn ký tự trực tiếp `Play /30 • Short /80 • iOS KW /100`).
2. **1-Click Translate & SEO Pack**: chọn một gói ngôn ngữ (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`), rồi nhấp:
   - **Translate** để dịch các slide hiện có, Feature Graphic và metadata SEO.
   - **Full SEO Pack** (tùy chọn bật **With AI BG**) để viết nội dung SEO bản ngữ và tạo hình nền AI phù hợp văn hóa cho từng ngôn ngữ.
3. **AI Design Director**: chọn mẫu phù hợp nhất từ **100 mẫu dựng sẵn** của ShipApp, tạo bảng màu hex đồng nhất cùng bố cục cho từng slide và áp dụng chỉ trong **một bước có thể hoàn tác** (`Cmd/Ctrl+Z`).
4. **AI Image Generator**: chọn `Slide BG`, `Feature BG` hoặc `App Icon`, chọn phạm vi **`All Locales`** hoặc **`Only <active_locale>`** (`localized_background_images[locale]`), nhập mô tả hình ảnh (tránh đưa chữ vào hình nền) và nhấp **Generate & Apply**. Dùng **Clear BG** để khôi phục.

Toàn bộ metadata SEO, giải thích lựa chọn thiết kế và tóm tắt bản dịch sẽ xuất hiện ngay trong bảng **AI Output Preview**.

### Router & Tài khoản (Gói miễn phí & Proxy Pool)
- Mở **`AI Studio → Router & Tài khoản`** để thêm nhanh nhiều tài khoản gói miễn phí hoặc cục bộ (`Gemini`, `Groq`, `OpenRouter`, `Cerebras`, `GitHub Models`, `Mistral`, `Ollama`).
- Gom tài khoản vào **Combo Model** ảo (mặc định: `shipapp-free-auto`) theo chiến lược `free_first_round_robin`, `round_robin`, `priority_failover` hoặc `least_used` để khi gặp lỗi `429`/hết quota sẽ tự động chuyển model ngay trong cùng một request.
- Gán proxy HTTP/HTTPS riêng cho từng tài khoản hoặc dùng **Proxy Pool** xoay vòng; proxy lỗi tự động vào cooldown 120s. Nhấn **Kiểm tra Proxy** (hoặc chạy `shipapp ai proxy-test`) để kiểm tra kết nối an toàn (ẩn mật khẩu).

### Hạn mức / Quota (Giới hạn, Ngân sách & Xuất CSV)
- Mở **`AI Studio → Hạn mức (Quota)`** để theo dõi và giới hạn **RPM**, **RPD**, req/tháng, **TPM**, **TPD**, token/tháng, ngân sách USD và giá **`$/Img`** cho từng tài khoản (lưu cục bộ tại `ai_quota_usage.json`, quyền `0600`).
- Bật/tắt chế độ **Chặn & tự chuyển khi hết quota**, xem bộ đếm reset UTC và header rate-limit từ provider, reset theo ngày/tháng/cooldown, hoặc nhấn **Xuất CSV** (hoặc `shipapp ai quota-export --out ./quotas.csv`).

### Local API Gateway (OpenAI + Anthropic & Nhật ký trực tiếp)
- Mở **`AI Studio → Local API`** để khởi chạy server cục bộ trên `127.0.0.1` hoặc `0.0.0.0` (LAN) kèm CORS và xác thực Bearer / `x-api-key`. Khi đã bật, ShipApp sẽ tự khởi động lại gateway ở lần mở ứng dụng tiếp theo.
- Kết nối ứng dụng ngoài qua chuẩn **OpenAI** (`POST /v1/chat/completions`, SSE, `GET /v1/models/<id>`, `POST /v1/images/generations`) hoặc **Anthropic Messages** (`POST /v1/messages`, JSON/SSE, dùng được cho Claude Code qua `ANTHROPIC_BASE_URL`).
- Dùng các nút **Copy** nhanh URL nội bộ, URL LAN và lệnh `curl` mẫu, đồng thời theo dõi/xóa lịch sử request tại mục **Nhật ký Request & Failover** (`GET /v1/router/logs`, `POST /v1/router/logs/clear`).

---

## 10. Headless CLI & tự động hóa CI/CD

Sử dụng trực tiếp `shipapp` CLI trong script hoặc pipeline CI/CD:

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

Các thư mục Fastlane được tạo tự động khi dùng `--layout both` (hoặc `fastlane`):
- **iOS (`deliver`)**: đặt `screenshots_path` thành `<out>/fastlane/screenshots`.
- **Android (`supply`)**: đặt `metadata_path` thành `<out>/fastlane/metadata/android`.

---

## 11. Tab cấu hình MCP (`Cmd/Ctrl+6`), Vault mã hóa & tự động xuất bản

ShipApp cung cấp tab **`MCP`** riêng ngay trong Studio (**`Cmd/Ctrl+6`**) cùng máy chủ stdio **Model Context Protocol (MCP)** headless viết thuần bằng Rust (`shipapp-mcp` hoặc `shipapp mcp`) gồm **51 công cụ**, **4 tài nguyên** và **4 prompt**, kết nối trực tiếp các trợ lý AI (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) với **Google Play Console** và **Apple App Store Connect**.

### Cấu hình & đồng bộ 2 Store an toàn ngay trong ShipApp Studio
1. Mở tab **`MCP`** (**`Cmd/Ctrl+6`**).
2. **Mục `Đồng bộ & Cập nhật Store`**: biên tập tiêu đề, phụ đề, mô tả ngắn/đầy đủ, từ khóa ASO, văn bản quảng bá và What's New theo từng ngôn ngữ (có bộ đếm `X/30`, `X/80`, `X/100`, `X/170`, `X/4000`), sao chép nhanh **Play → Apple** / **Apple → Play**, nhấn **Kéo từ Store**, chọn nền tảng & loại nội dung (metadata, ảnh chụp màn hình, Feature Graphic, App Icon), nhấn **Lấy phiên bản** cho Apple (hoặc bỏ trống để tự tìm bản editable), sau đó chạy **Xem trước Dry-Run** trước khi **Đồng bộ Live lên Store**.
3. **Mục `Khóa xác thực & Clients`**: quản lý **Vault mã hóa (`AES-256-GCM`)** (`~/.config/shipapp/mcp_vault.enc`, `PBKDF2-HMAC-SHA256` 210k vòng, ghi nguyên tử quyền `0600`), cấu hình khóa Google Play & Apple (hoặc **Nạp vào Vault**), nhấn **Khóa & xóa RAM** bất cứ lúc nào, xem chẩn đoán đã ẩn secret và copy cấu hình không chứa secret cho `Antigravity`, `Cursor`, `Claude Desktop`, `Claude Code` hoặc `VS Code`.
4. **Mã hóa file độc lập (`.shipapp.enc`)**: chọn bất kỳ file `.json` hoặc `.p8` nào ở cột trái để mã hóa `AES-256-GCM` hoặc giải mã về file `0600`. `shipapp-mcp` tự giải mã `.shipapp.enc` trực tiếp trong RAM khi có `SHIPAPP_VAULT_PASSPHRASE`.

### Kiểm tra nhanh, mã hóa & đồng bộ qua CLI
```bash
# Safely validate Google Play, App Store Connect, and Vault status (zero secrets printed)
shipapp mcp check-auth
# or: shipapp-mcp --check-auth

# Encrypt / decrypt standalone credential files (reads SHIPAPP_VAULT_PASSPHRASE)
shipapp mcp encrypt-file ./play-service-account.json
shipapp mcp decrypt-file ./play-service-account.json.shipapp.enc --out ./play-sa.json

# Dry-run sync of metadata + images to BOTH Apple App Store & Google Play (auto-resolves Apple version_id)
shipapp mcp sync-stores ./my-app.shipapp.json --platform both
# Add --live (and optionally --commit-play) for live uploads

# Print a secret-free client config snippet
shipapp mcp client-config --client antigravity --vault-mode

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Quy trình xuất bản an toàn
1. Mở khóa Vault qua `SHIPAPP_VAULT_PASSPHRASE` (hoặc cấu hình biến môi trường `GOOGLE_PLAY_SERVICE_ACCOUNT_PATH` và `.p8` của Apple).
2. Thêm `shipapp-mcp` vào cấu hình MCP client của bạn (xem các đoạn JSON mẫu chính xác tại [Tài liệu máy chủ MCP](../MCP.md)).
3. Luôn chạy **dry-run trước** (`dry_run=true`, mặc định): xem lại tiêu đề, từ khóa, mô tả, kích thước ảnh và các lệnh gọi API dự kiến.
4. Chỉ chạy tải lên trực tiếp khi đã sẵn sàng (`dry_run=false` hoặc cờ CLI `--live`). Các bản chỉnh sửa Google Play mặc định chưa được commit (`commit_google_play=false` / bỏ qua `--commit-play`), và yêu cầu gửi duyệt Apple App Review giữ ở trạng thái nháp (`confirm_submit=false`) cho đến khi bạn xác nhận rõ ràng.

---

## 12. Quản lý nhiều dự án (`Cmd/Ctrl+7`), phiên bản ứng dụng & Copy lỗi 1 chạm

1. **Tab `Projects` (`Cmd/Ctrl+7`)**: tạo dự án quản lý tập trung dưới `~/.config/shipapp/projects/` (lưu danh sách trong `~/.config/shipapp/projects_workspace.json`), tìm kiếm, ghim dự án, nhân bản hoặc gỡ khỏi workspace mà không xóa file gốc trên đĩa.
2. **Chuyển nhanh trên Header & Thanh trạng thái**: nhấn vào tên dự án trên header để chuyển phiên bản hoặc nhảy nhanh giữa 8 dự án gần nhất/đã ghim; nhấn vào nút **`v{version} (b{build})`** trên thanh trạng thái để mở thẳng tab **`Projects`**.
3. **Quản lý phiên bản theo từng app**: tạo/nhân bản snapshot độc lập (`v1.0.0`, `v1.1.0`, `v2.0.0`), theo dõi build number, trạng thái (`draft`, `in_review`, `released`, `archived`), ghi chú phát hành, track Google Play và mã `apple_version_id` liên kết. `shipapp_sync_app_store_assets` và `shipapp_sync_both_stores` tự dùng lại `apple_version_id` của phiên bản đang mở khi không truyền thủ công.
4. **CLI & MCP**:
   ```bash
   shipapp projects list
   shipapp projects create --name "FitPulse" --bundle-id com.example.fitpulse --version 1.0.0 --build 1
   shipapp projects versions ./fitpulse.shipapp.json
   shipapp projects new-version ./fitpulse.shipapp.json --notes "AI coaching release"
   shipapp projects switch-version ./fitpulse.shipapp.json --version 1.0.0
   shipapp projects set-status ./fitpulse.shipapp.json --version 1.1.0 --status in_review --apple-version-id ver-123 --play-track beta
   ```
5. **Copy lỗi 1 chạm**: mọi toast lỗi, banner lỗi (`Projects`, `AI Studio`, `AI Gateway`, `MCP`, `Export`), lỗi khóa xác thực MCP, từng mục Cảnh báo/Lỗi trong bước kiểm tra hợp lệ (kèm nút **Copy tất cả lỗi**) và log lỗi AI Router đều có nút **Copy lỗi** sao chép nguyên văn nội dung chưa cắt ngắn vào clipboard.

---

### Tài liệu liên quan
- **[README](../i18n/README.vi.md)** — Tổng quan dự án, bảng thông số cửa hàng năm 2026 và huy hiệu CI/CD.
- **[Tài liệu tích hợp AI](../AI.md)** — Cả 5 nhà cung cấp AI, biến môi trường, `ai_config.json` (`0600`) và các cờ CLI.
- **[Tài liệu máy chủ MCP](../MCP.md)** — Thiết lập thông tin xác thực, cấu hình IDE/agent và tài liệu đầy đủ 51 công cụ.
