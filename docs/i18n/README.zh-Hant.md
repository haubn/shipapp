<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — 基於 GPUI 的 App Store 與 Google Play 素材工作室

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · **繁體中文** · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[使用者指南 — 圖文步驟操作手冊](../guides/USER_GUIDE.zh-Hant.md)**

**ShipApp** 是一款以 **GPUI 0.3 / GPUI Kit 1.2** 打造的跨平台 Rust 桌面工作室（同時提供無頭 CLI 與 **MCP 伺服器**），專為 **Apple App Store Connect** 與 **Google Play Console**（2026 年規格尺寸）產生、驗證並發佈完整的商店素材包。

<p align="center">
  <img src="../images/zh-Hant/studio-screenshots.png" alt="ShipApp — 基於 GPUI 的螢幕截圖工作室" width="100%" />
</p>

## 工作室介面

| 100+ 範本庫與自訂設計（拖曳操作） | 商店頁面預覽（App Store / Google Play） |
| :---: | :---: |
| ![100+ 範本庫](../images/zh-Hant/studio-templates.png) | ![商店頁面預覽](../images/zh-Hant/studio-storefront.png) |

| 主題圖片工作室（`1024 × 500`） | 應用程式圖示包與實機模擬圖 |
| :---: | :---: |
| ![主題圖片工作室](../images/zh-Hant/studio-feature-graphic.png) | ![應用程式圖示包](../images/zh-Hant/studio-icon-pack.png) |

### 匯出、上架就緒檢查與 32 個商店語系
<p align="center">
  <img src="../images/zh-Hant/studio-export.png" alt="匯出、上架就緒檢查與 32 個商店語系" width="100%" />
</p>

## 直接從 ShipApp 匯出的範例素材

### App Store 螢幕截圖 — iPhone 6.3"（`1206 × 2622 px`）
<p align="center">
  <img src="../images/zh-Hant/output-screenshots.png" alt="由 ShipApp 匯出的 App Store iPhone 6.3 吋範例螢幕截圖" width="100%" />
</p>

### Google Play 主題圖片（`1024 × 500 px`，匯出時自動隱藏安全區域輔助線）
<p align="center">
  <img src="../images/zh-Hant/output-feature-graphic.png" alt="由 ShipApp 匯出的 Google Play 主題圖片 1024x500" width="80%" />
</p>

## 核心功能

1. **螢幕截圖工作室、100+ 範本與拖曳畫布**
   - 管理 1–10 張投影片：新增、複製、**拖曳排序**與刪除；左側邊欄可切換 `Slides | Presets (100+)`（投影片｜預設範本）。
   - 中央模式列可切換 `Editor | App Store | Play | 100+ Presets`，並附有浮動縮放控制列（`Fit / +/-`）與裝置外框拖曳開關。
   - **100 個內建範本**，涵蓋 **10 大類別**（`Fintech` 金融科技、`Social` 社群、`Productivity` 生產力、`AI & Tech` AI 與科技、`E-Commerce` 電子商務、`Health` 健康、`Gaming` 遊戲、`Education` 教育、`Travel & Food` 旅遊與美食、`Minimal & Luxury` 極簡與奢華），支援搜尋、深／淺色篩選，以及 **8 種背景紋理**（`None` 無、`Dots` 圓點、`Stripes` 條紋、`Rings` 圓環、`Orbs` 光球、`Wave` 波浪、`Split` 分割、`Glow Grid` 發光網格）。
   - **自訂範本**：可將任一張投影片儲存為可重複使用的範本，或複製任何預設範本（儲存於 `.shipapp.json` 與 `~/.config/shipapp/custom_templates.json`）。
   - **Canva 式拖曳操作**：可將範本拖曳至畫布或投影片卡片；從 **`Layers`** 分頁將 **9 種疊加元素**（`BadgePill`、`MetricCard`、`TextCallout`、`Shape`、`ImageSticker`）直接拖曳至精確座標；移動文字區塊、裝置外框與疊加元素時提供**磁吸置中對齊輔助線**與快速刪除功能。
   - **8 種示意版面**（`Text Top` 文字置頂、`Text Bottom` 文字置底、`Centered` 置中、`Tilt Left` 左傾、`Tilt Right` 右傾、`Split Left` 左分割、`Split Right` 右分割、`Hero Peek` 主視覺探頭），支援 iPhone 動態島、Android 挖孔螢幕、iPad／平板電腦及**無邊框（Frameless）**模式。
   - 支援純色、線性漸層與網格光暈背景（搭配 `ColorSelect`），並可透過拖曳直接匯入 **PNG / JPG / WebP** 圖片。
