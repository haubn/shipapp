<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — GPUI ベースの App Store & Google Play スタジオ

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · **日本語** · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[ユーザーガイド — 画像付きステップバイステップ解説](../guides/USER_GUIDE.ja.md)**

**ShipApp** は、**GPUI 0.3 / GPUI Kit 1.2** で構築されたクロスプラットフォーム対応の Rust デスクトップスタジオ（ヘッドレス CLI および **MCP サーバー**同梱）です。**Apple App Store Connect** および **Google Play Console**（2026 年仕様の解像度に対応）向けの完全なアセットパックを生成・検証・公開できます。

<p align="center">
  <img src="../images/ja/studio-screenshots.png" alt="ShipApp — GPUI ベースのスクリーンショットスタジオ" width="100%" />
</p>

## スタジオインターフェース

| 100 種類以上のテンプレートギャラリーとカスタムデザイン（ドラッグ＆ドロップ） | ストアフロントプレビュー（App Store / Google Play） |
| :---: | :---: |
| ![100 種類以上のテンプレートギャラリー](../images/ja/studio-templates.png) | ![ストアフロントプレビュー](../images/ja/studio-storefront.png) |

| フィーチャーグラフィックスタジオ（`1024 × 500`） | アプリアイコンパックと実機モックアップ |
| :---: | :---: |
| ![フィーチャーグラフィックスタジオ](../images/ja/studio-feature-graphic.png) | ![アプリアイコンパック](../images/ja/studio-icon-pack.png) |

### エクスポート、リリース準備状況チェック、32 のストアロケール
<p align="center">
  <img src="../images/ja/studio-export.png" alt="エクスポート、リリース準備状況チェック、32 のストアロケール" width="100%" />
</p>

## ShipApp から直接エクスポートされたサンプルアセット

### App Store スクリーンショット — iPhone 6.3"（`1206 × 2622 px`）
<p align="center">
  <img src="../images/ja/output-screenshots.png" alt="ShipApp でエクスポートした App Store iPhone 6.3 インチのサンプルスクリーンショット" width="100%" />
</p>

### Google Play フィーチャーグラフィック（`1024 × 500 px`、セーフゾーンガイドは自動で非表示）
<p align="center">
  <img src="../images/ja/output-feature-graphic.png" alt="ShipApp でエクスポートした Google Play フィーチャーグラフィック 1024x500" width="80%" />
</p>

## 主な機能

1. **スクリーンショットスタジオ、100 種類以上のテンプレート＆ドラッグ＆ドロップキャンバス**
   - 1〜10 枚のスライドを管理：追加、複製、**ドラッグ＆ドロップによる並び替え**、削除が可能。左サイドバーで `Slides | Presets (100+)` を切り替えられます。
   - 中央のモードバーで `Editor | App Store | Play | 100+ Presets` を切り替え可能。フローティングズーム HUD（`Fit / +/-`）とフレームのドラッグ切り替え機能を備えています。
   - **10 カテゴリにわたる 100 種類の組み込みテンプレート**（`Fintech`、`Social`、`Productivity`、`AI & Tech`、`E-Commerce`、`Health`、`Gaming`、`Education`、`Travel & Food`、`Minimal & Luxury`）を収録。検索、ダーク／ライトフィルター、**8 種類の背景パターン**（`None`、`Dots`、`Stripes`、`Rings`、`Orbs`、`Wave`、`Split`、`Glow Grid`）に対応しています。
   - **カスタムテンプレート**：任意のスライドを再利用可能なテンプレートとして保存したり、プリセットを複製したりできます（`.shipapp.json` および `~/.config/shipapp/custom_templates.json` に永続化）。
   - **Canva スタイルのドラッグ＆ドロップ**：テンプレートをキャンバスやスライドカードへドラッグ可能。**`Layers`** タブから **9 種類のオーバーレイ要素**（`BadgePill`、`MetricCard`、`TextCallout`、`Shape`、`ImageSticker`）を指定の座標へ直接ドロップできます。テキストブロック、デバイスフレーム、オーバーレイは**マグネット式の中央スナップガイド**付きで移動でき、素早く削除することも可能です。
   - **8 種類の基本レイアウト**（`Text Top`、`Text Bottom`、`Centered`、`Tilt Left`、`Tilt Right`、`Split Left`、`Split Right`、`Hero Peek`）に対応。iPhone の Dynamic Island、Android のパンチホール、iPad／タブレット、および**フレームレス**モードを選択できます。
   - ソリッド、リニアグラデーション、メッシュグロー背景に対応。`ColorSelect` とドラッグ＆ドロップによる **PNG / JPG / WebP** 画像インポートを備えています。
