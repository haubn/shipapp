# ShipApp 使用指南

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · **繁體中文** · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.zh-Hant.md) · [AI 整合參考](../AI.md) · [MCP 伺服器參考](../MCP.md)

歡迎閱讀圖文並茂的 **ShipApp 使用指南**。ShipApp 是一款以 **GPUI 0.3 / GPUI Kit 1.2** 打造的跨平台 Rust 桌面工作室（同時提供無頭 CLI 與 **MCP 伺服器**），專為設計、驗證、翻譯並發佈 **Apple App Store Connect** 與 **Google Play Console** 商店素材（符合 2026 年規格）而生。

## 目錄

1. [快速入門與安裝](#1-快速入門與安裝)
2. [工作區概覽與快捷鍵](#2-工作區概覽與快捷鍵)
3. [設計 App Store 與 Google Play 螢幕截圖](#3-設計-app-store-與-google-play-螢幕截圖)
4. [100+ 範本、自訂設計與拖放疊加層](#4-100-範本自訂設計與拖放疊加層)
5. [商店頁面預覽 — App Store 與 Google Play](#5-商店頁面預覽--app-store-與-google-play)
6. [Google Play 主題圖片工作室（`1024 × 500`）](#6-google-play-主題圖片工作室1024--500)
7. [應用程式圖示包產生器](#7-應用程式圖示包產生器)
8. [在地化（32 個商店語系）、合規驗證與匯出](#8-在地化32-個商店語系合規驗證與匯出)
9. [AI 工作室 — ASO/SEO 文案、翻譯、設計與 AI 背景](#9-ai-工作室--asoseo-文案翻譯設計與-ai-背景)
10. [無頭 CLI 與 CI/CD 自動化](#10-無頭-cli-與-cicd-自動化)
11. [使用 MCP 伺服器自動發佈（`shipapp-mcp`）](#11-使用-mcp-伺服器自動發佈shipapp-mcp)

---

## 1. 快速入門與安裝

### 選項 A：下載預先建置的發行版本
從 **GitHub Releases** 下載對應平台的壓縮檔（每個壓縮檔皆同時包含 `shipapp` 工作室／CLI 與無頭 `shipapp-mcp` 伺服器，以及 `SHA256SUMS.txt`）：
- **macOS（Apple Silicon 與 Intel）**：`shipapp-<version>-macos-arm64.tar.gz` 或 `shipapp-<version>-macos-x64.tar.gz`（內含 `ShipApp.app` 與 `shipapp-mcp`）。
- **Windows（x64）**：`shipapp-<version>-windows-x64.zip`（`shipapp.exe` 與 `shipapp-mcp.exe`）。
- **Linux（x64）**：`shipapp-<version>-linux-x64.tar.gz`（`shipapp` 與 `shipapp-mcp`）。

### 選項 B：從原始碼建置
需求環境：Rust 工具鏈（edition 2024，已於 `rustc 1.100` 測試通過）。
- **Linux（Ubuntu/Debian）**：
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**：`xcode-select --install`
- **Windows**：Visual Studio C++ Build Tools（*使用 C++ 的桌面開發*）。

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### 首次啟動與專案檔
1. **切換工作室介面語言**（共 20 種語言，預設為 **English**）：點擊右上角標題列的語言徽章（`EN`）開啟三欄式語言彈窗，設定會自動保存於重新啟動後沿用。
2. **切換深色／淺色佈景主題**：點擊右上角標題列的太陽／月亮圖示。
3. **建立、開啟或儲存 `.shipapp.json` 專案**：
   - 使用標題列的**新增／開啟／儲存**圖示，或按下 `Cmd/Ctrl+O`（開啟）、`Cmd/Ctrl+S`（儲存）、`Cmd/Ctrl+Shift+S`（另存新檔）。
   - 也可以透過 CLI 直接初始化在地化範例專案：
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. 工作區概覽與快捷鍵

<p align="center">
  <img src="../images/zh-Hant/studio-screenshots.png" alt="ShipApp 工作室工作區概覽" width="100%" />
</p>

ShipApp 工作區劃分為五個清楚的區域：
1. **頂部標題列**：應用程式標題、**復原／重做**按鈕、主分頁（**螢幕截圖**、**主題圖片**、**圖示**、**匯出**、**AI 工作室**）、作用中的**內容語系**彈窗（`en-US`）、**新增／開啟／儲存**按鈕、**介面語言**選擇器（`EN`）、**主題**切換按鈕，以及快速**匯出**按鈕。
2. **左側欄**：在 `Slides (1–10)`（新增、複製、拖放排序、刪除）與 `Presets (100+)` 快速面板之間切換。
3. **中央畫布區**：即時畫布與模式切換列（`Editor | App Store | Play | 100+ Presets`）、目標裝置標籤（`6.3"`、`6.9"`、`iPad`、`Play`、`Tab`），以及底部浮動 HUD，提供投影片導覽、**縮放（`Fit / +/-`）**、拖曳控點開關與**選擇圖片…**。
4. **右側屬性面板**：依內容切換的控制項分頁（螢幕截圖為 `Content | Design | Layers | Device`；主題圖片為 `Content | Design`）。
5. **底部狀態列**：顯示目前專案檔與未儲存標記、作用中語系、選取的投影片、目標尺寸、復原深度，以及即時合規摘要（`Pass / Warn / Error`）。

### 快捷鍵

| 動作 | macOS | Windows / Linux |
| :--- | :--- | :--- |
| 復原／重做 | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| 儲存／另存新檔 | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| 開啟專案 | `Cmd+O` | `Ctrl+O` |
| 匯出素材包 | `Cmd+E` | `Ctrl+E` |
| 新增／複製投影片 | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| 切換工作室分頁（1–5） | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| 放大／縮小／重設縮放 | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*（連續輸入文字會自動合併於復原／重做記錄中，因此按下 `Cmd/Ctrl+Z` 能順暢還原整段邏輯編輯。）*

---

## 3. 設計 App Store 與 Google Play 螢幕截圖

1. **管理投影片（1–10 張）**
   - 點擊 **+ Add slide**（或按 `Cmd/Ctrl+N`）建立新投影片。
   - 在左側欄拖曳任一張投影片卡片即可重新排序；透過卡片按鈕進行複製或刪除。
   - Apple App Store 每種顯示尺寸支援 **1–10** 張螢幕截圖；Google Play 建議每種裝置類型準備 **2–8** 張螢幕截圖。
2. **匯入應用程式螢幕截圖**
   - 直接將 **PNG / JPG / WebP** 截圖拖放到中央畫布，或點擊底部 HUD 的 **Pick Image…**。
   - 在右側 **`Content`** 分頁中，使用 **Base screenshot** 設定共用預設圖片，或使用 **Locale override** 為目前語言提供專屬的在地化應用程式截圖。
3. **編輯在地化文案與字型排版**
   - 從標題列地球圖示下拉選單選擇作用中的商店語系（例如 `en-US`、`vi`、`ja`）。
   - 編輯 **徽章（Badge）**、**主標題（Headline）**（按 `Enter` 手動換行）及 **副標題（Subtitle）**。
   - 建議選擇 **`Auto (Multilingual)`** 字型模式，讓 ShipApp 自動為中日韓、泰文、天城文、希臘文、西里爾文、阿拉伯文與希伯來文挑選原生系統字型。使用滑桿調整 **標題大小（Headline Size）**。
4. **自訂背景（`Design` 分頁）**
   - 透過 `ColorSelect` 選色器在**純色（Solid）**、**線性漸層（Linear Gradient，附角度滑桿）**與**網格光暈（Mesh Glow）**之間切換。
   - 套用任一種 **8 款背景紋理**：`None`、`Dots`、`Stripes`、`Rings`、`Orbs`、`Wave`、`Split` 與 `Glow Grid`。
   - 點擊 **Apply to All** 將視覺風格套用至所有投影片，且不會覆寫已翻譯的文字內容。
5. **選擇版面與裝置外框（`Device` 分頁）**
   - 從 **8 種版面**中挑選：`Text Top`、`Text Bottom`、`Centered`、`Tilt Left`、`Tilt Right`、`Split Left`、`Split Right` 與 `Hero Peek`。
   - 切換裝置外框（**iPhone Dynamic Island**、**Android Punch-Hole**、**iPad/Tablet** 或**無邊框 Frameless**），並微調縮放比例、陰影與 X/Y 偏移。
   - 你也可以在底部 HUD 開啟**拖曳控點**，搭配磁吸置中輔助線直接在畫布上拖曳文字區塊或裝置外框。

---

## 4. 100+ 範本、自訂設計與拖放疊加層

<p align="center">
  <img src="../images/zh-Hant/studio-templates.png" alt="ShipApp 100+ 範本庫與自訂設計" width="100%" />
</p>

1. **瀏覽與篩選 100 款內建範本**
   - 點擊中央模式列的 **`100+ Presets`**（或左側欄的 **`Presets (100+)`** 分頁）。
   - 依 **10 大類別**篩選：`Fintech`、`Social`、`Productivity`、`AI & Tech`、`E-Commerce`、`Health`、`Gaming`、`Education`、`Travel & Food` 與 `Minimal & Luxury`。
   - 搭配關鍵字搜尋與 **All / Dark / Light** 色調按鈕快速鎖定風格。
2. **套用或拖曳範本至投影片**
   - 點擊 **Apply** 套用至目前投影片，或點擊 **All** 在保留文字的情況下為整組投影片套用一致主題。
   - 直接將任一範本卡片拖放到左側欄的投影片卡片或中央畫布編輯器上。
3. **建立與儲存自訂範本**
   - 在範本列輸入名稱並點擊 **Save Slide Preset**，即可將目前投影片設計儲存為可重複使用的範本（同步儲存於 `.shipapp.json` 與 `~/.config/shipapp/custom_templates.json`）。
   - 點擊任一內建範本上的自訂／複製圖示，即可將其複製到 **Custom** 範本區進行微調。
4. **拖放疊加層元素（`Layers` 分頁）**
   - 開啟右側面板的 **`Layers`** 分頁，新增或將 **9 種疊加層元素**直接拖放至畫布指定座標：`BadgePill`、`MetricCard`、`TextCallout`、`Shape` 及 `ImageSticker`（PNG/JPG/WebP/SVG）。
   - 調整疊加層文字、顏色、寬度、透明度與旋轉角度；搭配磁吸置中輔助線於畫布上拖曳，或點擊刪除移除。

---

## 5. 商店頁面預覽 — App Store 與 Google Play

<p align="center">
  <img src="../images/zh-Hant/studio-storefront.png" alt="模擬 App Store 與 Google Play 商店頁面預覽" width="100%" />
</p>

1. 點擊中央模式列的 **`App Store`** 或 **`Play`**，模擬整組截圖輪播在真實商店商品頁面上的呈現方式。
2. 檢視相鄰投影片的視覺節奏：背景色交替變化、標題長度平衡度，以及縮圖尺寸下的可讀性。
3. 點擊模擬商店圖庫中的任一截圖，即可立即跳回編輯該張投影片。
4. 在頂部標題列下拉選單切換作用中商店語系，並列檢視翻譯後的圖庫與 **RTL** 版面（`ar`、`he`）。

---

## 6. Google Play 主題圖片工作室（`1024 × 500`）

<p align="center">
  <img src="../images/zh-Hant/studio-feature-graphic.png" alt="附安全區域參考線的 Google Play 主題圖片工作室" width="100%" />
</p>

1. 開啟 **`Feature`** 分頁（`Cmd/Ctrl+2`）。
2. 選擇 **3 種橫幅版面**之一（`Text Left • Phone Right`、`Centered Minimal`、`Phone Left • Text Right`）。
3. 編輯目前商店語系的在地化 **Badge**、**Headline** 與 **Tagline**。
4. 切換 **Show App Icon** 與 **Show Phone Preview**。預設情況下，手機預覽會自動使用第 1 張投影片；若有需要，也可以拖放或選取自訂截圖。
5. 切換至 **`Design`** 分頁自訂色彩／紋理，或點擊底部的 **Sync colors from Slide 1** 自動與截圖配色同步。
6. 虛線 **安全區域參考線（Safe-Zone Guide）**可協助確保標題與圖示避開 Google Play 的裁切區域——該參考線**僅供預覽**，**絕不會**匯出至最終圖檔。

<p align="center">
  <img src="../images/zh-Hant/output-feature-graphic.png" alt="由 ShipApp 匯出的 Google Play 主題圖片 1024x500" width="80%" />
</p>

---

## 7. 應用程式圖示包產生器

<p align="center">
  <img src="../images/zh-Hant/studio-icon-pack.png" alt="應用程式圖示包產生器與商店模擬圖" width="100%" />
</p>

1. 開啟 **`Icon`** 分頁（`Cmd/Ctrl+3`）。
2. 拖放或瀏覽正方形來源圖示（透過 `resvg` 支援 **PNG / JPG / WebP / SVG**），或保留內建字母徽章並自訂**應用程式名稱**與配色。
3. 檢視圖示於 **5 種遮罩**中的呈現效果：`iOS Squircle`、`App Store Raw`、`Google Play`、`Android Round` 與 `Adaptive FG`（66% 安全區）。
4. 在 **iOS 主畫面**與 **Google Play 商品頁面**模擬圖中確認實際效果，並透過 **小尺寸清晰度檢查條**（`96px`、`64px`、`48px`、`32px`）檢驗辨識度。
5. 在右側切換匯出選項：
   - **Flatten alpha for App Store**：將 `icons/app_store/AppStore_1024x1024.png` 匯出為不透明 24 位元 RGB PNG（避免遭 App Store Connect 退件）。
   - **Export Xcode `AppIcon.appiconset`**：產生 18 種尺寸的 iOS 圖示與 `Contents.json`。
   - **Export Android `res/mipmap-*`**：產生涵蓋 `mdpi` → `xxxhdpi` 的 `ic_launcher.png`、`ic_launcher_round.png` 與 `ic_launcher_foreground.png`。
   - 同時匯出 `icons/google_play/PlayStore_512x512.png`（32 位元 RGBA PNG，`<= 1024 KB`）。

---

## 8. 在地化（32 個商店語系）、合規驗證與匯出

<p align="center">
  <img src="../images/zh-Hant/studio-export.png" alt="匯出目標、32 個商店語系與合規驗證" width="100%" />
</p>

1. 開啟 **`Export`** 分頁（`Cmd/Ctrl+4`）。
2. **選擇匯出目標（2026 年規格）**：
   - **Apple App Store Connect**：iPhone `6.3"`（`1206×2622`，必選預設）、`6.9"`（`1320×2868`）、`6.5"`（`1284×2778`）、iPad `13"`（`2064×2752`）、iPad `11"`（`1668×2388`）。
   - **Google Play Console**：Phone Portrait（`1080×1920`，必選）、Phone Landscape（`1920×1080`）、Tablet `7"`（`1200×1920`）、Tablet `10"`（`1600×2560`）。
   - 點擊 **Recommended** 即可一鍵啟用 2026 年標準預設組合。
3. **新增與管理最多 32 個商店語系**：
   - 點擊任一個 **5 組一鍵區域包**：`Global Top 5`、`Americas`、`Southeast Asia`、`Europe`、`East Asia`。
   - 或從 **32 個常見 App Store 與 Google Play 語系**中個別勾選（含自動套用 **RTL** 對齊的 `ar` 與 `he`，以及 `zh-Hans`、`zh-Hant`、`ja`、`ko`、`hi`、`th`、`vi`、`ru`、`el` 與歐美語系）。
   - 每一列皆顯示投影片標題完成度（例如 `4/4`）以及對應的 Apple／Google Fastlane 代碼。
4. **檢視商店合規驗證結果**：
   - 查看 **上架就緒度（Launch Readiness）**橫幅（`Pass / Warn / Error`），並篩選 `All`、`Issues` 或 `Pass`。
   - ShipApp 會檢查投影片數量、必選裝置目標、不透明 24 位元 RGB 通道（零 Alpha 退件風險）、Google Play 檔案大小上限、主題圖片尺寸與遺失的來源檔案路徑。
   - 編輯後可隨時點擊 **Re-check** 重新驗證。
5. **匯出完整素材包**：
   - 點擊 **Export Full Asset Pack**（或按 `Cmd/Ctrl+E`）並觀察即時進度條。
   - ShipApp 會同時產出 **`Standard`**（`app_store/`、`google_play/`、`icons/`）、**`Fastlane`**（`fastlane/screenshots/<apple_locale>/`、`fastlane/metadata/android/<play_locale>/images/`，以及存在 `store_listings` 時的 SEO 文字檔）、**`validation_report.json`** 與可選的 **`<app>_store_assets.zip`**。
   - 點擊 **Reveal Folder** 開啟匯出資料夾檢視檔案。

<p align="center">
  <img src="../images/zh-Hant/output-screenshots.png" alt="ShipApp 匯出的 App Store iPhone 6.3 範例截圖" width="100%" />
</p>

---

## 9. AI 工作室 — ASO/SEO 文案、翻譯、設計與 AI 背景

<p align="center">
  <img src="../images/zh-Hant/studio-ai.png" alt="ShipApp AI 工作室介面" width="100%" />
</p>

開啟 **`AI Studio`** 分頁（`Cmd/Ctrl+5`），連結偏好的 AI 供應商，自動化完成文案撰寫、在地化翻譯、設計選型與背景圖像生成。*（完整環境變數與模型說明請參閱 [AI 整合參考](../AI.md)。）*

### 步驟 1：設定供應商（本機安全儲存）
- **左側面板 → AI Provider Settings**：選擇 `OpenAI`、`Gemini`、`Claude`、`Ollama`（本機運行，免填 API Key）或 `Custom`（任何相容於 OpenAI 的端點，如 OpenRouter、Groq 或 vLLM）。
- 輸入 **API Key**、**Base URL** 與 **Model**。
- 若使用純文字供應商（`Claude`、`Ollama`）且希望啟用 AI 圖片生成，請將 **Image Provider Override** 設為 `OpenAI` 或 `Gemini`。
- 點擊 **Save Settings**——憑證僅安全儲存於 `~/.config/shipapp/ai_config.json`，並在 Unix 系統上設為 **`0600`** 權限。**API Key 絕不會寫入 `.shipapp.json`。**
- 點擊 **Test Connection** 確認出現綠色 `READY` 徽章。

### 步驟 2：填寫應用程式簡介與品牌語氣
- 在 **What does your app do?** 欄位中說明應用程式的核心功能、目標族群與差異化亮點。
- 選擇 **Brand Tone** 標籤：`Professional`、`Playful`、`Minimal` 或 `Bold`。

### 步驟 3：執行任一項 AI 工作流程（共 4 種）
1. **ASO Copywriter**：為目前語系下的所有投影片與主題圖片改寫徽章、主標題與副標題，並儲存 SEO 商店資訊（`store_listings[locale]`，即時顯示 `Play /30 • Short /80 • iOS KW /100` 字元限制）。
2. **1-Click Translate & SEO Pack**：選擇語系包（`Project`、`Global Top 5`、`Americas`、`Europe`、`East Asia`、`SEA`、`All 32`），然後點擊：
   - **Translate**：翻譯現有投影片、主題圖片與 SEO 商店資訊。
   - **Full SEO Pack**（可選取 **With AI BG**）：撰寫道地 SEO 文案，並生成符合當地文化的各語系 AI 背景圖。
3. **AI Design Director**：從 ShipApp 的 **100 款內建範本**中選出最佳搭配，產生協調的十六進位配色與各頁版面，並以**單一可復原步驟**（`Cmd/Ctrl+Z`）一次套用。
4. **AI Image Generator**：選擇 `Slide BG`、`Feature BG` 或 `App Icon`，設定範圍為 **`All Locales`** 或 **`Only <active_locale>`**（`localized_background_images[locale]`），輸入視覺提示詞（避免在背景中產生文字），再點擊 **Generate & Apply**。點擊 **Clear BG** 即可還原。

所有產生的 SEO 中繼資料、設計理由與翻譯摘要皆會即時顯示於 **AI Output Preview** 面板。

---

## 10. 無頭 CLI 與 CI/CD 自動化

在指令稿或 CI/CD 管線中直接使用 `shipapp` CLI：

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

搭配 `--layout both`（或 `fastlane`）時會自動產生以下 Fastlane 目錄：
- **iOS（`deliver`）**：將 `screenshots_path` 設為 `<out>/fastlane/screenshots`。
- **Android（`supply`）**：將 `metadata_path` 設為 `<out>/fastlane/metadata/android`。

---

## 11. 使用 MCP 伺服器自動發佈（`shipapp-mcp`）

ShipApp 內建純 Rust 無頭 **Model Context Protocol (MCP)** stdio 伺服器（`shipapp-mcp` 或 `shipapp mcp`），提供 **45 個工具**、**4 個資源**與 **4 個提示範本**，可將 AI 助理（Antigravity、Cursor、Claude Desktop、Claude Code、VS Code）直接連線至 **Google Play Console** 與 **Apple App Store Connect**。

### 快速驗證
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### 安全發佈流程
1. 設定 Google Play 服務帳戶 JSON（`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`）與 Apple App Store Connect `.p8` 金鑰（`APPLE_ASC_ISSUER_ID`、`APPLE_ASC_KEY_ID`、`APPLE_ASC_PRIVATE_KEY_PATH`）。
2. 將 `shipapp-mcp` 加入 MCP 用戶端設定中（完整 JSON 範例請見 [MCP 伺服器參考](../MCP.md)）。
3. 請務必**先執行模擬測試（dry-run）**（預設 `dry_run=true`），審閱產生的標題、關鍵字、說明、圖片尺寸以及預計執行的 API 呼叫。
4. 確認無誤後再執行正式上傳（`dry_run=false` 或 CLI `--live`）。Google Play 的編輯預設不會自動提交（`commit_google_play=false`／省略 `--commit-play`），Apple App Review 審查送審亦會維持草稿狀態（`confirm_submit=false`），直到你明確確認為止。

---

### 相關文件
- **[README](../i18n/README.zh-Hant.md)** — 專案概覽、2026 年商店規格表與 CI/CD 徽章。
- **[AI 整合參考](../AI.md)** — 全部 5 種 AI 供應商、環境變數、`ai_config.json`（`0600`）與 CLI 參數。
- **[MCP 伺服器參考](../MCP.md)** — 憑證設定、IDE／Agent 設定檔與完整的 45 項工具參考。