2. **Google Play 主題圖片工作室（`1024 × 500`）**
   - 提供 3 款視覺橫幅版面卡片、一鍵從第 1 張投影片同步配色、多行 `Textarea`、`ColorSelect`，以及直接拖曳匯入螢幕截圖。
   - 安全區域輔助線**僅供預覽**，匯出時會自動隱藏。
3. **應用程式圖示包產生器**
   - 支援拖曳或瀏覽選取 PNG / JPG / WebP / **SVG**（`resvg`）原始圖檔。
   - 即時預覽 5 種遮罩（`iOS Squircle`、`App Store Raw`、`Google Play`、`Android Round`、`Adaptive FG`）、**iOS 主畫面與 Google Play 商店實機模擬圖**，以及小尺寸辨識度檢視條。
   - 匯出內容：
     - `icons/app_store/AppStore_1024x1024.png`（24-bit RGB PNG，無 Alpha 通道）
     - `icons/google_play/PlayStore_512x512.png`（32-bit RGBA PNG，`<= 1024 KB`）
     - `icons/ios/AppIcon.appiconset/`，內含 Xcode `Contents.json`（18 種尺寸）
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/`（`ic_launcher.png`、`ic_launcher_round.png`、`ic_launcher_foreground.png`）
4. **多語系：32 個熱門商店語系與多文字系統／RTL 渲染**
   - 支援 **32 個熱門 App Store Connect 與 Google Play Console 語系**（預設 `en-US`，另有 `en-GB`、`en-AU`、`zh-Hans`、`zh-Hant`、`ja`、`ko`、`es-ES`、`es-MX`、`pt-BR`、`pt-PT`、`fr-FR`、`fr-CA`、`de-DE`、`it`、`ru`、`ar`、`he`、`hi`、`vi`、`id`、`th`、`ms`、`tr`、`nl-NL`、`pl`、`uk`、`sv`、`da`、`el`、`cs`、`ro`），並支援自訂 BCP-47 標籤。
   - **5 個一鍵區域語言包**：`Global Top 5`（全球前 5）、`Americas`（美洲）、`Southeast Asia`（東南亞）、`Europe`（歐洲）、`East Asia`（東亞）。
   - 提供各語系初始文案、**Fastlane iOS/Play 代碼對應**、投影片覆蓋率矩陣，以及個別語系的螢幕截圖覆寫。
   - 自動挑選 **CJK（中日韓）**、**泰文**、**天城文（Devanagari）**、**希臘文**、**西里爾字母**、**越南文**所需的系統字型，並針對**阿拉伯文**（`ar`）與**希伯來文**（`he`）自動套用 **RTL（由右至左）**對齊。
5. **自動化合規驗證器與上架就緒檢查**
   - 上架就緒橫幅提供 `All / Error / Warn / Pass` 篩選器，並在匯出後執行二進位檔標頭檢查（尺寸、RGB8/RGBA8 Alpha 通道、檔案大小上限、原始圖片路徑）。
   - 隨匯出素材一併輸出 `validation_report.json`。
6. **標準結構／Fastlane（`deliver` 與 `supply`）／兩者兼備 + ZIP 匯出**
   - 匯出分頁內建即時匯出進度條。
   - 標準結構：`app_store/<locale>/<target>/01_slide.png`、`google_play/<locale>/...`、`icons/...`
   - Fastlane：`fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` 與 `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - 可選用 `<app>_store_assets.zip` 壓縮檔輸出。