2. **Google Play フィーチャーグラフィックスタジオ（`1024 × 500`）**
   - 3 種類のビジュアルバナーレイアウトカード、スライド 1 からのワンクリックカラー同期、複数行対応の `Textarea`、`ColorSelect`、スクリーンショットの直接ドラッグ＆ドロップインポートに対応しています。
   - セーフゾーンガイドは**プレビュー専用**で、エクスポート時には自動的に非表示になります。
3. **アプリアイコンパックジェネレーター**
   - PNG / JPG / WebP / **SVG**（`resvg`）の元画像をドラッグ＆ドロップまたはファイル選択で読み込めます。
   - 5 種類のマスク（`iOS Squircle`、`App Store Raw`、`Google Play`、`Android Round`、`Adaptive FG`）、**iOS ホーム画面および Google Play ストアのモックアップ**、小サイズ時の視認性確認ストリップで即座にプレビューできます。
   - エクスポート出力：
     - `icons/app_store/AppStore_1024x1024.png`（24 ビット RGB PNG、アルファなし）
     - `icons/google_play/PlayStore_512x512.png`（32 ビット RGBA PNG、`<= 1024 KB`）
     - `icons/ios/AppIcon.appiconset/`（Xcode `Contents.json` 同梱、18 サイズ）
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/`（`ic_launcher.png`、`ic_launcher_round.png`、`ic_launcher_foreground.png`）
4. **多言語対応：32 の主要ストアロケールとマルチスクリプト／RTL 描画**
   - **32 の主要な App Store Connect & Google Play Console ロケール**（デフォルトは `en-US`、他に `en-GB`、`en-AU`、`zh-Hans`、`zh-Hant`、`ja`、`ko`、`es-ES`、`es-MX`、`pt-BR`、`pt-PT`、`fr-FR`、`fr-CA`、`de-DE`、`it`、`ru`、`ar`、`he`、`hi`、`vi`、`id`、`th`、`ms`、`tr`、`nl-NL`、`pl`、`uk`、`sv`、`da`、`el`、`cs`、`ro`）およびカスタム BCP-47 タグに対応しています。
   - **ワンクリックで適用できる 5 つの地域パック**：`Global Top 5`、`Americas`、`Southeast Asia`、`Europe`、`East Asia`。
   - ロケールごとのスターターコピー、**Fastlane iOS / Play コードマッピング**、スライドカバー率マトリックス、ロケール別のスクリーンショット上書きに対応しています。
   - **CJK**、**タイ文字**、**デーヴァナーガリー文字**、**ギリシャ文字**、**キリル文字**、**ベトナム語**のシステムフォントを自動選択し、**アラビア語**（`ar`）および**ヘブライ語**（`he`）では自動的に **RTL** 配置を適用します。
5. **自動コンプライアンス検証とリリース準備状況チェック**
   - `All / Error / Warn / Pass` フィルター付きのリリース準備状況（Launch Readiness）バナーと、エクスポート後のバイナリヘッダー検証（解像度、RGB8 / RGBA8 アルファチャンネル、バイト上限、元画像パス）を備えています。
   - エクスポート済みアセットと同じディレクトリに `validation_report.json` を出力します。
6. **Standard / Fastlane（`deliver` & `supply`）/ Both ＋ ZIP エクスポート**
   - Export タブ内にリアルタイムのエクスポート進捗バーを表示します。
   - Standard：`app_store/<locale>/<target>/01_slide.png`、`google_play/<locale>/...`、`icons/...`
   - Fastlane：`fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` および `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - オプションで `<app>_store_assets.zip` アーカイブを生成できます。
