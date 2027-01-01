<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — 基于 GPUI 的 App Store 与 Google Play 素材工作室

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · **简体中文** · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[用户指南 — 图文分步操作手册](../guides/USER_GUIDE.zh-Hans.md)**

**ShipApp** 是一款基于 **GPUI 0.3 / GPUI Kit 1.2** 构建的跨平台 Rust 桌面素材工作室（同时提供无头 CLI 和 **MCP 服务器**），可为 **Apple App Store Connect** 与 **Google Play Console** 生成、校验并发布完整的商店素材包（符合 2026 年尺寸规范）。

<p align="center">
  <img src="../images/zh-Hans/studio-screenshots.png" alt="ShipApp — 基于 GPUI 的截图工作室" width="100%" />
</p>

## 工作室界面

| 100+ 模板图库与自定义设计（拖拽操作） | 商店前台预览（App Store / Google Play） |
| :---: | :---: |
| ![100+ 模板图库](../images/zh-Hans/studio-templates.png) | ![商店前台预览](../images/zh-Hans/studio-storefront.png) |

| 置顶大图工作室（`1024 × 500`） | 应用图标包与真实效果样机 |
| :---: | :---: |
| ![置顶大图工作室](../images/zh-Hans/studio-feature-graphic.png) | ![应用图标包](../images/zh-Hans/studio-icon-pack.png) |

### 导出、上架就绪度与 32 种商店语言区域
<p align="center">
  <img src="../images/zh-Hans/studio-export.png" alt="导出、上架就绪度与 32 种商店语言区域" width="100%" />
</p>

## 由 ShipApp 直接导出的示例素材

### App Store 截图 — iPhone 6.3"（`1206 × 2622 px`）
<p align="center">
  <img src="../images/zh-Hans/output-screenshots.png" alt="由 ShipApp 导出的 App Store iPhone 6.3 英寸示例截图" width="100%" />
</p>

### Google Play 置顶大图（`1024 × 500 px`，安全区参考线自动隐藏）
<p align="center">
  <img src="../images/zh-Hans/output-feature-graphic.png" alt="由 ShipApp 导出的 Google Play 1024x500 置顶大图" width="80%" />
</p>

## 核心功能

1. **截图工作室、100+ 模板与拖拽式画布**
   - 管理 1–10 张幻灯片：新增、复制、**拖拽排序**与删除；左侧边栏可在 `幻灯片 | 预设 (100+)` 之间切换。
   - 中央模式栏可在 `编辑器 | App Store | Play | 100+ 预设` 之间切换，配备悬浮缩放控件（`自适应 / +/-`）及设备框拖拽开关。
   - **100 款内置模板**，覆盖 **10 大类别**（`金融科技`、`社交`、`效率`、`AI 与科技`、`电商`、`健康`、`游戏`、`教育`、`旅行与美食`、`极简与奢华`），支持搜索、深色/浅色筛选，并提供 **8 种背景图案**（`无`、`圆点`、`条纹`、`圆环`、`光球`、`波浪`、`分栏`、`发光网格`）。
   - **自定义模板**：可将任意幻灯片保存为可复用模板，或复制任意预设（持久化至 `.shipapp.json` 与 `~/.config/shipapp/custom_templates.json`）。
   - **Canva 式拖拽体验**：将模板拖放到画布或幻灯片卡片上；从 **图层（`Layers`）** 标签页将 **9 种叠加元素**（`BadgePill`、`MetricCard`、`TextCallout`、`Shape`、`ImageSticker`）直接拖至精确坐标；移动文本块、设备框与叠加元素时提供**磁吸居中辅助线**及快捷删除。
   - **8 种示意图布局**（`顶部文字`、`底部文字`、`居中`、`左倾`、`右倾`、`左分栏`、`右分栏`、`主图探出`），支持 iPhone 灵动岛、Android 打孔屏、iPad/平板以及**无边框**模式。
   - 支持纯色、线性渐变与网格光晕背景，内置 `ColorSelect` 选择器，并支持拖拽导入 **PNG / JPG / WebP** 图片。
2. **Google Play 置顶大图工作室（`1024 × 500`）**
   - 提供 3 种可视化横幅布局卡片、一键同步幻灯片 1 的配色、多行 `Textarea`、`ColorSelect` 以及直接拖拽导入截图。
   - 安全区参考线**仅用于预览**，导出时自动隐藏。
