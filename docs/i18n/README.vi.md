<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Studio App Store & Google Play trên GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · **Tiếng Việt** · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Hướng dẫn sử dụng — Tài liệu chi tiết có hình minh họa](../guides/USER_GUIDE.vi.md)**

**ShipApp** là ứng dụng studio desktop đa nền tảng viết bằng Rust, xây dựng trên **GPUI 0.3 / GPUI Kit 1.2** (kèm theo headless CLI và **máy chủ MCP**), giúp tạo, kiểm tra tính hợp lệ và xuất bản trọn bộ tài nguyên cho **Apple App Store Connect** và **Google Play Console** (theo kích thước chuẩn năm 2026).

<p align="center">
  <img src="../images/vi/studio-screenshots.png" alt="ShipApp — Studio ảnh chụp màn hình trên GPUI" width="100%" />
</p>

## Giao diện Studio

| Thư viện 100+ mẫu & Thiết kế tùy chỉnh (Kéo & thả) | Xem trước gian hàng (App Store / Google Play) |
| :---: | :---: |
| ![Thư viện 100+ mẫu](../images/vi/studio-templates.png) | ![Xem trước gian hàng](../images/vi/studio-storefront.png) |

| Studio Feature Graphic (`1024 × 500`) | Bộ icon ứng dụng & Mockup thực tế |
| :---: | :---: |
| ![Studio Feature Graphic](../images/vi/studio-feature-graphic.png) | ![Bộ icon ứng dụng](../images/vi/studio-icon-pack.png) |

### Xuất tài nguyên, Mức độ sẵn sàng phát hành & 32 ngôn ngữ cửa hàng
<p align="center">
  <img src="../images/vi/studio-export.png" alt="Xuất tài nguyên, Mức độ sẵn sàng phát hành & 32 ngôn ngữ cửa hàng" width="100%" />
</p>

## Tài nguyên mẫu xuất trực tiếp từ ShipApp

### Ảnh chụp màn hình App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/vi/output-screenshots.png" alt="Ảnh chụp màn hình App Store iPhone 6.3 mẫu được xuất bởi ShipApp" width="100%" />
</p>

### Google Play Feature Graphic (`1024 × 500 px`, tự động ẩn khung vùng an toàn)
<p align="center">
  <img src="../images/vi/output-feature-graphic.png" alt="Google Play Feature Graphic 1024x500 được xuất bởi ShipApp" width="80%" />
</p>

## Tính năng nổi bật

1. **Studio ảnh chụp màn hình, 100+ mẫu & Canvas kéo thả**
   - Quản lý 1–10 slide: thêm, nhân bản, **kéo thả để sắp xếp lại** và xóa; thanh bên trái chuyển đổi giữa `Slides | Presets (100+)`.
   - Thanh chế độ ở giữa chuyển đổi giữa `Editor | App Store | Play | 100+ Presets` kèm bảng điều khiển thu phóng nổi (`Fit / +/-`) và nút bật/tắt khung kéo.
   - **100 mẫu dựng sẵn** thuộc **10 danh mục** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) với tính năng tìm kiếm, bộ lọc tối/sáng và **8 họa tiết nền** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Mẫu tùy chỉnh**: lưu bất kỳ slide nào thành mẫu tái sử dụng hoặc nhân bản bất kỳ preset nào (được lưu trong `.shipapp.json` và `~/.config/shipapp/custom_templates.json`).
   - **Kéo thả kiểu Canva**: kéo mẫu trực tiếp vào canvas hoặc thẻ slide; kéo **9 thành phần lớp phủ (overlay)** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) từ tab **`Layers`** vào đúng tọa độ mong muốn; di chuyển khối văn bản, khung thiết bị và lớp phủ với **đường căn giữa nam châm (magnetic center-snap)** cùng nút xóa nhanh.
   - **8 bố cục minh họa** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) hỗ trợ chế độ iPhone Dynamic Island, Android đục lỗ (punch-hole), iPad/máy tính bảng và **Không khung (Frameless)**.
   - Nền màu đơn (Solid), chuyển sắc tuyến tính (Linear Gradient) và phát sáng lưới (Mesh Glow) với `ColorSelect`, hỗ trợ kéo thả nhập ảnh **PNG / JPG / WebP**.
