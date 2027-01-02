<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — GPUI 기반 App Store & Google Play 스튜디오

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · **한국어** · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[사용자 가이드 — 이미지 포함 단계별 설명서](../guides/USER_GUIDE.ko.md)**

**ShipApp**은 **GPUI 0.3 / GPUI Kit 1.2**로 구축된 크로스 플랫폼 Rust 데스크톱 스튜디오(헤드리스 CLI 및 **MCP 서버** 포함)로, **Apple App Store Connect** 및 **Google Play Console**(2026년 규격)용 전체 에셋 팩을 생성, 검증 및 게시합니다.

<p align="center">
  <img src="../images/ko/studio-screenshots.png" alt="ShipApp — GPUI 기반 스크린샷 스튜디오" width="100%" />
</p>

## 스튜디오 인터페이스

| 100개 이상의 템플릿 갤러리 및 커스텀 디자인 (드래그 앤 드롭) | 스토어프론트 미리보기 (App Store / Google Play) |
| :---: | :---: |
| ![100개 이상의 템플릿 갤러리](../images/ko/studio-templates.png) | ![스토어프론트 미리보기](../images/ko/studio-storefront.png) |

| 그래픽 이미지(Feature Graphic) 스튜디오 (`1024 × 500`) | 앱 아이콘 팩 및 실제 목업 |
| :---: | :---: |
| ![그래픽 이미지(Feature Graphic) 스튜디오](../images/ko/studio-feature-graphic.png) | ![앱 아이콘 팩](../images/ko/studio-icon-pack.png) |

### 내보내기, 출시 준비 상태 및 32개 스토어 로캘
<p align="center">
  <img src="../images/ko/studio-export.png" alt="내보내기, 출시 준비 상태 및 32개 스토어 로캘" width="100%" />
</p>

## ShipApp에서 직접 내보낸 샘플 에셋

### App Store 스크린샷 — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/ko/output-screenshots.png" alt="ShipApp에서 내보낸 App Store iPhone 6.3 스크린샷 샘플" width="100%" />
</p>

### Google Play 그래픽 이미지 (`1024 × 500 px`, 안전 영역 가이드 자동 숨김)
<p align="center">
  <img src="../images/ko/output-feature-graphic.png" alt="ShipApp에서 내보낸 Google Play 그래픽 이미지 1024x500" width="80%" />
</p>

## 주요 기능

1. **스크린샷 스튜디오, 100개 이상의 템플릿 및 드래그 앤 드롭 캔버스**
   - 1–10개의 슬라이드를 관리합니다(추가, 복제, **드래그 앤 드롭 순서 변경**, 삭제). 왼쪽 사이드바에서 `Slides | Presets (100+)`를 전환할 수 있습니다.
   - 중앙 모드 바에서 `Editor | App Store | Play | 100+ Presets`를 전환하며 플로팅 줌 HUD(`Fit / +/-`)와 드래그 프레임 토글을 제공합니다.
   - **10개 카테고리**(`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`)에 걸친 **100개의 기본 내장 템플릿**을 검색, 다크/라이트 필터 및 **8가지 배경 패턴**(`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`)과 함께 제공합니다.
   - **커스텀 템플릿**: 원하는 슬라이드를 재사용 가능한 템플릿으로 저장하거나 기존 프리셋을 복제할 수 있습니다(`.shipapp.json` 및 `~/.config/shipapp/custom_templates.json`에 저장).
   - **Canva 스타일 드래그 앤 드롭**: 템플릿을 캔버스나 슬라이드 카드로 드래그하고, **`Layers`** 탭에서 **9가지 오버레이 요소**(`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`)를 정확한 좌표로 직접 드래그해 배치할 수 있습니다. **자석 중앙 스냅 가이드** 및 빠른 삭제 기능으로 텍스트 블록, 기기 프레임, 오버레이를 손쉽게 이동할 수 있습니다.
   - **8가지 스키매틱 레이아웃**(`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`)과 iPhone Dynamic Island, Android 펀치홀, iPad/태블릿, **프레임리스(Frameless)** 모드를 지원합니다.
   - 단색(Solid), 선형 그라디언트(Linear Gradient), 메시 글로우(Mesh Glow) 배경과 `ColorSelect`, 드래그 앤 드롭 **PNG / JPG / WebP** 이미지 가져오기를 지원합니다.
2. **Google Play 그래픽 이미지(Feature Graphic) 스튜디오 (`1024 × 500`)**
   - 3가지 비주얼 배너 레이아웃 카드, 슬라이드 1의 색상 원클릭 동기화, 여러 줄 입력용 `Textarea`, `ColorSelect`, 드래그 앤 드롭 스크린샷 직접 가져오기를 제공합니다.
   - 안전 영역 가이드(Safe-Zone Guides)는 **미리보기 전용**이며 내보내기 시 자동으로 숨겨집니다.