7. **桌面工作室體驗：20 種介面語言（預設英文）、復原／重做、快捷鍵、狀態列與主題**
   - **20 種工作室介面語言**（預設為 **English**），透過標題列三欄式彈出選單切換，支援即時更新預留文字並保存設定：`English`、`简体中文`、`繁體中文`、`日本語`、`한국어`、`Español`、`Português`、`Français`、`Deutsch`、`Italiano`、`Русский`、`العربية`、`हिन्दी`、`Tiếng Việt`、`Bahasa Indonesia`、`ภาษาไทย`、`Türkçe`、`Nederlands`、`Polski`、`Bahasa Melayu`。
   - 有上限的**復原／重做**機制，並支援連續輸入合併（`Ctrl/Cmd+Z`、`Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`）。
   - 快捷鍵：`Cmd/Ctrl+S`（儲存）、`Cmd/Ctrl+Shift+S`（另存新檔）、`Cmd/Ctrl+O`（開啟）、`Cmd/Ctrl+E`（匯出）、`Cmd/Ctrl+N`（新增投影片）、`Cmd/Ctrl+D`（複製投影片）、`Cmd/Ctrl+1..4`（分頁切換）、`Cmd/Ctrl+=/- /0`（縮放）。
   - 底部狀態列顯示專案檔案／未儲存變更狀態、語系、目標規格、復原堆疊深度與合規徽章。
   - 即時**深色／淺色主題**切換。
8. **適用於 Google Play Console 與 Apple App Store Connect 的 MCP 伺服器（`shipapp-mcp`）**
   - 純 Rust 無頭 **Model Context Protocol (MCP)** stdio 伺服器（`rustls`、`ring` RS256、`p256` ES256——無 OpenSSL 或 GUI 相依套件），同時提供 `shipapp-mcp` 與 `shipapp mcp` 兩種執行方式。
   - 提供 **36 個工具**、**3 個資源**與 **3 個提示範本（prompts）**，涵蓋 Google Play Android Publisher API v3（編輯工作階段、商店資訊、螢幕截圖／圖示／主題圖片上傳、發佈軌道、AAB 套件、評論）、Apple App Store Connect API v1（應用程式、版本、在地化、含 MD5 驗證的三步驟螢幕截圖上傳、建置版本、TestFlight 測試群組、評論、審查送審），以及 ShipApp 驗證／匯出／同步橋接功能。
   - 安全預設值：未提交的編輯狀態（`commit=false`）、素材同步試運行（`dry_run=true`）、App Review 審查草稿狀態（`confirm_submit=false`）、不記錄機密資訊，且絕不將 Bearer Token 轉發至 Apple 預簽章上傳網址。完整設定步驟與用戶端配置請參閱 **[docs/MCP.md](../MCP.md)**。

## 2026 年商店素材規格

| 平台 | 目標規格 | 尺寸 | 匯出格式 |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" 動態島 *（必填）* | `1206 × 2622` | 24-bit RGB PNG / JPEG（無 Alpha 通道） |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-bit RGB PNG / JPEG（無 Alpha 通道） |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-bit RGB PNG / JPEG（無 Alpha 通道） |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-bit RGB PNG / JPEG（無 Alpha 通道） |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-bit RGB PNG / JPEG（無 Alpha 通道） |
| Google Play | 手機直向 *（必填 2–8 張）* | `1080 × 1920` | 24-bit RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | 手機橫向 | `1920 × 1080` | 24-bit RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | 平板 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-bit RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | 主題圖片 | `1024 × 500` | 24-bit RGB PNG / JPEG（無 Alpha 通道） |
| 商店圖示 | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8（無 Alpha 通道）/ RGBA8（`<= 1024 KB`） |