3. **应用图标包生成器**
   - 支持拖拽或浏览导入 PNG / JPG / WebP / **SVG**（`resvg`）源图。
   - 即时预览 5 种遮罩效果（`iOS 圆角矩形（Squircle）`、`App Store 原始图`、`Google Play`、`Android 圆形`、`自适应前景（Adaptive FG）`）、**iOS 主屏幕与 Google Play 商店效果样机**以及小尺寸清晰度对比条。
   - 导出内容：
     - `icons/app_store/AppStore_1024x1024.png`（24 位 RGB PNG，无 Alpha 通道）
     - `icons/google_play/PlayStore_512x512.png`（32 位 RGBA PNG，`<= 1024 KB`）
     - `icons/ios/AppIcon.appiconset/`，附带 Xcode `Contents.json`（18 种尺寸）
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/`（`ic_launcher.png`、`ic_launcher_round.png`、`ic_launcher_foreground.png`）
4. **多语言支持：32 种热门商店语言区域与多文字 / RTL 渲染**
   - 支持 **32 种热门 App Store Connect 与 Google Play Console 语言区域**（默认 `en-US`，另有 `en-GB`、`en-AU`、`zh-Hans`、`zh-Hant`、`ja`、`ko`、`es-ES`、`es-MX`、`pt-BR`、`pt-PT`、`fr-FR`、`fr-CA`、`de-DE`、`it`、`ru`、`ar`、`he`、`hi`、`vi`、`id`、`th`、`ms`、`tr`、`nl-NL`、`pl`、`uk`、`sv`、`da`、`el`、`cs`、`ro`），并支持自定义 BCP-47 标签。
   - **5 个一键区域组合包**：`全球 Top 5`、`美洲`、`东南亚`、`欧洲`、`东亚`。
   - 为各语言区域提供初始文案、**Fastlane iOS/Play 语言代码映射**、幻灯片覆盖矩阵以及按语言区域单独覆盖截图。
   - 自动为 **CJK**、**泰文**、**天城文**、**希腊文**、**西里尔文**与**越南文**选择系统字体，并为**阿拉伯语**（`ar`）与**希伯来语**（`he`）自动启用 **RTL** 对齐。
5. **自动化合规校验与上架就绪度**
   - 上架就绪度横幅提供 `全部 / 错误 / 警告 / 通过` 筛选，并在导出后校验二进制文件头（尺寸、RGB8/RGBA8 Alpha 通道、文件大小上限、源图片路径）。
   - 在导出素材同级目录生成 `validation_report.json`。
6. **标准目录 / Fastlane（`deliver` 与 `supply`）/ 双布局 + ZIP 导出**
   - 导出标签页内提供实时导出进度条。
   - 标准目录：`app_store/<locale>/<target>/01_slide.png`、`google_play/<locale>/...`、`icons/...`
   - Fastlane：`fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` 与 `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - 可选打包生成 `<app>_store_assets.zip` 压缩文件。
7. **桌面工作室体验：20 种界面语言（默认英文）、撤销/重做、快捷键、状态栏与主题**
   - 通过顶栏三列弹出菜单切换 **20 种工作室界面语言**（默认 **English**），实时更新占位符并持久化保存：`English`、`简体中文`、`繁體中文`、`日本語`、`한국어`、`Español`、`Português`、`Français`、`Deutsch`、`Italiano`、`Русский`、`العربية`、`हिन्दी`、`Tiếng Việt`、`Bahasa Indonesia`、`ภาษาไทย`、`Türkçe`、`Nederlands`、`Polski`、`Bahasa Melayu`。
   - 带容量上限的**撤销 / 重做**，支持输入合并（`Ctrl/Cmd+Z`、`Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`）。
   - 快捷键：`Cmd/Ctrl+S`（保存）、`Cmd/Ctrl+Shift+S`（另存为）、`Cmd/Ctrl+O`（打开）、`Cmd/Ctrl+E`（导出）、`Cmd/Ctrl+N`（新建幻灯片）、`Cmd/Ctrl+D`（复制幻灯片）、`Cmd/Ctrl+1..4`（切换标签页）、`Cmd/Ctrl+=/- /0`（缩放）。
   - 底部状态栏显示项目文件 / 未保存状态、语言区域、目标规格、撤销栈深度与合规徽章。
   - 即时切换**深色 / 浅色主题**。
8. **面向 Google Play Console 与 Apple App Store Connect 的 MCP 服务器（`shipapp-mcp`）**
   - 纯 Rust 实现的无头 **Model Context Protocol (MCP)** stdio 服务器（基于 `rustls`、`ring` RS256、`p256` ES256——零 OpenSSL 与 GUI 依赖），同时提供 `shipapp-mcp` 独立二进制与 `shipapp mcp` 子命令。
   - 暴露 **36 个工具**、**3 个资源**与 **3 个提示词模板**，涵盖 Google Play Android Publisher API v3（edits、商品详情、截图/图标/置顶大图上传、轨道发布、AAB bundle、评价）、Apple App Store Connect API v1（应用、版本、本地化、带 MD5 校验的三步截图上传、构建版本、TestFlight 测试组、评价、审核提交）以及 ShipApp 的校验/导出/同步桥接能力。
   - 安全默认值：不自动提交 edits（`commit=false`）、素材同步默认试运行（`dry_run=true`）、App Review 默认保存草稿（`confirm_submit=false`）、零密钥日志输出，且绝不向 Apple 预签名上传 URL 转发 Bearer Token。完整配置与客户端示例请参阅 **[docs/MCP.md](../MCP.md)**。