3. **앱 아이콘 팩 생성기**
   - PNG / JPG / WebP / **SVG**(`resvg`) 원본 아트워크를 드래그 앤 드롭하거나 파일 탐색기로 가져옵니다.
   - 5가지 마스크(`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **iOS 홈 화면 및 Google Play 스토어 목업**, 소형 크기 가독성 스트립에서 즉시 미리 볼 수 있습니다.
   - 내보내기 항목:
     - `icons/app_store/AppStore_1024x1024.png` (24비트 RGB PNG, 알파 채널 없음)
     - `icons/google_play/PlayStore_512x512.png` (32비트 RGBA PNG, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` 및 Xcode `Contents.json` (18가지 크기)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **다국어: 32개 인기 스토어 로캘 및 다중 스크립트 / RTL 렌더링**
   - **32개 인기 App Store Connect 및 Google Play Console 로캘**(`en-US` 기본값, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`)과 사용자 지정 BCP-47 태그를 지원합니다.
   - **5가지 원클릭 지역 팩**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - 로캘별 시작 문구(starter copy), **Fastlane iOS/Play 코드 매핑**, 슬라이드 커버리지 매트릭스, 로캘별 스크린샷 재정의를 제공합니다.
   - **CJK**, **태국어**, **데바나가리 문자**, **그리스어**, **키릴 문자**, **베트남어**용 시스템 글꼴 자동 선택과 **아랍어**(`ar`) 및 **히브리어**(`he`)용 자동 **RTL** 정렬을 지원합니다.
5. **자동 규정 준수 검증기 및 출시 준비 상태**
   - `All / Error / Warn / Pass` 필터를 갖춘 출시 준비 상태 배너와 내보내기 후 바이너리 헤더 검사(해상도, RGB8/RGBA8 알파 채널, 용량 제한, 원본 이미지 경로)를 제공합니다.
   - 내보낸 에셋과 함께 `validation_report.json`을 생성합니다.
6. **Standard / Fastlane (`deliver` & `supply`) / Both + ZIP 내보내기**
   - Export 탭 내부에서 실시간 내보내기 진행률 표시줄을 제공합니다.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` 및 `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - 선택적 `<app>_store_assets.zip` 아카이브 생성을 지원합니다.
7. **데스크톱 스튜디오 UX: 20개 UI 언어(영어 기본값), 실행 취소/다시 실행, 단축키, 상태 표시줄 및 테마**
   - 헤더의 3열 팝오버를 통해 **20개 스튜디오 UI 언어**(기본값 **영어**)를 실시간 플레이스홀더 업데이트 및 설정 저장과 함께 전환할 수 있습니다: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - 히스토리 제한이 있는 **실행 취소 / 다시 실행(Undo / Redo)** 및 입력 병합(typing coalescing) 지원(`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - 단축키: `Cmd/Ctrl+S` (저장), `Cmd/Ctrl+Shift+S` (다른 이름으로 저장), `Cmd/Ctrl+O` (열기), `Cmd/Ctrl+E` (내보내기), `Cmd/Ctrl+N` (새 슬라이드), `Cmd/Ctrl+D` (슬라이드 복제), `Cmd/Ctrl+1..4` (탭 전환), `Cmd/Ctrl+=/- /0` (확대/축소).
   - 프로젝트 파일 / 변경됨(dirty) 상태, 로캘, 대상 규격, 실행 취소 스택 깊이, 규정 준수 배지를 표시하는 하단 상태 표시줄.
   - 즉시 전환 가능한 **다크 / 라이트 테마** 스위처.
8. **Google Play Console 및 Apple App Store Connect용 MCP 서버 (`shipapp-mcp`)**
   - 순수 Rust 헤드리스 **Model Context Protocol (MCP)** stdio 서버(`rustls`, `ring` RS256, `p256` ES256 — OpenSSL 및 GUI 의존성 없음)로, `shipapp-mcp`와 `shipapp mcp` 두 가지 형태로 모두 패키징됩니다.
   - Google Play Android Publisher API v3(edit, 스토어 등록정보, 스크린샷/아이콘/그래픽 이미지 업로드, 트랙, AAB 번들, 리뷰), Apple App Store Connect API v1(앱, 버전, 현지화, MD5 검증이 포함된 3단계 스크린샷 업로드, 빌드, TestFlight 베타 그룹, 리뷰, 심사 제출), ShipApp 검증/내보내기/동기화 브리지를 아우르는 **36개 도구**, **3개 리소스**, **3개 프롬프트**를 제공합니다.
   - 안전한 기본값: 미커밋 edit(`commit=false`), 드라이런 에셋 동기화(`dry_run=true`), 초안 상태의 App Review 제출(`confirm_submit=false`), 시크릿 로깅 차단, 사전 서명된 Apple 업로드 URL로 Bearer 토큰 전달 차단. 전체 설정 방법과 클라이언트 구성은 **[docs/MCP.md](../MCP.md)**에서 확인할 수 있습니다.

## 2026 스토어 에셋 규격

| 플랫폼 | 대상 | 해상도 | 내보내기 형식 |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(필수)* | `1206 × 2622` | 24비트 RGB PNG / JPEG (알파 채널 없음) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24비트 RGB PNG / JPEG (알파 채널 없음) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24비트 RGB PNG / JPEG (알파 채널 없음) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24비트 RGB PNG / JPEG (알파 채널 없음) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24비트 RGB PNG / JPEG (알파 채널 없음) |
| Google Play | 휴대전화 세로 *(필수, 2–8장)* | `1080 × 1920` | 24비트 RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | 휴대전화 가로 | `1920 × 1080` | 24비트 RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | 태블릿 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24비트 RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | 그래픽 이미지 (Feature Graphic) | `1024 × 500` | 24비트 RGB PNG / JPEG (알파 채널 없음) |
| 스토어 아이콘 | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (알파 채널 없음) / RGBA8 (`<= 1024 KB`) |

## 시스템 요구 사항

- **Rust** 툴체인 (2024 에디션, `rustc 1.100`에서 테스트됨).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (C++를 사용한 데스크톱 개발).

## 사용법

### GPUI 데스크톱 스튜디오 실행
```bash
cargo run
```

### CI/CD용 헤드리스 CLI
```bash
# 데모 프로젝트 생성 (영어 en-US 기본값, 베트남어 VI 샘플 번역 포함)
cargo run -- init-demo ./demo.shipapp.json

# 2026 App Store & Google Play 규정 검증 (20개 UI 언어 코드 모두 지원)
cargo run -- validate ./demo.shipapp.json --lang en

# 전체 에셋 팩 내보내기 (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane 연동:
- **iOS (`deliver`)**: `screenshots_path`를 `<out>/fastlane/screenshots`로 설정합니다.
- **Android (`supply`)**: `metadata_path`를 `<out>/fastlane/metadata/android`로 설정합니다.

### MCP 서버 빠른 시작 (`shipapp-mcp`)
```bash
# 헤드리스 MCP 바이너리 빌드 (GUI 의존성 없음)
cargo build -p shipapp-mcp --release

# Google Play 및 App Store Connect 자격 증명 안전하게 검증 (시크릿 출력 없음)
./target/release/shipapp-mcp --check-auth

# stdio MCP 서버 실행 (독립 실행형 또는 메인 바이너리 통해 실행)
./target/release/shipapp-mcp
# 또는: cargo run -- mcp
```

전체 설정 안내, 환경 변수, Antigravity/Claude/Cursor/VS Code 구성 및 36개 도구 레퍼런스는 **[docs/MCP.md](../MCP.md)**에서 확인할 수 있습니다.

## 테스트

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & 릴리스)

두 개의 자동화 워크플로가 **4개 병렬 러너**에서 **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)**, **Linux (x64)** 빌드를 수행합니다:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: `main` 푸시, Pull Request, `workflow_dispatch`에서 실행됩니다.
  - `lint-and-test`: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked`, `cargo test -p shipapp-app --locked`를 실행합니다.
  - `build`: `macos-15-intel`(`lipo -archs` 기반 ARM64 + x86_64), `windows-latest`, `ubuntu-latest`에서 `shipapp`과 `shipapp-mcp` 릴리스 바이너리를 모두 컴파일하고, CLI 및 `--check-auth` 스모크 테스트를 실행한 뒤 `.sha256` 체크섬과 함께 아카이브를 업로드합니다.
  - `workflow_dispatch` 입력 `macos_runner`(`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`)를 지원합니다.
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: `v*` 태그(또는 `workflow_dispatch`)에서 실행되며, `shipapp` + `shipapp-mcp` 아카이브를 `SHA256SUMS.txt`와 함께 패키징하여 **GitHub Release**를 게시합니다:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## 워크스페이스 아키텍처

- `crates/shipapp-core`: 프로젝트 모델(`.shipapp.json`), 2026 스토어 규격, 20개 언어 UI i18n(영어 기본값), 32개 스토어 로캘, 100개 이상의 템플릿, CPU 렌더러(`tiny-skia` + `cosmic-text` + `resvg`), 규정 준수 검증기, 일괄 내보내기/ZIP.
- `crates/shipapp-mcp`: Google Play Android Publisher API v3, Apple App Store Connect API v1, ShipApp 에셋 동기화 브리지를 위한 헤드리스 MCP stdio 서버(`shipapp-mcp`, 순수 Rust `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: GPUI 데스크톱 스튜디오(`gpui-kit`) + CLI(`clap`, `shipapp mcp` 포함).
