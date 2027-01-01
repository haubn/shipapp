# ShipApp ユーザーガイド

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · **日本語** · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.ja.md) · [AI 連携リファレンス](../AI.md) · [MCP サーバーリファレンス](../MCP.md)

図解付きステップバイステップの **ShipApp ユーザーガイド**へようこそ。ShipApp は、**GPUI 0.3 / GPUI Kit 1.2** で構築されたクロスプラットフォーム対応の Rust デスクトップスタジオ（ヘッドレス CLI および **MCP サーバー**同梱）です。**Apple App Store Connect** および **Google Play Console**（2026 年仕様）向けのストアアセットをデザイン・検証・翻訳・公開できます。

## 目次

1. [はじめに・インストール](#1-はじめにインストール)
2. [ワークスペース概要とキーボードショートカット](#2-ワークスペース概要とキーボードショートカット)
3. [App Store & Google Play スクリーンショットのデザイン](#3-app-store--google-play-スクリーンショットのデザイン)
4. [100 種類以上のテンプレート、カスタムデザイン、ドラッグ＆ドロップオーバーレイ](#4-100-種類以上のテンプレートカスタムデザインドラッグドロップオーバーレイ)
5. [ストアフロントプレビュー — App Store & Google Play](#5-ストアフロントプレビュー--app-store--google-play)
6. [Google Play フィーチャーグラフィックスタジオ（`1024 × 500`）](#6-google-play-フィーチャーグラフィックスタジオ1024--500)
7. [アプリアイコンパックジェネレーター](#7-アプリアイコンパックジェネレーター)
8. [ローカライズ（32 ストアロケール）、コンプライアンス検証、エクスポート](#8-ローカライズ32-ストアロケールコンプライアンス検証エクスポート)
9. [AI スタジオ — ASO/SEO コピー、翻訳、デザイン、AI 背景](#9-ai-スタジオ--asoseo-コピー翻訳デザインai-背景)
10. [ヘッドレス CLI と CI/CD 自動化](#10-ヘッドレス-cli-と-cicd-自動化)
11. [MCP サーバー（`shipapp-mcp`）による自動公開](#11-mcp-サーバーshipapp-mcpによる自動公開)

---

## 1. はじめに・インストール

### 方法 A：ビルド済みリリースのダウンロード
**GitHub Releases** からお使いのプラットフォーム向けアーカイブをダウンロードします（すべてのアーカイブに `shipapp` スタジオ／CLI、ヘッドレス `shipapp-mcp` サーバー、`SHA256SUMS.txt` が同梱されています）。
- **macOS（Apple Silicon & Intel）**：`shipapp-<version>-macos-arm64.tar.gz` または `shipapp-<version>-macos-x64.tar.gz`（`ShipApp.app` と `shipapp-mcp` を収録）。
- **Windows（x64）**：`shipapp-<version>-windows-x64.zip`（`shipapp.exe` と `shipapp-mcp.exe`）。
- **Linux（x64）**：`shipapp-<version>-linux-x64.tar.gz`（`shipapp` と `shipapp-mcp`）。

### 方法 B：ソースからビルド
必要環境：Rust ツールチェーン（edition 2024、`rustc 1.100` で動作確認済み）。
- **Linux（Ubuntu/Debian）**：
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**：`xcode-select --install`
- **Windows**：Visual Studio C++ Build Tools（*C++ によるデスクトップ開発*）。

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### 初回起動とプロジェクトファイル
1. **スタジオの UI 言語を切り替える**（20 言語対応、デフォルトは **English**）：ヘッダーバー右上の言語バッジ（`EN`）をクリックすると、3 列の言語ポップオーバーが開きます。選択した言語は再起動後も自動で保持されます。
2. **ダーク／ライトテーマを切り替える**：ヘッダーバー右上の太陽／月アイコンをクリックします。
3. **`.shipapp.json` プロジェクトを作成・開く・保存する**：
   - ヘッダーバーの**新規／開く／保存**アイコンを使うか、`Cmd/Ctrl+O`（開く）、`Cmd/Ctrl+S`（保存）、`Cmd/Ctrl+Shift+S`（別名で保存）を押します。
   - CLI からローカライズ済みのスタータープロジェクトを直接作成することもできます。
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. ワークスペース概要とキーボードショートカット

<p align="center">
  <img src="../images/ja/studio-screenshots.png" alt="ShipApp スタジオのワークスペース概要" width="100%" />
</p>

ShipApp のワークスペースは、わかりやすい 5 つの領域で構成されています。
1. **上部ヘッダーバー**：アプリタイトル、**元に戻す／やり直し**ボタン、主要タブ（**スクリーンショット**、**フィーチャー**、**アイコン**、**エクスポート**、**AI スタジオ**）、現在の**コンテンツロケール**ポップオーバー（`en-US`）、**新規／開く／保存**ボタン、**UI 言語**セレクター（`EN`）、**テーマ**切り替え、およびクイック**エクスポート**ボタン。
2. **左レール**：`Slides (1–10)`（追加・複製・ドラッグ＆ドロップでの並べ替え・削除）と `Presets (100+)` クイックパレットを切り替えます。
3. **中央ステージ**：ライブキャンバスとモード切替バー（`Editor | App Store | Play | 100+ Presets`）、ターゲットデバイスチップ（`6.3"`、`6.9"`、`iPad`、`Play`、`Tab`）、およびスライド移動・**ズーム（`Fit / +/-`）**・ドラッグハンドル表示切替・**画像を選択…**を行う下部フローティング HUD。
4. **右インスペクタ**：タブ構成のコンテキスト連動コントロール（スクリーンショット画面では `Content | Design | Layers | Device`、フィーチャーグラフィック画面では `Content | Design`）。
5. **下部ステータスバー**：現在のプロジェクトファイルと未保存ドット、有効なロケール、選択中のスライド、ターゲット解像度、元に戻す履歴の深さ、リアルタイムのコンプライアンス概要（`Pass / Warn / Error`）を表示します。

### キーボードショートカット

| 操作 | macOS | Windows / Linux |
| :--- | :--- | :--- |
| 元に戻す／やり直し | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| 保存／別名で保存 | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| プロジェクトを開く | `Cmd+O` | `Ctrl+O` |
| アセットパックをエクスポート | `Cmd+E` | `Ctrl+E` |
| スライドを追加／複製 | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| スタジオタブを切り替え（1–5） | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| 拡大／縮小／リセット | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*（テキスト入力は元に戻す／やり直し履歴内で自動的にまとめられるため、`Cmd/Ctrl+Z` で自然な編集単位ごとに戻すことができます。）*

---

## 3. App Store & Google Play スクリーンショットのデザイン

1. **スライドの管理（1–10 枚）**
   - **+ Add slide** をクリック（または `Cmd/Ctrl+N`）してスライドを追加します。
   - 左レール上のスライドカードをドラッグして並べ替え、カード上のボタンで複製・削除できます。
   - Apple App Store はディスプレイサイズごとに **1–10 枚**、Google Play はデバイス種別ごとに **2–8 枚**のスクリーンショットを推奨しています。
2. **アプリスクリーンショットの取り込み**
   - **PNG / JPG / WebP** 画像を中央キャンバスへ直接ドラッグ＆ドロップするか、下部 HUD の **Pick Image…** をクリックします。
   - 右側の **`Content`** タブでは、共通のデフォルト画像として **Base screenshot** を設定できるほか、**Locale override** で現在の言語専用のローカライズ画像を割り当てられます。
3. **ローカライズテキストとタイポグラフィの編集**
   - ヘッダーの地球儀ドロップダウンから編集対象のストアロケール（例：`en-US`、`vi`、`ja`）を選択します。
   - **バッジ（Badge）**、**見出し（Headline）**（`Enter` で手動改行）、**サブタイトル（Subtitle）**を編集します。
   - タイポグラフィは **`Auto (Multilingual)`**（推奨）を選択すると、CJK・タイ語・デーヴァナーガリー文字・ギリシャ文字・キリル文字・アラビア文字・ヘブライ文字に適したシステムフォントが自動選択されます。**見出しサイズ（Headline Size）**はスライダーで調整できます。
4. **背景のカスタマイズ（`Design` タブ）**
   - `ColorSelect` ピッカーを使って **Solid**（単色）、**Linear Gradient**（角度スライダー付き線形グラデーション）、**Mesh Glow** を切り替えます。
   - **8 種類の背景パターン**（`None`、`Dots`、`Stripes`、`Rings`、`Orbs`、`Wave`、`Split`、`Glow Grid`）から選択できます。
   - **Apply to All** をクリックすると、ローカライズ済みテキストを上書きせずにすべてのスライドへデザイン設定を反映できます。
5. **レイアウトとデバイスフレームの選択（`Device` タブ）**
   - **8 種類のレイアウト**（`Text Top`、`Text Bottom`、`Centered`、`Tilt Left`、`Tilt Right`、`Split Left`、`Split Right`、`Hero Peek`）から選びます。
   - デバイスフレーム（**iPhone Dynamic Island**、**Android Punch-Hole**、**iPad/Tablet**、**Frameless**）を切り替え、拡大率・シャドウ・X/Y オフセットを微調整できます。
   - 下部 HUD で**ドラッグハンドル**を有効にすると、マグネット式の中央スナップガイド付きでテキストブロックやデバイスフレームをキャンバス上で直接ドラッグできます。

---

## 4. 100 種類以上のテンプレート、カスタムデザイン、ドラッグ＆ドロップオーバーレイ

<p align="center">
  <img src="../images/ja/studio-templates.png" alt="ShipApp 100 種類以上のテンプレートギャラリーとカスタムデザイン" width="100%" />
</p>

1. **100 種類の組み込みプリセットの閲覧・絞り込み**
   - 中央モードバーの **`100+ Presets`**（または左レールの **`Presets (100+)`** タブ）をクリックします。
   - **10 カテゴリ**（`Fintech`、`Social`、`Productivity`、`AI & Tech`、`E-Commerce`、`Health`、`Gaming`、`Education`、`Travel & Food`、`Minimal & Luxury`）で絞り込めます。
   - キーワード検索と **All / Dark / Light** のトーンボタンを組み合わせると、目的のスタイルを素早く見つけられます。
2. **テンプレートの適用・ドラッグ＆ドロップ**
   - **Apply** をクリックすると現在のスライドに適用され、**All** をクリックするとテキストを保ったまま全スライドのテーマを一括変更できます。
   - テンプレートカードを左レールのスライドカードや中央キャンバスへ直接ドラッグ＆ドロップすることもできます。
3. **カスタムテンプレートの作成・保存**
   - プリセットバーに名前を入力して **Save Slide Preset** をクリックすると、現在のスライドデザインを再利用可能なテンプレートとして保存できます（`.shipapp.json` と `~/.config/shipapp/custom_templates.json` の両方に永続化されます）。
   - 組み込みプリセットのカスタマイズ／複製アイコンをクリックすると、**Custom** テンプレートにコピーして編集を続けられます。
4. **ドラッグ＆ドロップオーバーレイ要素（`Layers` タブ）**
   - 右インスペクタの **`Layers`** タブを開き、**9 種類のオーバーレイ要素**（`BadgePill`、`MetricCard`、`TextCallout`、`Shape`、`ImageSticker`［PNG/JPG/WebP/SVG］）を追加またはキャンバスの任意の位置へドラッグできます。
   - オーバーレイのテキスト・色・幅・不透明度・回転を調整したり、中央スナップガイド付きでキャンバス上を移動したり、削除ボタンで取り除いたりできます。

---

## 5. ストアフロントプレビュー — App Store & Google Play

<p align="center">
  <img src="../images/ja/studio-storefront.png" alt="App Store & Google Play のシミュレーションストアフロントプレビュー" width="100%" />
</p>

1. 中央モードバーの **`App Store`** または **`Play`** をクリックすると、実際のストア掲載ページ上でスクリーンショットのカルーセルがどう表示されるかシミュレーションできます。
2. 隣り合うスライド同士の視覚的なリズム（背景色の切り替え、見出しの長さのバランス、サムネイルサイズでの読みやすさ）を確認します。
3. プレビュー内のスクリーンショットをクリックすると、そのスライドの編集画面へすぐ戻れます。
4. 上部ヘッダーのドロップダウンからストアロケールを切り替え、翻訳済みギャラリーや **RTL** レイアウト（`ar`、`he`）を並べて確認できます。

---

## 6. Google Play フィーチャーグラフィックスタジオ（`1024 × 500`）

<p align="center">
  <img src="../images/ja/studio-feature-graphic.png" alt="セーフゾーンガイド付き Google Play フィーチャーグラフィックスタジオ" width="100%" />
</p>

1. **`Feature`** タブ（`Cmd/Ctrl+2`）を開きます。
2. **3 種類のバナーレイアウト**（`Text Left • Phone Right`、`Centered Minimal`、`Phone Left • Text Right`）から 1 つ選びます。
3. 現在のストアロケール向けに **Badge**、**Headline**、**Tagline** を編集します。
4. **Show App Icon** と **Show Phone Preview** を切り替えます。デフォルトではスマートフォンプレビューにスライド 1 が自動で使用されますが、別のスクリーンショットをドロップまたは選択することもできます。
5. **`Design`** タブに切り替えて色やパターンをカスタマイズするか、下部の **Sync colors from Slide 1** をクリックしてスクリーンショットと配色を自動同期します。
6. 破線の**セーフゾーンガイド（Safe-Zone Guide）**は、見出しやアイコンが Google Play のトリミング領域にかからないよう確認するためのものです。これは**プレビュー専用**であり、エクスポートファイルに描画されることは**ありません**。

<p align="center">
  <img src="../images/ja/output-feature-graphic.png" alt="ShipApp でエクスポートした Google Play フィーチャーグラフィック 1024x500" width="80%" />
</p>

---

## 7. アプリアイコンパックジェネレーター

<p align="center">
  <img src="../images/ja/studio-icon-pack.png" alt="アプリアイコンパックジェネレーターとストアモックアップ" width="100%" />
</p>

1. **`Icon`** タブ（`Cmd/Ctrl+3`）を開きます。
2. 正方形のソースアイコン（`resvg` 対応の **PNG / JPG / WebP / SVG**）をドロップまたは選択するか、内蔵のモノグラムエンブレムを**アプリ名**と配色でカスタマイズします。
3. **5 種類のマスク**（`iOS Squircle`、`App Store Raw`、`Google Play`、`Android Round`、`Adaptive FG`［66% セーフゾーン］）で見た目を確認します。
4. **iOS ホーム画面**および **Google Play 掲載ページ**のモックアップと、**小サイズ視認性チェック**（`96px`、`64px`、`48px`、`32px`）で実際の見え方を検証します。
5. 右側でエクスポート設定を切り替えます。
   - **Flatten alpha for App Store**：`icons/app_store/AppStore_1024x1024.png` を不透明な 24 ビット RGB PNG としてエクスポートします（App Store Connect のリジェクトを防止）。
   - **Export Xcode `AppIcon.appiconset`**：18 サイズの iOS アイコンと `Contents.json` を生成します。
   - **Export Android `res/mipmap-*`**：`mdpi` → `xxxhdpi` 向けの `ic_launcher.png`、`ic_launcher_round.png`、`ic_launcher_foreground.png` を生成します。
   - さらに `icons/google_play/PlayStore_512x512.png`（32 ビット RGBA PNG、`<= 1024 KB`）も出力されます。

---

## 8. ローカライズ（32 ストアロケール）、コンプライアンス検証、エクスポート

<p align="center">
  <img src="../images/ja/studio-export.png" alt="エクスポート対象、32 ストアロケール、コンプライアンス検証" width="100%" />
</p>

1. **`Export`** タブ（`Cmd/Ctrl+4`）を開きます。
2. **エクスポート対象の選択（2026 年仕様）**：
   - **Apple App Store Connect**：iPhone `6.3"`（`1206×2622`、必須デフォルト）、`6.9"`（`1320×2868`）、`6.5"`（`1284×2778`）、iPad `13"`（`2064×2752`）、iPad `11"`（`1668×2388`）。
   - **Google Play Console**：Phone Portrait（`1080×1920`、必須）、Phone Landscape（`1920×1080`）、Tablet `7"`（`1200×1920`）、Tablet `10"`（`1600×2560`）。
   - **Recommended** をクリックすると、2026 年の標準推奨セットをワンクリックで有効化できます。
3. **最大 32 のストアロケールを追加・管理**：
   - **5 つのワンクリック地域パック**（`Global Top 5`、`Americas`、`Southeast Asia`、`Europe`、`East Asia`）のいずれかをクリックします。
   - または、**主要な 32 の App Store & Google Play ロケール**（**RTL** 自動配置対応の `ar`・`he` をはじめ、`zh-Hans`、`zh-Hant`、`ja`、`ko`、`hi`、`th`、`vi`、`ru`、`el` および欧州・米州の各ロケール）から個別にチップを選択できます。
   - 各行にスライド見出しの入力状況（例：`4/4`）と対応する Apple／Google Fastlane コードが表示されます。
4. **ストアコンプライアンス検証の確認**：
   - **公開準備ステータス（Launch Readiness）**バナー（`Pass / Warn / Error`）を確認し、`All`、`Issues`、`Pass` で絞り込みます。
   - ShipApp はスライド枚数、必須デバイスターゲット、不透明な 24 ビット RGB チャンネル（アルファによる審査落ちゼロ）、Google Play の容量上限、フィーチャーグラフィックの解像度、参照切れのソースファイルパスを検査します。
   - 修正後はいつでも **Re-check** をクリックして再検証できます。
5. **フルアセットパックのエクスポート**：
   - **Export Full Asset Pack** をクリック（または `Cmd/Ctrl+E`）し、リアルタイムの進捗バーを確認します。
   - **`Standard`**（`app_store/`、`google_play/`、`icons/`）、**`Fastlane`**（`fastlane/screenshots/<apple_locale>/`、`fastlane/metadata/android/<play_locale>/images/`、および `store_listings` が存在する場合は SEO テキストファイル）、**`validation_report.json`**、さらにオプションで **`<app>_store_assets.zip`** がまとめて出力されます。
   - **Reveal Folder** をクリックして出力ファイルを確認できます。

<p align="center">
  <img src="../images/ja/output-screenshots.png" alt="ShipApp でエクスポートした App Store iPhone 6.3 サンプルスクリーンショット" width="100%" />
</p>

---

## 9. AI スタジオ — ASO/SEO コピー、翻訳、デザイン、AI 背景

<p align="center">
  <img src="../images/ja/studio-ai.png" alt="ShipApp AI スタジオのワークスペース" width="100%" />
</p>

**`AI Studio`** タブ（`Cmd/Ctrl+5`）を開いてお好みの AI プロバイダーを接続すると、コピーライティング、ローカライズ、デザイン選定、背景画像生成を自動化できます。*（環境変数やモデルの詳細は [AI 連携リファレンス](../AI.md) を参照してください。）*

### ステップ 1：プロバイダーの設定（安全なローカル保存）
- **左パネル → AI Provider Settings**：`OpenAI`、`Gemini`、`Claude`、`Ollama`（ローカル実行・API キー不要）、または `Custom`（OpenRouter、Groq、vLLM など OpenAI 互換エンドポイント）を選択します。
- **API Key**、**Base URL**、**Model** を入力します。
- テキスト専用プロバイダー（`Claude`、`Ollama`）でも AI 画像生成を使いたい場合は、**Image Provider Override** を `OpenAI` または `Gemini` に設定してください。
- **Save Settings** をクリックすると、認証情報は `~/.config/shipapp/ai_config.json` のみに保存され、Unix では **`0600`** 権限が付与されます。**API キーが `.shipapp.json` に書き込まれることは決してありません。**
- **Test Connection** をクリックし、緑色の `READY` バッジが表示されることを確認します。

### ステップ 2：アプリの概要とブランドトーンを入力
- **What does your app do?** にアプリの主な機能、ターゲット層、強みを記入します。
- **Brand Tone** チップから `Professional`、`Playful`、`Minimal`、`Bold` を選択します。

### ステップ 3：4 つの AI ワークフローを実行
1. **ASO Copywriter**：現在のロケールの全スライドとフィーチャーグラフィックのバッジ・見出し・サブタイトルを書き換え、SEO ストア掲載メタデータ（`store_listings[locale]`、`Play /30 • Short /80 • iOS KW /100` の文字数上限をリアルタイム表示）を保存します。
2. **1-Click Translate & SEO Pack**：ロケールパック（`Project`、`Global Top 5`、`Americas`、`Europe`、`East Asia`、`SEA`、`All 32`）を選び、次のいずれかを実行します。
   - **Translate**：既存のスライド、フィーチャーグラフィック、SEO メタデータを一括翻訳します。
   - **Full SEO Pack**（必要に応じて **With AI BG** をオン）：現地語ネイティブの SEO コピーと、各文化圏に合わせたロケール別 AI 背景を生成します。
3. **AI Design Director**：ShipApp の **100 種類の組み込みテンプレート**から最適なものを選択し、統一感のある 16 進カラーパレットとスライド別レイアウトを生成して、**1 回の操作（`Cmd/Ctrl+Z` で取り消し可能）**で適用します。
4. **AI Image Generator**：`Slide BG`、`Feature BG`、`App Icon` のいずれかを選び、対象範囲を **`All Locales`** または **`Only <active_locale>`**（`localized_background_images[locale]`）に指定して、プロンプト（背景画像内に文字を含めないよう指定推奨）を入力し、**Generate & Apply** をクリックします。元に戻すには **Clear BG** を使用します。

生成されたすべての SEO メタデータ、デザイン選定理由、翻訳サマリーは **AI Output Preview** パネルに即座に表示されます。

---

## 10. ヘッドレス CLI と CI/CD 自動化

スクリプトや CI/CD パイプラインから `shipapp` CLI を直接呼び出せます。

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

`--layout both`（または `fastlane`）指定時に自動生成される Fastlane ディレクトリ：
- **iOS（`deliver`）**：`screenshots_path` に `<out>/fastlane/screenshots` を設定します。
- **Android（`supply`）**：`metadata_path` に `<out>/fastlane/metadata/android` を設定します。

---

## 11. MCP サーバー（`shipapp-mcp`）による自動公開

ShipApp には、**45 個のツール**、**4 つのリソース**、**4 つのプロンプト**を備えた pure-Rust 製ヘッドレス **Model Context Protocol (MCP)** stdio サーバー（`shipapp-mcp` または `shipapp mcp`）が同梱されており、AI アシスタント（Antigravity、Cursor、Claude Desktop、Claude Code、VS Code）から **Google Play Console** と **Apple App Store Connect** へ直接連携できます。

### クイック検証
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### 安全な公開ワークフロー
1. Google Play サービスアカウント JSON（`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`）と Apple App Store Connect `.p8` キー（`APPLE_ASC_ISSUER_ID`、`APPLE_ASC_KEY_ID`、`APPLE_ASC_PRIVATE_KEY_PATH`）を設定します。
2. MCP クライアント設定に `shipapp-mcp` を追加します（正確な JSON スニペットは [MCP サーバーリファレンス](../MCP.md) を参照してください）。
3. 必ず**最初にドライラン**（デフォルト `dry_run=true`）を実行し、生成されたタイトル・キーワード・説明文・画像サイズ・予定 API 呼び出しを確認します。
4. 確認が完了してから本番アップロードを実行します（`dry_run=false` または CLI の `--live`）。明示的に確認するまで、Google Play の編集内容はデフォルトで未コミット（`commit_google_play=false`／`--commit-play` 省略）のまま保持され、Apple App Review への提出も下書き（`confirm_submit=false`）に留まります。

---

### 関連ドキュメント
- **[README](../i18n/README.ja.md)** — プロジェクト概要、2026 年ストア仕様表、CI/CD バッジ。
- **[AI 連携リファレンス](../AI.md)** — 全 5 種の AI プロバイダー、環境変数、`ai_config.json`（`0600`）、CLI フラグ。
- **[MCP サーバーリファレンス](../MCP.md)** — 認証情報のセットアップ、IDE／エージェント設定、全 45 ツールのリファレンス。