## 2026 年商店素材规格

| 平台 | 目标设备 / 类型 | 尺寸 | 导出格式 |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" 灵动岛 *（必填）* | `1206 × 2622` | 24 位 RGB PNG / JPEG（无 Alpha 通道） |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24 位 RGB PNG / JPEG（无 Alpha 通道） |
| Apple App Store | iPhone 6.5" 面容 ID | `1284 × 2778` | 24 位 RGB PNG / JPEG（无 Alpha 通道） |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24 位 RGB PNG / JPEG（无 Alpha 通道） |
| Apple App Store | iPad 11" | `1668 × 2388` | 24 位 RGB PNG / JPEG（无 Alpha 通道） |
| Google Play | 手机竖屏 *（必填 2–8 张）* | `1080 × 1920` | 24 位 RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | 手机横屏 | `1920 × 1080` | 24 位 RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | 平板 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24 位 RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | 置顶大图（Feature Graphic） | `1024 × 500` | 24 位 RGB PNG / JPEG（无 Alpha 通道） |
| 商店图标 | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8（无 Alpha 通道） / RGBA8（`<= 1024 KB`） |

## 系统要求

- **Rust** 工具链（2024 edition，已使用 `rustc 1.100` 测试）。
- **Linux（Ubuntu/Debian）**：
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**：Xcode Command Line Tools（`xcode-select --install`）。
- **Windows**：Visual Studio C++ 生成工具（使用 C++ 的桌面开发）。

## 使用方式

### 启动 GPUI 桌面工作室
```bash
cargo run
```

### 用于 CI/CD 的无头 CLI
```bash
# 生成示例项目（默认英文 en-US，附带越南语 VI 示例翻译）
cargo run -- init-demo ./demo.shipapp.json

# 按 2026 年 App Store 与 Google Play 规则进行校验（支持全部 20 种界面语言代码）
cargo run -- validate ./demo.shipapp.json --lang en

# 导出完整素材包（标准目录 + Fastlane + ZIP）
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane 集成：
- **iOS（`deliver`）**：将 `screenshots_path` 设为 `<out>/fastlane/screenshots`。
- **Android（`supply`）**：将 `metadata_path` 设为 `<out>/fastlane/metadata/android`。

### MCP 服务器快速上手（`shipapp-mcp`）
```bash
# 构建无头 MCP 二进制（无 GUI 依赖）
cargo build -p shipapp-mcp --release

# 安全校验 Google Play 与 App Store Connect 凭据（不会打印任何密钥）
./target/release/shipapp-mcp --check-auth

# 运行 stdio MCP 服务器（独立运行或通过主程序子命令运行）
./target/release/shipapp-mcp
# 或：cargo run -- mcp
```

完整安装说明、环境变量、Antigravity/Claude/Cursor/VS Code 配置以及 36 个工具的参考文档请参阅 **[docs/MCP.md](../MCP.md)**。

## 测试

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions（CI 与发布）

两条自动化工作流在 **4 个并行运行器**上构建 **macOS（ARM64 与 Intel）**、**Windows（x64）** 和 **Linux（x64）** 产物：

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**：在推送到 `main`、Pull Request 以及 `workflow_dispatch` 时触发。
  - `lint-and-test`：运行 `cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p shipapp-core --release --locked`、`cargo test -p shipapp-mcp --locked` 与 `cargo test -p shipapp-app --locked`。
  - `build`：在 `macos-15-intel`（ARM64 + x86_64，并通过 `lipo -archs` 校验）、`windows-latest` 与 `ubuntu-latest` 上编译 `shipapp` 和 `shipapp-mcp` 发布版二进制，运行 CLI 与 `--check-auth` 冒烟测试，并上传压缩包及 `.sha256` 校验文件。
  - 支持 `workflow_dispatch` 输入参数 `macos_runner`（`macos-15-intel`、`macos-26-intel`、`macos-15`、`macos-26`、`macos-latest`、`self-hosted`）。
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**：在推送 `v*` 标签（或 `workflow_dispatch`）时触发，打包 `shipapp` + `shipapp-mcp` 压缩包与 `SHA256SUMS.txt`，并发布 **GitHub Release**：
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## 工作区架构

- `crates/shipapp-core`：项目模型（`.shipapp.json`）、2026 年商店规格、20 种界面语言国际化（默认英文）、32 种商店语言区域、100+ 模板、CPU 渲染器（`tiny-skia` + `cosmic-text` + `resvg`）、合规校验器以及批量导出 / ZIP 打包。
- `crates/shipapp-mcp`：面向 Google Play Android Publisher API v3、Apple App Store Connect API v1 与 ShipApp 素材同步桥接的无头 MCP stdio 服务器（纯 Rust `rustls` + `ring` + `p256`）。
- `crates/shipapp-app`：GPUI 桌面工作室（`gpui-kit`）与 CLI（`clap`，包含 `shipapp mcp`）。
