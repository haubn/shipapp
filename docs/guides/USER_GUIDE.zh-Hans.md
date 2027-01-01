# ShipApp 用户指南

[English](../USER_GUIDE.md) · **简体中文** · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.zh-Hans.md) · [AI 集成参考](../AI.md) · [MCP 服务器参考](../MCP.md)

欢迎阅读图文并茂的 **ShipApp 用户指南**。ShipApp 是一款基于 **GPUI 0.3 / GPUI Kit 1.2** 构建的跨平台 Rust 桌面工作室（同时提供无头 CLI 和 **MCP 服务器**），用于设计、校验、翻译并发布 **Apple App Store Connect** 与 **Google Play Console** 商店素材（符合 2026 年规范）。

## 目录

1. [快速上手与安装](#1-快速上手与安装)
2. [工作区概览与快捷键](#2-工作区概览与快捷键)
3. [设计 App Store 与 Google Play 截图](#3-设计-app-store-与-google-play-截图)
4. [100+ 模板、自定义设计与拖放叠加层](#4-100-模板自定义设计与拖放叠加层)
5. [商店主页预览 — App Store 与 Google Play](#5-商店主页预览--app-store-与-google-play)
6. [Google Play 置顶大图工作室（`1024 × 500`）](#6-google-play-置顶大图工作室1024--500)
7. [应用图标包生成器](#7-应用图标包生成器)
8. [本地化（32 种商店语言区域）、合规校验与导出](#8-本地化32-种商店语言区域合规校验与导出)
9. [AI 工作室 — ASO/SEO 文案、翻译、设计与 AI 背景](#9-ai-工作室--asoseo-文案翻译设计与-ai-背景)
10. [无头 CLI 与 CI/CD 自动化](#10-无头-cli-与-cicd-自动化)
11. [使用 MCP 服务器自动发布（`shipapp-mcp`）](#11-使用-mcp-服务器自动发布shipapp-mcp)

---

## 1. 快速上手与安装

### 方式一：下载预编译发布包
从 **GitHub Releases** 下载对应平台的压缩包（每个压缩包均包含 `shipapp` 工作室/CLI 和无头 `shipapp-mcp` 服务器，以及 `SHA256SUMS.txt` 校验文件）：
- **macOS（Apple Silicon 与 Intel）**：`shipapp-<version>-macos-arm64.tar.gz` 或 `shipapp-<version>-macos-x64.tar.gz`（内含 `ShipApp.app` 和 `shipapp-mcp`）。
- **Windows（x64）**：`shipapp-<version>-windows-x64.zip`（`shipapp.exe` 和 `shipapp-mcp.exe`）。
- **Linux（x64）**：`shipapp-<version>-linux-x64.tar.gz`（`shipapp` 和 `shipapp-mcp`）。

### 方式二：从源码编译
环境要求：Rust 工具链（edition 2024，已在 `rustc 1.100` 下验证）。
- **Linux（Ubuntu/Debian）**：
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**：`xcode-select --install`
- **Windows**：Visual Studio C++ Build Tools（*使用 C++ 的桌面开发*）。

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### 首次启动与项目文件
1. **切换工作室界面语言**（共 20 种语言，默认 **English**）：点击右上角标题栏中的语言徽章（`EN`）打开三栏语言弹窗，所选语言会在重启后自动保留。
2. **切换深色 / 浅色主题**：点击右上角标题栏中的太阳/月亮图标。
3. **创建、打开或保存 `.shipapp.json` 项目**：
   - 使用标题栏上的**新建 / 打开 / 保存**图标，或使用快捷键 `Cmd/Ctrl+O`（打开）、`Cmd/Ctrl+S`（保存）、`Cmd/Ctrl+Shift+S`（另存为）。
   - 也可以通过 CLI 直接创建本地化示例项目：
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. 工作区概览与快捷键

<p align="center">
  <img src="../images/zh-Hans/studio-screenshots.png" alt="ShipApp 工作室工作区概览" width="100%" />
</p>

ShipApp 工作区分为五个清晰的区域：
1. **顶部标题栏**：应用标题、**撤销 / 重做**按钮、主选项卡（**截图**、**置顶大图**、**图标**、**导出**、**AI 工作室**）、当前**内容语言区域**弹窗（`en-US`）、**新建 / 打开 / 保存**按钮、**界面语言**选择器（`EN`）、**主题**切换按钮以及快速**导出**按钮。
2. **左侧栏**：在 `Slides (1–10)`（添加、复制、拖放排序、删除）与 `Presets (100+)` 快捷面板之间切换。
3. **中央画布区**：实时画布与模式切换器（`Editor | App Store | Play | 100+ Presets`）、目标设备标签（`6.3"`、`6.9"`、`iPad`、`Play`、`Tab`），以及底部的悬浮 HUD，用于切换幻灯片、**缩放（`Fit / +/-`）**、拖拽手柄开关和**选择图片…**。
4. **右侧检查器**：按标签组织的上下文控件（截图模式为 `Content | Design | Layers | Device`；置顶大图模式为 `Content | Design`）。
5. **底部状态栏**：显示当前项目文件与未保存圆点、当前语言区域、选中幻灯片、目标尺寸、撤销历史深度及实时合规摘要（`Pass / Warn / Error`）。

### 快捷键

| 操作 | macOS | Windows / Linux |
| :--- | :--- | :--- |
| 撤销 / 重做 | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| 保存 / 另存为 | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| 打开项目 | `Cmd+O` | `Ctrl+O` |
| 导出素材包 | `Cmd+E` | `Ctrl+E` |
| 添加 / 复制幻灯片 | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| 切换工作室选项卡（1–5） | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| 放大 / 缩小 / 重置缩放 | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*（连续输入文本会自动合并到撤销/重做记录中，因此按 `Cmd/Ctrl+Z` 可平滑回退整段逻辑编辑。）*

---

## 3. 设计 App Store 与 Google Play 截图

1. **管理幻灯片（1–10 张）**
   - 点击 **+ Add slide**（或按 `Cmd/Ctrl+N`）创建新幻灯片。
   - 在左侧栏拖动任意幻灯片卡片即可重新排序；点击卡片按钮可复制或删除。
   - Apple App Store 每个显示尺寸支持 **1–10** 张截图；Google Play 每种设备类型建议提供 **2–8** 张截图。
2. **导入应用截图**
   - 直接将 **PNG / JPG / WebP** 截图拖放到中央画布上，或点击底部 HUD 中的 **Pick Image…**。
   - 在右侧 **`Content`** 选项卡中，使用 **Base screenshot** 设置通用默认截图，或使用 **Locale override** 为当前语言单独提供本地化应用截图。
3. **编辑本地化文案与排版**
   - 通过标题栏地球仪下拉菜单选择当前商店语言区域（例如 `en-US`、`vi`、`ja`）。
   - 编辑 **徽章（Badge）**、**标题（Headline）**（按 `Enter` 手动换行）和 **副标题（Subtitle）**。
   - 推荐选择 **`Auto (Multilingual)`** 排版模式，ShipApp 会自动为中日韩、泰文、天城文、希腊文、西里尔文、阿拉伯文和希伯来文匹配原生系统字体。使用滑块调整 **标题字号（Headline Size）**。
4. **自定义背景（`Design` 选项卡）**
   - 使用 `ColorSelect` 取色器在**纯色（Solid）**、**线性渐变（Linear Gradient，带角度滑块）**和**网格光晕（Mesh Glow）**之间切换。
   - 可应用任意 **8 种背景图案**：`None`、`Dots`、`Stripes`、`Rings`、`Orbs`、`Wave`、`Split` 和 `Glow Grid`。
   - 点击 **Apply to All** 将样式一键复制到所有幻灯片，且不会覆盖已翻译的文本内容。
5. **选择布局与设备边框（`Device` 选项卡）**
   - 从 **8 种布局**中任选：`Text Top`、`Text Bottom`、`Centered`、`Tilt Left`、`Tilt Right`、`Split Left`、`Split Right` 和 `Hero Peek`。
   - 切换设备边框（**iPhone Dynamic Island**、**Android Punch-Hole**、**iPad/Tablet** 或**无边框 Frameless**），并微调缩放、阴影以及 X/Y 偏移量。
   - 你也可以在底部 HUD 中开启**拖拽手柄**，配合磁吸居中辅助线直接在画布上拖动文字块或设备边框。

---

## 4. 100+ 模板、自定义设计与拖放叠加层

<p align="center">
  <img src="../images/zh-Hans/studio-templates.png" alt="ShipApp 100+ 模板库与自定义设计" width="100%" />
</p>

1. **浏览与筛选 100 款内置预设**
   - 点击中央模式栏中的 **`100+ Presets`**（或左侧栏中的 **`Presets (100+)`** 选项卡）。
   - 按 **10 大类别**筛选：`Fintech`、`Social`、`Productivity`、`AI & Tech`、`E-Commerce`、`Health`、`Gaming`、`Education`、`Travel & Food` 和 `Minimal & Luxury`。
   - 结合关键词搜索与 **All / Dark / Light** 色调标签快速缩小范围。
2. **应用或拖放模板到幻灯片**
   - 点击 **Apply** 应用到当前幻灯片，或点击 **All** 在保留原有文本的前提下为整套幻灯片统一换肤。
   - 也可将任意模板卡片直接拖到左侧栏的幻灯片卡片或中央画布编辑器上。
3. **创建与保存自定义模板**
   - 在预设栏输入名称并点击 **Save Slide Preset**，即可将当前幻灯片设计保存为可复用模板（同时持久化至 `.shipapp.json` 和 `~/.config/shipapp/custom_templates.json`）。
   - 点击任意内置预设上的自定义/复制图标，即可将其复制到 **Custom** 模板分类中进一步微调。
4. **拖放叠加层元素（`Layers` 选项卡）**
   - 打开右侧检查器中的 **`Layers`** 选项卡，添加或将 **9 种叠加层元素**直接拖放到画布指定坐标：`BadgePill`、`MetricCard`、`TextCallout`、`Shape` 以及 `ImageSticker`（PNG/JPG/WebP/SVG）。
   - 调整叠加层的文本、颜色、宽度、不透明度与旋转角度；配合磁吸居中辅助线在画布上自由拖动，或点击删除按钮移除。

---

## 5. 商店主页预览 — App Store 与 Google Play

<p align="center">
  <img src="../images/zh-Hans/studio-storefront.png" alt="模拟 App Store 与 Google Play 商店主页预览" width="100%" />
</p>

1. 点击中央模式栏中的 **`App Store`** 或 **`Play`**，模拟整组截图轮播在真实商店详情页中的展示效果。
2. 检查相邻幻灯片的视觉节奏：背景色交替搭配、标题长度均衡度以及缩略图尺寸下的可读性。
3. 点击模拟商店画廊中的任意截图，即可直接跳回对应幻灯片进行编辑。
4. 在顶部标题栏下拉菜单中切换当前商店语言区域，并排检查翻译后的图库以及 **RTL** 布局（`ar`、`he`）。

---

## 6. Google Play 置顶大图工作室（`1024 × 500`）

<p align="center">
  <img src="../images/zh-Hans/studio-feature-graphic.png" alt="带安全区参考线的 Google Play 置顶大图工作室" width="100%" />
</p>

1. 打开 **`Feature`** 选项卡（`Cmd/Ctrl+2`）。
2. 选择 **3 种横幅布局**之一（`Text Left • Phone Right`、`Centered Minimal`、`Phone Left • Text Right`）。
3. 为当前商店语言区域编辑本地化 **Badge**、**Headline** 和 **Tagline**。
4. 开关 **Show App Icon** 和 **Show Phone Preview**。默认情况下，手机预览会自动使用第 1 张幻灯片；如有需要，也可拖放或选择自定义截图。
5. 切换到 **`Design`** 选项卡自定义配色与图案，或点击底部的 **Sync colors from Slide 1** 自动与截图保持色彩一致。
6. 虚线 **安全区参考线（Safe-Zone Guide）**可帮助标题与图标避开 Google Play 的裁切区域——该参考线**仅用于预览**，**绝不会**被写入导出文件。

<p align="center">
  <img src="../images/zh-Hans/output-feature-graphic.png" alt="由 ShipApp 导出的 Google Play 1024x500 置顶大图" width="80%" />
</p>

---

## 7. 应用图标包生成器

<p align="center">
  <img src="../images/zh-Hans/studio-icon-pack.png" alt="应用图标包生成器与商店样机" width="100%" />
</p>

1. 打开 **`Icon`** 选项卡（`Cmd/Ctrl+3`）。
2. 拖放或浏览选择正方形源图标（支持 **PNG / JPG / WebP / SVG**，由 `resvg` 渲染），或直接使用内置字母徽标并自定义**应用名称**和配色。
3. 在 **5 种遮罩**下检查图标效果：`iOS Squircle`、`App Store Raw`、`Google Play`、`Android Round` 和 `Adaptive FG`（66% 安全区）。
4. 在 **iOS 主屏幕**与 **Google Play 详情页**样机中查看真实展示效果，并通过 **小尺寸清晰度检查条**（`96px`、`64px`、`48px`、`32px`）验证辨识度。
5. 在右侧勾选导出选项：
   - **Flatten alpha for App Store**：将 `icons/app_store/AppStore_1024x1024.png` 导出为不透明 24 位 RGB PNG（防止被 App Store Connect 拒绝）。
   - **Export Xcode `AppIcon.appiconset`**：生成 18 种尺寸的 iOS 图标及 `Contents.json`。
   - **Export Android `res/mipmap-*`**：生成 `mdpi` → `xxxhdpi` 全套 `ic_launcher.png`、`ic_launcher_round.png` 与 `ic_launcher_foreground.png`。
   - 同时导出 `icons/google_play/PlayStore_512x512.png`（32 位 RGBA PNG，`<= 1024 KB`）。

---

## 8. 本地化（32 种商店语言区域）、合规校验与导出

<p align="center">
  <img src="../images/zh-Hans/studio-export.png" alt="导出目标、32 种商店语言区域与合规校验" width="100%" />
</p>

1. 打开 **`Export`** 选项卡（`Cmd/Ctrl+4`）。
2. **选择导出目标（2026 年规范）**：
   - **Apple App Store Connect**：iPhone `6.3"`（`1206×2622`，必选默认）、`6.9"`（`1320×2868`）、`6.5"`（`1284×2778`）、iPad `13"`（`2064×2752`）、iPad `11"`（`1668×2388`）。
   - **Google Play Console**：Phone Portrait（`1080×1920`，必选）、Phone Landscape（`1920×1080`）、Tablet `7"`（`1200×1920`）、Tablet `10"`（`1600×2560`）。
   - 点击 **Recommended** 可一键启用 2026 年标准默认组合。
3. **添加与管理最多 32 种商店语言区域**：
   - 点击任意 **5 个一键区域包**：`Global Top 5`、`Americas`、`Southeast Asia`、`Europe`、`East Asia`。
   - 或从 **32 种常见 App Store 与 Google Play 语言区域**中单独勾选（包括自动启用 **RTL** 对齐的 `ar` 和 `he`，以及 `zh-Hans`、`zh-Hant`、`ja`、`ko`、`hi`、`th`、`vi`、`ru`、`el` 和欧美语言）。
   - 每一行都会显示幻灯片标题覆盖进度（如 `4/4`）以及对应的 Apple/Google Fastlane 代码映射。
4. **查看商店合规校验结果**：
   - 查看 **上线就绪度（Launch Readiness）**横幅（`Pass / Warn / Error`），并可按 `All`、`Issues`、`Pass` 筛选。
   - ShipApp 会校验幻灯片数量、必选设备目标、不透明 24 位 RGB 通道（零 Alpha 拒审风险）、Google Play 文件大小上限、置顶大图尺寸及缺失的源文件路径。
   - 修改完成后可随时点击 **Re-check** 重新检测。
5. **导出完整素材包**：
   - 点击 **Export Full Asset Pack**（或按 `Cmd/Ctrl+E`）并查看实时进度条。
   - ShipApp 会同时生成 **`Standard`**（`app_store/`、`google_play/`、`icons/`）、**`Fastlane`**（`fastlane/screenshots/<apple_locale>/`、`fastlane/metadata/android/<play_locale>/images/`，以及存在 `store_listings` 时的 SEO 文本文件）、**`validation_report.json`** 和可选的 **`<app>_store_assets.zip`** 压缩包。
   - 点击 **Reveal Folder** 打开输出目录查看导出文件。

<p align="center">
  <img src="../images/zh-Hans/output-screenshots.png" alt="ShipApp 导出的 App Store iPhone 6.3 示例截图" width="100%" />
</p>

---

## 9. AI 工作室 — ASO/SEO 文案、翻译、设计与 AI 背景

<p align="center">
  <img src="../images/zh-Hans/studio-ai.png" alt="ShipApp AI 工作室界面" width="100%" />
</p>

打开 **`AI Studio`** 选项卡（`Cmd/Ctrl+5`），连接偏好的 AI 服务商，自动化完成文案撰写、多语言翻译、设计选型与背景图生成。*（完整环境变量与模型说明请参阅 [AI 集成参考](../AI.md)。）*

### 步骤 1：配置服务商（本地安全存储）
- **左侧面板 → AI Provider Settings**：选择 `OpenAI`、`Gemini`、`Claude`、`Ollama`（本地运行，无需 API Key）或 `Custom`（任何 OpenAI 兼容端点，如 OpenRouter、Groq 或 vLLM）。
- 填写 **API Key**、**Base URL** 和 **Model**。
- 对于纯文本服务商（`Claude`、`Ollama`），若同时需要 AI 生成图片，请将 **Image Provider Override** 设为 `OpenAI` 或 `Gemini`。
- 点击 **Save Settings**——凭据仅保存在 `~/.config/shipapp/ai_config.json` 中，并在 Unix 系统上设置 **`0600`** 权限。**API Key 绝不会写入 `.shipapp.json`。**
- 点击 **Test Connection** 确认显示绿色 `READY` 徽章。

### 步骤 2：填写应用简介与品牌调性
- 在 **What does your app do?** 中描述应用的核心功能、目标受众与差异化亮点。
- 选择 **Brand Tone** 标签：`Professional`、`Playful`、`Minimal` 或 `Bold`。

### 步骤 3：运行任意 4 大 AI 工作流
1. **ASO Copywriter**：为当前语言区域下的所有幻灯片与置顶大图重写徽章、标题和副标题，并保存 SEO 商店元数据（`store_listings[locale]`，实时显示 `Play /30 • Short /80 • iOS KW /100` 字符上限）。
2. **1-Click Translate & SEO Pack**：选择语言包（`Project`、`Global Top 5`、`Americas`、`Europe`、`East Asia`、`SEA`、`All 32`），然后点击：
   - **Translate**：翻译现有幻灯片、置顶大图和 SEO 列表信息。
   - **Full SEO Pack**（可选开启 **With AI BG**）：撰写母语级 SEO 文案并生成契合当地文化的分语言 AI 背景图。
3. **AI Design Director**：从 ShipApp 的 **100 款内置模板**中挑选最佳匹配，生成协调的十六进制配色方案与单页布局，并以**单个可撤销步骤**（`Cmd/Ctrl+Z`）一键应用。
4. **AI Image Generator**：选择 `Slide BG`、`Feature BG` 或 `App Icon`，选择作用域 **`All Locales`** 或 **`Only <active_locale>`**（`localized_background_images[locale]`），输入画面提示词（避免在背景中生成文字）并点击 **Generate & Apply**。点击 **Clear BG** 可随时恢复。

所有生成的 SEO 元数据、设计理由与翻译摘要均会立即展示在 **AI Output Preview** 面板中。

---

## 10. 无头 CLI 与 CI/CD 自动化

在脚本或 CI/CD 流水线中直接调用 `shipapp` CLI：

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

使用 `--layout both`（或 `fastlane`）时自动生成的 Fastlane 目录：
- **iOS（`deliver`）**：将 `screenshots_path` 设为 `<out>/fastlane/screenshots`。
- **Android（`supply`）**：将 `metadata_path` 设为 `<out>/fastlane/metadata/android`。

---

## 11. 使用 MCP 服务器自动发布（`shipapp-mcp`）

ShipApp 内置纯 Rust 无头 **Model Context Protocol (MCP)** stdio 服务器（`shipapp-mcp` 或 `shipapp mcp`），暴露 **45 个工具**、**4 个资源**和 **4 个提示词**，可将 AI 助手（Antigravity、Cursor、Claude Desktop、Claude Code、VS Code）直连至 **Google Play Console** 与 **Apple App Store Connect**。

### 快速验证
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### 安全发布流程
1. 配置 Google Play 服务账号 JSON（`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`）与 Apple App Store Connect `.p8` 密钥（`APPLE_ASC_ISSUER_ID`、`APPLE_ASC_KEY_ID`、`APPLE_ASC_PRIVATE_KEY_PATH`）。
2. 将 `shipapp-mcp` 添加到你的 MCP 客户端配置中（具体 JSON 示例请见 [MCP 服务器参考](../MCP.md)）。
3. 务必**先运行演练模式**（默认 `dry_run=true`），审阅生成的标题、关键词、描述、图片尺寸及计划执行的 API 调用。
4. 确认无误后再执行正式上传（`dry_run=false` 或 CLI `--live`）。Google Play 编辑默认不会自动提交（`commit_google_play=false` / 不加 `--commit-play`），Apple App Review 审核提交也会保持草稿状态（`confirm_submit=false`），直到你明确确认。

---

### 相关文档
- **[README](../i18n/README.zh-Hans.md)** — 项目概览、2026 年商店规格表与 CI/CD 徽章。
- **[AI 集成参考](../AI.md)** — 全部 5 种 AI 服务商、环境变量、`ai_config.json`（`0600`）与 CLI 参数。
- **[MCP 服务器参考](../MCP.md)** — 凭据配置、IDE/Agent 集成以及完整的 45 个工具参考。