7. **デスクトップスタジオ UX：20 の UI 言語（デフォルトは英語）、Undo / Redo、ショートカット、ステータスバー、テーマ**
   - 3 カラムのヘッダーポップオーバーで切り替えられる **20 のスタジオ UI 言語**（デフォルトは**英語**）に対応し、プレースホルダーの即時更新と設定の永続化を行います：`English`、`简体中文`、`繁體中文`、`日本語`、`한국어`、`Español`、`Português`、`Français`、`Deutsch`、`Italiano`、`Русский`、`العربية`、`हिन्दी`、`Tiếng Việt`、`Bahasa Indonesia`、`ภาษาไทย`、`Türkçe`、`Nederlands`、`Polski`、`Bahasa Melayu`。
   - 連続入力の結合（coalescing）を備えた上限付き **Undo / Redo**（`Ctrl/Cmd+Z`、`Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`）。
   - ショートカット：`Cmd/Ctrl+S`（保存）、`Cmd/Ctrl+Shift+S`（名前を付けて保存）、`Cmd/Ctrl+O`（開く）、`Cmd/Ctrl+E`（エクスポート）、`Cmd/Ctrl+N`（新規スライド）、`Cmd/Ctrl+D`（スライドを複製）、`Cmd/Ctrl+1..4`（タブ切り替え）、`Cmd/Ctrl+=/- /0`（ズーム）。
   - 下部ステータスバーにプロジェクトファイル／未保存状態、ロケール、ターゲット仕様、Undo 履歴数、コンプライアンスバッジを表示します。
   - **ダーク／ライトテーマ**を即座に切り替えられます。
8. **Google Play Console & Apple App Store Connect 向け MCP サーバー（`shipapp-mcp`）**
   - Pure-Rust のヘッドレス **Model Context Protocol (MCP)** stdio サーバー（`rustls`、`ring` RS256、`p256` ES256 を採用し、OpenSSL や GUI 依存はゼロ）で、`shipapp-mcp` および `shipapp mcp` の両方として提供されます。
   - **36 のツール**、**3 つのリソース**、**3 つのプロンプト**を公開し、Google Play Android Publisher API v3（編集セッション、ストア掲載情報、スクリーンショット／アイコン／フィーチャーグラフィックのアップロード、トラック、AAB バンドル、レビュー）、Apple App Store Connect API v1（アプリ、バージョン、ローカライズ、MD5 検証付き 3 ステップのスクリーンショットアップロード、ビルド、TestFlight ベータグループ、レビュー、審査提出）、および ShipApp の検証／エクスポート／同期ブリッジをカバーします。
   - 安全なデフォルト設定：未コミットの編集（`commit=false`）、アセット同期のドライラン（`dry_run=true`）、App Review 提出の下書き扱い（`confirm_submit=false`）、シークレットのログ出力ゼロ、Apple の事前署名済みアップロード URL への Bearer トークン転送ゼロ。詳細なセットアップとクライアント設定については **[docs/MCP.md](../MCP.md)** を参照してください。

## 2026 年ストアアセット仕様

| プラットフォーム | ターゲット | 解像度 | エクスポート形式 |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(必須)* | `1206 × 2622` | 24 ビット RGB PNG / JPEG（アルファなし） |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24 ビット RGB PNG / JPEG（アルファなし） |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24 ビット RGB PNG / JPEG（アルファなし） |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24 ビット RGB PNG / JPEG（アルファなし） |
| Apple App Store | iPad 11" | `1668 × 2388` | 24 ビット RGB PNG / JPEG（アルファなし） |
| Google Play | スマートフォン縦向き *(必須・2〜8 枚)* | `1080 × 1920` | 24 ビット RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | スマートフォン横向き | `1920 × 1080` | 24 ビット RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | タブレット 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24 ビット RGB PNG / JPEG（`<= 8 MB`） |
| Google Play | フィーチャーグラフィック | `1024 × 500` | 24 ビット RGB PNG / JPEG（アルファなし） |
| ストアアイコン | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8（アルファなし）/ RGBA8（`<= 1024 KB`） |