2. **Studio Feature Graphic cho Google Play (`1024 × 500`)**
   - 3 thẻ bố cục banner trực quan, đồng bộ màu từ Slide 1 chỉ với một cú nhấp, ô nhập nhiều dòng `Textarea`, `ColorSelect` và kéo thả ảnh chụp màn hình trực tiếp.
   - Các đường dẫn vùng an toàn (Safe-Zone Guides) **chỉ hiển thị khi xem trước** và tự động ẩn khi xuất file.
3. **Trình tạo bộ icon ứng dụng**
   - Kéo thả hoặc chọn tệp nguồn PNG / JPG / WebP / **SVG** (`resvg`).
   - Xem trước tức thì trên 5 kiểu mặt nạ (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **mockup màn hình chính iOS & cửa hàng Google Play**, cùng dải kiểm tra độ rõ nét ở kích thước nhỏ.
   - Các tệp xuất ra:
     - `icons/app_store/AppStore_1024x1024.png` (PNG RGB 24-bit, không có kênh alpha)
     - `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32-bit, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` kèm tệp `Contents.json` của Xcode (18 kích thước)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Đa ngôn ngữ: 32 ngôn ngữ cửa hàng phổ biến & Hiển thị đa hệ chữ / RTL**
   - Hỗ trợ **32 ngôn ngữ phổ biến trên App Store Connect & Google Play Console** (`en-US` mặc định, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) cùng các thẻ BCP-47 tùy chỉnh.
   - **5 gói khu vực một cú nhấp**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Nội dung mẫu khởi tạo theo từng ngôn ngữ, **ánh xạ mã Fastlane iOS/Play**, ma trận độ phủ slide và ghi đè ảnh chụp màn hình riêng cho từng ngôn ngữ.
   - Tự động chọn phông chữ hệ thống cho **CJK**, **tiếng Thái**, **Devanagari**, **tiếng Hy Lạp**, **Cyrillic**, **tiếng Việt**, đồng thời tự động căn chỉnh **RTL** (phải sang trái) cho **tiếng Ả Rập** (`ar`) và **tiếng Do Thái** (`he`).
5. **Trình kiểm tra tuân thủ tự động & Mức độ sẵn sàng phát hành**
   - Biểu ngữ Launch Readiness kèm bộ lọc `All / Error / Warn / Pass` và kiểm tra tiêu đề nhị phân sau khi xuất (kích thước, kênh alpha RGB8/RGBA8, giới hạn dung lượng byte, đường dẫn ảnh nguồn).
   - Ghi tệp `validation_report.json` cùng thư mục với các tài nguyên đã xuất.
6. **Xuất theo chuẩn Standard / Fastlane (`deliver` & `supply`) / Cả hai + ZIP**
   - Thanh tiến trình xuất theo thời gian thực ngay trong tab Export.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` và `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Tùy chọn đóng gói tệp nén `<app>_store_assets.zip`.
7. **UX ứng dụng desktop: 20 ngôn ngữ giao diện (mặc định tiếng Anh), Hoàn tác/Làm lại, Phím tắt, Thanh trạng thái & Giao diện Sáng/Tối**
   - **20 ngôn ngữ giao diện Studio** (mặc định **English**) thông qua popover 3 cột trên thanh tiêu đề, cập nhật văn bản giữ chỗ trực tiếp và lưu cấu hình bền vững: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - **Hoàn tác / Làm lại (Undo / Redo)** có giới hạn bộ nhớ và gộp thao tác khi gõ phím (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Phím tắt: `Cmd/Ctrl+S` (Lưu), `Cmd/Ctrl+Shift+S` (Lưu thành), `Cmd/Ctrl+O` (Mở), `Cmd/Ctrl+E` (Xuất), `Cmd/Ctrl+N` (Slide mới), `Cmd/Ctrl+D` (Nhân bản slide), `Cmd/Ctrl+1..7` (Chuyển tab), `Cmd/Ctrl+=/- /0` (Thu phóng).
   - Thanh trạng thái phía dưới hiển thị tệp dự án / trạng thái chưa lưu (dirty state), nút phiên bản đang mở (`v{version} (b{build})`), ngôn ngữ, cấu hình mục tiêu, độ sâu hoàn tác và huy hiệu tuân thủ.
   - Chuyển đổi tức thì giữa **giao diện Tối / Sáng (Dark / Light)** và nút **Copy lỗi 1 chạm** trên mọi thông báo lỗi (toast), banner lỗi, lỗi khóa xác thực MCP, lỗi kiểm tra hợp lệ (`Copy tất cả lỗi`) và log lỗi AI Router.
8. **Máy chủ MCP, Tab cấu hình Studio (`Cmd/Ctrl+6`) & Vault mã hóa AES-256-GCM (`shipapp-mcp`)**
   - Tab **`MCP`** riêng ngay trong Studio (**`Cmd/Ctrl+6`**) gồm 2 mục: **`Đồng bộ & Cập nhật Store`** (biên tập tiêu đề, mô tả, từ khóa, What's New theo ngôn ngữ với `Play ↔ Apple`, kéo nội dung từ Store, chọn phiên bản Apple, xem trước dry-run & đồng bộ 2 Store) và **`Khóa xác thực & Clients`** với **Vault mã hóa `AES-256-GCM` + `PBKDF2-HMAC-SHA256` (210k vòng)** (`mcp_vault.enc`, ghi nguyên tử `0600`), công cụ mã hóa/giải mã file **`.shipapp.enc`** (`shipapp mcp encrypt-file` / `decrypt-file`), nút **Khóa & xóa RAM**, chẩn đoán ẩn secret và **Copy 1 chạm cấu hình không chứa secret** (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code).
   - Máy chủ stdio **Model Context Protocol (MCP)** thuần Rust, chạy không giao diện (`rustls`, `ring` RS256, `p256` ES256 — không phụ thuộc OpenSSL hay GUI), được đóng gói dưới cả hai dạng `shipapp-mcp` và `shipapp mcp`.
   - Cung cấp **51 công cụ (tools)**, **4 tài nguyên (resources)** và **4 mẫu lệnh (prompts)** bao phủ Google Play Android Publisher API v3 (bản chỉnh sửa, thông tin cửa hàng, tải lên ảnh chụp màn hình/icon/Feature Graphic, kênh phát hành, gói AAB, đánh giá), Apple App Store Connect API v1 (ứng dụng, phiên bản, bản địa hóa, tải lên ảnh chụp màn hình 3 bước có xác minh MD5, bản dựng, nhóm beta TestFlight, đánh giá, gửi duyệt), các cầu nối kiểm tra/xuất/đồng bộ/workspace của ShipApp (`shipapp_sync_both_stores`, `shipapp_list_projects`, `shipapp_manage_versions`) và **12 công cụ AI Assistant** (gồm `ai_generate_localized_store_pack`, `ai_autopublish_to_stores`, `ai_router_status`, `ai_quota_status` và `ai_quota_reset`).
   - Giá trị mặc định an toàn: bản chỉnh sửa chưa commit (`commit=false` / `commit_google_play=false`), đồng bộ tài nguyên & tự động cập nhật AI chạy thử (`dry_run=true`), bản nháp gửi duyệt App Review (`confirm_submit=false`), không ghi nhật ký thông tin mật và không chuyển tiếp Bearer token tới các URL tải lên ký sẵn của Apple. Xem **[docs/MCP.md](../MCP.md)** để biết hướng dẫn thiết lập đầy đủ và cấu hình cho từng client.
9. **AI Studio đa nhà cung cấp, Smart Router, Quota & Local Gateway (`shipapp-ai`)**
   - Kết nối **OpenAI**, **Google Gemini**, **Anthropic Claude**, **Ollama** (chạy cục bộ) hoặc bất kỳ endpoint **OpenAI-compatible** nào qua tab **`AI Studio`** (`Cmd/Ctrl+5`), `~/.config/shipapp/ai_config.json` (`0600`) hoặc biến môi trường (`SHIPAPP_AI_*`, `OPENAI_API_KEY`, `GEMINI_API_KEY`, `ANTHROPIC_API_KEY`, `OLLAMA_HOST`).
   - **Smart Router ưu tiên Free & Proxy Pool chống ban**: thêm nhanh gói miễn phí (`Gemini`, `Groq`, `OpenRouter`, `Cerebras`, `GitHub Models`, `Mistral`, `Ollama`), **Combo Model** tự động chuyển model khi limit/429, proxy HTTP/HTTPS riêng hoặc xoay vòng kèm cooldown tự động 120s và **Kiểm tra Proxy** (`shipapp ai proxy-test`), chuẩn hóa `role: "developer"`.
   - **Quản lý hạn mức (Quota) theo từng API & xuất CSV**: theo dõi RPM, RPD, req/tháng, TPM, TPD, token/tháng, ngân sách USD & giá `$/Img` trong sổ cái cục bộ `0600` (`ai_quota_usage.json`) kèm nút **Xuất CSV** (`shipapp ai quota-export`).
   - **Local / LAN OpenAI & Anthropic Gateway**: server HTTP tích hợp (tự động chạy khi bật) hỗ trợ `/v1/chat/completions` (SSE), `/v1/messages` (Anthropic JSON/SSE), `/v1/models/<id>`, `/v1/images/generations`, `/v1/router/quotas` và `/v1/router/logs` kèm nút Copy nhanh và nhật ký trực tiếp.
   - Các luồng làm việc tích hợp sẵn: **ASO/SEO Copywriter**, **Dịch & Gói SEO đầy đủ** (32 ngôn ngữ kèm nền AI riêng), **đề xuất thiết kế & bố cục** (100 mẫu, hỗ trợ hoàn tác), **tạo ảnh AI**, **tự động cập nhật lên Google Play & App Store Connect**, **soạn thảo phản hồi đánh giá** và **tối ưu metadata cửa hàng**. Xem **[docs/AI.md](../AI.md)**.
10. **Quản lý nhiều dự án & Phiên bản ứng dụng (`Projects`, `Cmd/Ctrl+7`)**
    - Quản lý nhiều ứng dụng song song trong tab **`Projects`** (**`Cmd/Ctrl+7`**) lưu tại `~/.config/shipapp/projects_workspace.json` và thư mục dự án `~/.config/shipapp/projects/`: tìm kiếm, ghim dự án, nhân bản, gỡ an toàn khỏi workspace (không xóa file gốc trên đĩa) và chuyển nhanh từ **popover tên dự án/phiên bản trên header** hoặc **nút phiên bản trên thanh trạng thái**.
    - Lưu snapshot tách biệt theo từng phiên bản (`v1.0.0`, `v1.1.0`, `v2.0.0`, …) kèm build number, trạng thái phát hành (`draft`, `in_review`, `released`, `archived`), ghi chú phát hành, track Google Play và mã `apple_version_id` liên kết (được `shipapp_sync_app_store_assets` và `shipapp_sync_both_stores` tự động dùng lại).
    - Hỗ trợ đầy đủ qua CLI (`shipapp projects list|create|versions|new-version|switch-version|set-status`) và MCP (`shipapp_list_projects`, `shipapp_manage_versions`). Các file `.shipapp.json` cũ tự nâng cấp trong bộ nhớ lên `v1.0.0` (build `1`).

## Thông số kỹ thuật tài nguyên cửa hàng năm 2026

| Nền tảng | Mục tiêu | Kích thước | Định dạng xuất |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(bắt buộc)* | `1206 × 2622` | PNG / JPEG RGB 24-bit (không có kênh alpha) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG / JPEG RGB 24-bit (không có kênh alpha) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG / JPEG RGB 24-bit (không có kênh alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG / JPEG RGB 24-bit (không có kênh alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG / JPEG RGB 24-bit (không có kênh alpha) |
| Google Play | Điện thoại dọc *(bắt buộc 2–8 ảnh)* | `1080 × 1920` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Điện thoại ngang | `1920 × 1080` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Máy tính bảng 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG / JPEG RGB 24-bit (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | PNG / JPEG RGB 24-bit (không có kênh alpha) |
| Icon cửa hàng | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (không có kênh alpha) / RGBA8 (`<= 1024 KB`) |

## Yêu cầu hệ thống

- Bộ công cụ **Rust** (edition 2024, đã kiểm thử với `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (chọn mục Desktop development with C++).

## Hướng dẫn sử dụng

### Khởi chạy Studio desktop GPUI
```bash
cargo run
```

### Headless CLI cho CI/CD
```bash
# Tạo dự án mẫu (mặc định tiếng Anh en-US, kèm bản dịch mẫu tiếng Việt VI)
cargo run -- init-demo ./demo.shipapp.json

# Kiểm tra tính hợp lệ theo quy chuẩn App Store & Google Play 2026 (hỗ trợ cả 20 mã ngôn ngữ giao diện)
cargo run -- validate ./demo.shipapp.json --lang en

# Xuất trọn bộ tài nguyên (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Tích hợp Fastlane:
- **iOS (`deliver`)**: đặt `screenshots_path` thành `<out>/fastlane/screenshots`.
- **Android (`supply`)**: đặt `metadata_path` thành `<out>/fastlane/metadata/android`.

### Khởi động nhanh máy chủ MCP (`shipapp-mcp`)
```bash
# Biên dịch tệp nhị phân MCP headless (không phụ thuộc GUI)
cargo build -p shipapp-mcp --release

# Kiểm tra an toàn thông tin xác thực Google Play & App Store Connect (không in thông tin mật)
./target/release/shipapp-mcp --check-auth

# Chạy máy chủ MCP qua stdio (độc lập hoặc thông qua tệp nhị phân chính)
./target/release/shipapp-mcp
# hoặc: cargo run -- mcp
```

Toàn bộ hướng dẫn thiết lập, biến môi trường, cấu hình cho Antigravity/Claude/Cursor/VS Code và tài liệu tham chiếu 51 công cụ đều có tại **[docs/MCP.md](../MCP.md)**.

### Khởi động nhanh AI CLI (`shipapp ai`)
```bash
# Kiểm tra an toàn trạng thái cấu hình AI (đã che API key)
shipapp ai status

# Tạo nội dung ASO cho ảnh chụp màn hình, Feature Graphic và metadata SEO cửa hàng
shipapp ai aso ./demo.shipapp.json --description "Smart habit tracker" --locale en-US --tone Professional --apply

# Dịch hàng loạt sang gói khu vực hoặc danh sách ngôn ngữ phân tách bằng dấu phẩy
shipapp ai translate ./demo.shipapp.json --locales global_top5 --source en-US --apply

# Tạo gói SEO bản địa hóa (tiêu đề, từ khóa, mô tả) kèm nền AI riêng từng ngôn ngữ
shipapp ai seo-pack ./demo.shipapp.json --description "Smart habit tracker" --locales en-US,vi,ja --with-images --apply

# Tự động cập nhật lên Google Play & App Store Connect (mặc định chạy thử dry-run; thêm --live sau khi xem trước)
shipapp ai publish ./demo.shipapp.json --description "Smart habit tracker" --locales en-US,vi --platform both --version-id <APPLE_VERSION_ID> --with-images

# Đề xuất template, bảng màu & bố cục từ 100 mẫu dựng sẵn
shipapp ai design ./demo.shipapp.json --description "Minimalist habit tracker" --dark --apply

# Tạo ảnh nền hoặc icon PNG (slide-bg, feature-bg, icon)
shipapp ai image --target slide-bg --prompt "Clean deep indigo abstract gradient mesh, no text" --out ./assets/bg.png
```

Xem **[docs/AI.md](../AI.md)** để biết cấu hình chi tiết cho cả 5 nhà cung cấp (`OpenAI`, `Gemini`, `Claude`, `Ollama`, `OpenAI-compatible`), biến môi trường và tệp `ai_config.json` (`0600`).

## Kiểm thử

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & Phát hành)

Hai quy trình tự động biên dịch cho **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)** và **Linux (x64)** trên **5 runner song song**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: Chạy khi push lên `main`, tạo Pull Request (bỏ qua thay đổi chỉ trong `docs/**` và `*.md`) và kích hoạt `workflow_dispatch`.
  - `lint-and-test`: chạy `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-ai --locked`, `cargo test -p shipapp-mcp --release --locked` và `cargo test -p shipapp-app --locked`.
  - `build`: biên dịch các tệp nhị phân cho cả `shipapp` và `shipapp-mcp` song song trên **4 runner** — `macOS ARM64` và `macOS Intel` (mỗi job chạy trên `macos-15-intel` kèm kiểm tra `lipo -archs`), `windows-latest` và `ubuntu-latest`, chạy smoke test cho CLI + `--check-auth`, rồi tải lên các gói nén kèm mã kiểm tra `.sha256`. CI dùng `opt-level=1` để biên dịch nhanh (`release.yml` giữ nguyên `opt-level=3`).
  - Hỗ trợ tham số đầu vào `macos_runner` khi chạy `workflow_dispatch` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: Chạy khi có thẻ (tag) `v*` (hoặc `workflow_dispatch`), đóng gói `shipapp` + `shipapp-mcp` kèm `SHA256SUMS.txt` và phát hành một **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```
- **[scripts/package-macos.sh](../../scripts/package-macos.sh)**: Tạo và kiểm tra `ShipApp.app/Contents/Info.plist`, xóa extended attributes trước khi ký, ký theo thứ tự từ trong ra ngoài (`codesign` cho `shipapp-mcp`, `ShipApp.app/Contents/MacOS/shipapp`, rồi `ShipApp.app`), và đóng gói bằng `COPYFILE_DISABLE=1` (chặn mọi tệp AppleDouble `._*`).
  - Tự động ký **Apple Developer ID + Hardened Runtime** (kèm `notarytool` notarize + staple tùy chọn) khi các secrets `APPLE_CERTIFICATE_P12_BASE64`, `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, cùng bộ API key (`APPLE_NOTARY_KEY_BASE64`, `APPLE_NOTARY_KEY_ID`, `APPLE_NOTARY_ISSUER_ID`) hoặc Apple ID (`APPLE_ID`, `APPLE_TEAM_ID`, `APPLE_APP_SPECIFIC_PASSWORD`) được cấu hình trong `release.yml`.
  - Mặc định ký ad-hoc khi chưa có secrets (nếu macOS Gatekeeper báo bản tải về bị hỏng, chạy `xattr -dr com.apple.quarantine /Applications/ShipApp.app`).

## Kiến trúc Workspace

- `crates/shipapp-core`: Mô hình dự án (`.shipapp.json`), thông số kỹ thuật cửa hàng năm 2026, i18n giao diện 20 ngôn ngữ (mặc định tiếng Anh), 32 ngôn ngữ cửa hàng, 100+ mẫu, trình kết xuất CPU (`tiny-skia` + `cosmic-text` + `resvg`), trình kiểm tra tuân thủ và bộ xuất hàng loạt/ZIP.
- `crates/shipapp-ai`: Client AI đa nhà cung cấp & luồng làm việc cho OpenAI, Google Gemini, Anthropic Claude, Ollama cục bộ và endpoint OpenAI-compatible (thuần Rust `reqwest` + `rustls`, không phụ thuộc OpenSSL).
- `crates/shipapp-mcp`: Máy chủ MCP stdio headless (`shipapp-mcp`) cho Google Play Android Publisher API v3, Apple App Store Connect API v1, các cầu nối đồng bộ tài nguyên của ShipApp và công cụ AI Assistant (thuần Rust `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: Ứng dụng studio desktop GPUI (`gpui-kit`) + CLI (`clap`, bao gồm `shipapp mcp` và `shipapp ai`).