## 系統需求

- **Rust** 工具鏈（edition 2024，經 `rustc 1.100` 測試）。
- **Linux (Ubuntu/Debian)**：
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**：Xcode 命令列工具（`xcode-select --install`）。
- **Windows**：Visual Studio C++ Build Tools（使用 C++ 的桌面開發）。

## 使用方式

### 啟動 GPUI 桌面工作室
```bash
cargo run
```

### 用於 CI/CD 的無頭 CLI
```bash
# 產生範例專案（預設為英文 en-US，內含越南文 VI 範例翻譯）
cargo run -- init-demo ./demo.shipapp.json

# 依據 2026 年 App Store 與 Google Play 規範進行驗證（支援全部 20 種介面語言代碼）
cargo run -- validate ./demo.shipapp.json --lang en

# 匯出完整素材包（標準結構 + Fastlane + ZIP）
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane 整合：
- **iOS (`deliver`)**：將 `screenshots_path` 設為 `<out>/fastlane/screenshots`。
- **Android (`supply`)**：將 `metadata_path` 設為 `<out>/fastlane/metadata/android`。

### MCP 伺服器快速入門（`shipapp-mcp`）
```bash
# 建置無頭 MCP 二進位檔（無 GUI 相依套件）
cargo build -p shipapp-mcp --release

# 安全驗證 Google Play 與 App Store Connect 憑證（不輸出機密資訊）
./target/release/shipapp-mcp --check-auth

# 執行 stdio MCP 伺服器（獨立執行或透過主程式啟動）
./target/release/shipapp-mcp
# 或：cargo run -- mcp
```

完整設定說明、環境變數、Antigravity / Claude / Cursor / VS Code 配置，以及 36 個工具的參考文件請參閱 **[docs/MCP.md](../MCP.md)**。

## 測試

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions（CI 與發行）

兩個自動化工作流程會在 **4 個平行執行器（runner）**上建置 **macOS（ARM64 與 Intel）**、**Windows（x64）**與 **Linux（x64）**：

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**：於推送至 `main`、Pull Request 與 `workflow_dispatch` 時執行。
  - `lint-and-test`：執行 `cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p shipapp-core --release --locked`、`cargo test -p shipapp-mcp --locked` 與 `cargo test -p shipapp-app --locked`。
  - `build`：在 `macos-15-intel`（ARM64 + x86_64，搭配 `lipo -archs`）、`windows-latest` 與 `ubuntu-latest` 上編譯 `shipapp` 與 `shipapp-mcp` 的 release 二進位檔，執行 CLI 與 `--check-auth` 冒煙測試，並連同 `.sha256` 校驗檔上傳壓縮檔。
  - 支援 `workflow_dispatch` 輸入參數 `macos_runner`（`macos-15-intel`、`macos-26-intel`、`macos-15`、`macos-26`、`macos-latest`、`self-hosted`）。
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**：於推送 `v*` 標籤（或 `workflow_dispatch`）時執行，打包 `shipapp` + `shipapp-mcp` 壓縮檔與 `SHA256SUMS.txt`，並發佈 **GitHub Release**：
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## 工作區架構

- `crates/shipapp-core`：專案模型（`.shipapp.json`）、2026 年商店規格、20 種介面語言 i18n（預設英文）、32 個商店語系、100+ 範本、CPU 渲染器（`tiny-skia` + `cosmic-text` + `resvg`）、合規驗證器，以及批次匯出／ZIP 打包。
- `crates/shipapp-mcp`：無頭 MCP stdio 伺服器（`shipapp-mcp`），用於 Google Play Android Publisher API v3、Apple App Store Connect API v1 與 ShipApp 素材同步橋接（純 Rust `rustls` + `ring` + `p256`）。
- `crates/shipapp-app`：GPUI 桌面工作室（`gpui-kit`）與 CLI（`clap`，包含 `shipapp mcp`）。