## システム要件

- **Rust** ツールチェイン（edition 2024、`rustc 1.100` で検証済み）。
- **Linux (Ubuntu/Debian)**：
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**：Xcode Command Line Tools（`xcode-select --install`）。
- **Windows**：Visual Studio C++ Build Tools（C++ によるデスクトップ開発）。

## 使い方

### GPUI デスクトップスタジオを起動
```bash
cargo run
```

### CI/CD 向けヘッドレス CLI
```bash
# デモプロジェクトを生成（デフォルトは英語 en-US、ベトナム語 VI のサンプル翻訳付き）
cargo run -- init-demo ./demo.shipapp.json

# 2026 年の App Store & Google Play ルールに対して検証（全 20 の UI 言語コードに対応）
cargo run -- validate ./demo.shipapp.json --lang en

# 完全なアセットパックをエクスポート（Standard + Fastlane + ZIP）
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane 連携：
- **iOS（`deliver`）**：`screenshots_path` に `<out>/fastlane/screenshots` を設定します。
- **Android（`supply`）**：`metadata_path` に `<out>/fastlane/metadata/android` を設定します。

### MCP サーバークイックスタート（`shipapp-mcp`）
```bash
# ヘッドレス MCP バイナリをビルド（GUI 依存なし）
cargo build -p shipapp-mcp --release

# Google Play & App Store Connect の認証情報を安全に検証（シークレットは出力されません）
./target/release/shipapp-mcp --check-auth

# stdio MCP サーバーを起動（単体またはメインバイナリ経由）
./target/release/shipapp-mcp
# または: cargo run -- mcp
```

詳細なセットアップ手順、環境変数、Antigravity / Claude / Cursor / VS Code の設定、および 36 ツールの一覧リファレンスは **[docs/MCP.md](../MCP.md)** を参照してください。

## テスト

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions（CI & リリース）

2 つの自動ワークフローが **4 つの並列ランナー**上で **macOS（ARM64 & Intel）**、**Windows（x64）**、**Linux（x64）** 向けビルドを実行します。

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**：`main` へのプッシュ、Pull Request、`workflow_dispatch` で実行されます。
  - `lint-and-test`：`cargo clippy --workspace --all-targets -- -D warnings`、`cargo test -p shipapp-core --release --locked`、`cargo test -p shipapp-mcp --locked`、`cargo test -p shipapp-app --locked` を実行します。
  - `build`：`macos-15-intel`（`lipo -archs` 確認付きの ARM64 + x86_64）、`windows-latest`、`ubuntu-latest` 上で `shipapp` と `shipapp-mcp` の両方のリリースバイナリをコンパイルし、CLI と `--check-auth` のスモークテストを実行したうえで、`.sha256` チェックサム付きアーカイブをアップロードします。
  - `workflow_dispatch` の入力 `macos_runner`（`macos-15-intel`、`macos-26-intel`、`macos-15`、`macos-26`、`macos-latest`、`self-hosted`）に対応しています。
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**：`v*` タグのプッシュ（または `workflow_dispatch`）で実行され、`shipapp` と `shipapp-mcp` のアーカイブを `SHA256SUMS.txt` とともにパッケージ化して **GitHub Release** を公開します。
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## ワークスペース構成

- `crates/shipapp-core`：プロジェクトモデル（`.shipapp.json`）、2026 年ストア仕様、20 言語の UI i18n（デフォルトは英語）、32 のストアロケール、100 種類以上のテンプレート、CPU レンダラー（`tiny-skia` + `cosmic-text` + `resvg`）、コンプライアンス検証機能、およびバッチエクスポーター／ZIP 生成機能。
- `crates/shipapp-mcp`：Google Play Android Publisher API v3、Apple App Store Connect API v1、および ShipApp アセット同期ブリッジ向けのヘッドレス MCP stdio サーバー（`shipapp-mcp`、pure-Rust の `rustls` + `ring` + `p256`）。
- `crates/shipapp-app`：GPUI デスクトップスタジオ（`gpui-kit`）＋ CLI（`clap`、`shipapp mcp` を含む）。
