# ShipApp 사용자 가이드

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · **한국어** · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.ko.md) · [AI 연동 레퍼런스](../AI.md) · [MCP 서버 레퍼런스](../MCP.md)

단계별 스크린샷과 함께하는 **ShipApp 사용자 가이드**에 오신 것을 환영합니다. ShipApp은 **GPUI 0.3 / GPUI Kit 1.2**로 구축된 크로스 플랫폼 Rust 데스크톱 스튜디오(헤드리스 CLI 및 **MCP 서버** 포함)로, **Apple App Store Connect** 및 **Google Play Console**(2026년 규격)용 에셋을 디자인, 검증, 번역 및 게시합니다.

## 목차

1. [시작하기 및 설치](#1-시작하기-및-설치)
2. [작업 공간 개요 및 키보드 단축키](#2-작업-공간-개요-및-키보드-단축키)
3. [App Store 및 Google Play 스크린샷 디자인](#3-app-store-및-google-play-스크린샷-디자인)
4. [100개 이상의 템플릿, 커스텀 디자인 및 드래그 앤 드롭 오버레이](#4-100개-이상의-템플릿-커스텀-디자인-및-드래그-앤-드롭-오버레이)
5. [스토어프론트 미리보기 — App Store 및 Google Play](#5-스토어프론트-미리보기--app-store-및-google-play)
6. [Google Play 그래픽 이미지 스튜디오 (`1024 × 500`)](#6-google-play-그래픽-이미지-스튜디오-1024--500)
7. [앱 아이콘 팩 생성기](#7-앱-아이콘-팩-생성기)
8. [현지화(32개 스토어 로캘), 규정 준수 검사 및 내보내기](#8-현지화32개-스토어-로캘-규정-준수-검사-및-내보내기)
9. [AI 스튜디오 — ASO/SEO 카피, 번역, 디자인 및 AI 배경](#9-ai-스튜디오--asoseo-카피-번역-디자인-및-ai-배경)
10. [헤드리스 CLI 및 CI/CD 자동화](#10-헤드리스-cli-및-cicd-자동화)
11. [MCP 서버(`shipapp-mcp`)를 활용한 자동 게시](#11-mcp-서버shipapp-mcp를-활용한-자동-게시)

---

## 1. 시작하기 및 설치

### 방법 A: 사전 빌드된 릴리스 다운로드
**GitHub Releases**에서 사용 중인 플랫폼용 아카이브를 다운로드하세요. 모든 아카이브에는 `shipapp` 스튜디오/CLI, 헤드리스 `shipapp-mcp` 서버, 그리고 `SHA256SUMS.txt`가 함께 포함되어 있습니다.
- **macOS (Apple Silicon 및 Intel)**: `shipapp-<version>-macos-arm64.tar.gz` 또는 `shipapp-<version>-macos-x64.tar.gz` (`ShipApp.app` 및 `shipapp-mcp` 포함).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` 및 `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` 및 `shipapp-mcp`).

### 방법 B: 소스에서 빌드
요구 사항: Rust 툴체인(edition 2024, `rustc 1.100`에서 테스트 완료).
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

### 첫 실행 및 프로젝트 파일
1. **스튜디오 UI 언어 전환**(20개 언어 지원, 기본값 **영어**): 우측 상단 헤더 바의 언어 배지(`EN`)를 클릭해 3열 언어 선택 팝오버를 엽니다. 선택한 언어는 앱을 다시 시작해도 자동으로 유지됩니다.
2. **다크 / 라이트 테마 전환**: 우측 상단 헤더 바의 해/달 아이콘을 클릭합니다.
3. **`.shipapp.json` 프로젝트 생성, 열기 및 저장**:
   - 헤더 바의 **새로 만들기 / 열기 / 저장** 아이콘을 클릭하거나 `Cmd/Ctrl+O`(열기), `Cmd/Ctrl+S`(저장), `Cmd/Ctrl+Shift+S`(다른 이름으로 저장) 단축키를 누릅니다.
   - CLI에서 현지화된 시작 프로젝트를 바로 생성할 수도 있습니다:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. 작업 공간 개요 및 키보드 단축키

<p align="center">
  <img src="../images/ko/studio-screenshots.png" alt="ShipApp 스튜디오 작업 공간 개요" width="100%" />
</p>

ShipApp 작업 공간은 다섯 개의 명확한 영역으로 구성됩니다.
1. **상단 헤더 바**: 앱 제목, **실행 취소 / 다시 실행** 버튼, 주요 탭(**스크린샷**, **배너**, **아이콘**, **내보내기**, **AI 스튜디오**), 활성 **콘텐츠 로캘** 팝오버(`en-US`), **새로 만들기 / 열기 / 저장** 버튼, **UI 언어** 선택기(`EN`), **테마** 전환, 빠른 **내보내기** 버튼.
2. **왼쪽 레일**: `슬라이드 (1–10)`(추가, 복제, 드래그 앤 드롭 순서 변경, 삭제)와 `템플릿 (100+)` 빠른 팔레트 사이를 전환합니다.
3. **중앙 스테이지**: 모드 전환기(`편집기 | App Store | Play | 100+ 템플릿`), 기기 대상 칩(`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`), 그리고 슬라이드 탐색·**확대/축소(`맞춤 / +/-`)**·드래그 핸들 토글·**이미지 선택…** 버튼을 담은 하단 플로팅 HUD가 있는 실시간 캔버스입니다.
4. **오른쪽 인스펙터**: 탭으로 구성된 상황별 컨트롤 패널입니다(스크린샷 탭에서는 `내용 | 디자인 | 레이어 | 기기`, 그래픽 이미지 탭에서는 `내용 | 디자인`).
5. **하단 상태 바**: 현재 프로젝트 파일과 저장되지 않은 변경 표시 점, 활성 로캘, 선택된 슬라이드, 대상 해상도, 실행 취소 단계 수, 실시간 규정 준수 요약(`통과 / 경고 / 오류`)을 표시합니다.

### 키보드 단축키

| 동작 | macOS | Windows / Linux |
| :--- | :--- | :--- |
| 실행 취소 / 다시 실행 | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| 저장 / 다른 이름으로 저장 | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| 프로젝트 열기 | `Cmd+O` | `Ctrl+O` |
| 에셋 팩 내보내기 | `Cmd+E` | `Ctrl+E` |
| 슬라이드 추가 / 복제 | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| 스튜디오 탭 전환 (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| 확대 / 축소 / 초기화 | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(텍스트 입력은 실행 취소/다시 실행 기록에 자동으로 병합되므로, `Cmd/Ctrl+Z`를 누르면 논리적 편집 단위로 자연스럽게 되돌아갑니다.)*

---

## 3. App Store 및 Google Play 스크린샷 디자인

1. **슬라이드 관리 (1–10장)**
   - **+ 슬라이드 추가**를 클릭하거나 `Cmd/Ctrl+N`을 눌러 새 슬라이드를 만듭니다.
   - 왼쪽 레일의 슬라이드 카드를 드래그해 순서를 변경하고, 카드 버튼으로 복제하거나 삭제할 수 있습니다.
   - Apple App Store는 디스플레이 크기당 **1–10장**의 스크린샷을 허용하며, Google Play는 기기 유형당 **2–8장**을 권장합니다.
2. **앱 스크린샷 가져오기**
   - **PNG / JPG / WebP** 스크린샷을 중앙 캔버스에 직접 드래그 앤 드롭하거나, 하단 HUD의 **이미지 선택…**을 클릭합니다.
   - 오른쪽 **`내용`** 탭에서 공용 기본 이미지는 **기본 스크린샷**을 사용하고, 현재 언어 전용 앱 스크린샷이 필요하면 **로캘별 재정의**를 지정합니다.
3. **현지화된 문구 및 타이포그래피 편집**
   - 상단 헤더의 지구본 드롭다운에서 활성 스토어 로캘(예: `en-US`, `vi`, `ja`)을 선택합니다.
   - **배지**, **헤드라인**(`Enter`로 수동 줄바꿈), **부제목**을 편집합니다.
   - **`자동 (다국어)`** 타이포그래피 선택을 권장합니다. ShipApp이 한중일(CJK), 태국어, 데바나가리, 그리스어, 키릴 문자, 아랍어, 히브리어용 기본 시스템 글꼴을 자동으로 선택합니다. 슬라이더로 **헤드라인 크기**를 조절할 수 있습니다.
4. **배경 꾸미기 (`디자인` 탭)**
   - `ColorSelect` 색상 선택기를 사용해 **단색**, **선형 그라데이션**(각도 슬라이더 포함), **메시 글로우** 스타일 간에 전환합니다.
   - **8가지 배경 패턴**(`없음`, `도트`, `스트라이프`, `링`, `오브`, `웨이브`, `분할`, `글로우 그리드`) 중 원하는 패턴을 적용합니다.
   - **모두 적용**을 클릭하면 현지화된 텍스트를 덮어쓰지 않고 모든 슬라이드에 동일한 스타일을 복사할 수 있습니다.
5. **레이아웃 및 기기 프레임 선택 (`기기` 탭)**
   - **8가지 레이아웃**(`상단 텍스트`, `하단 텍스트`, `중앙 정렬`, `왼쪽 기울기`, `오른쪽 기울기`, `왼쪽 분할`, `오른쪽 분할`, `히어로 피크`) 중 하나를 고릅니다.
   - 기기 프레임(**iPhone Dynamic Island**, **Android 펀치홀**, **iPad/태블릿**, **프레임 없음**)을 전환하고 크기, 그림자, X/Y 오프셋을 미세 조정합니다.
   - 하단 HUD에서 **드래그 핸들**을 켜면 자석식 중앙 스냅 가이드를 보며 캔버스에서 텍스트 블록과 기기 프레임을 직접 드래그할 수 있습니다.

---

## 4. 100개 이상의 템플릿, 커스텀 디자인 및 드래그 앤 드롭 오버레이

<p align="center">
  <img src="../images/ko/studio-templates.png" alt="ShipApp 100개 이상의 템플릿 갤러리 및 커스텀 디자인" width="100%" />
</p>

1. **내장 템플릿 100종 탐색 및 필터링**
   - 중앙 모드 바에서 **`100+ 템플릿`**을 클릭하거나 왼쪽 레일의 **`템플릿 (100+)`** 탭을 엽니다.
   - **10개 카테고리**(`핀테크`, `소셜`, `생산성`, `AI 및 기술`, `이커머스`, `건강`, `게임`, `교육`, `여행 및 음식`, `미니멀 및 럭셔리`)로 필터링합니다.
   - 검색어와 **전체 / 다크 / 라이트** 톤 버튼을 조합해 원하는 스타일을 빠르게 좁힐 수 있습니다.
2. **슬라이드에 템플릿 적용 또는 드래그**
   - **적용**을 클릭해 현재 슬라이드에 스타일을 입히거나, **전체**를 클릭해 텍스트는 그대로 유지한 채 전체 슬라이드 덱의 테마를 바꿉니다.
   - 템플릿 카드를 왼쪽 레일의 슬라이드 카드나 중앙 캔버스 편집기 위로 직접 드래그할 수도 있습니다.
3. **사용자 지정 템플릿 생성 및 저장**
   - 프리셋 바에 이름을 입력하고 **사용자 템플릿 저장**을 클릭하면 현재 슬라이드 디자인이 재사용 가능한 템플릿으로 저장됩니다(`.shipapp.json`과 `~/.config/shipapp/custom_templates.json` 양쪽에 저장됨).
   - 내장 템플릿의 커스터마이즈/복제 아이콘을 클릭하면 **사용자 지정** 템플릿으로 복사해 세부적으로 수정할 수 있습니다.
4. **드래그 앤 드롭 오버레이 요소 (`레이어` 탭)**
   - 오른쪽 인스펙터의 **`레이어`** 탭을 열어 **9가지 오버레이 요소**(`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, PNG/JPG/WebP/SVG를 지원하는 `ImageSticker`) 중 원하는 요소를 캔버스의 정확한 좌표로 추가하거나 드래그하세요.
   - 오버레이 텍스트, 색상, 너비, 투명도, 회전을 조정하고, 자석식 중앙 스냅 가이드로 캔버스에서 위치를 잡거나 삭제 버튼으로 제거합니다.

---

## 5. 스토어프론트 미리보기 — App Store 및 Google Play

<p align="center">
  <img src="../images/ko/studio-storefront.png" alt="App Store 및 Google Play 스토어프론트 미리보기 시뮬레이션" width="100%" />
</p>

1. 중앙 모드 바에서 **`App Store`** 또는 **`Play`**를 클릭하면 전체 스크린샷 캐러셀이 실제 스토어 등록 페이지에서 어떻게 보이는지 시뮬레이션할 수 있습니다.
2. 인접한 슬라이드 간의 시각적 리듬(배경색 대비, 헤드라인 길이 균형, 썸네일 크기에서의 가독성)을 확인합니다.
3. 시뮬레이션된 스토어프론트 갤러리에서 아무 스크린샷이나 클릭하면 해당 슬라이드 편집 화면으로 바로 이동합니다.
4. 상단 헤더 드롭다운에서 활성 스토어 로캘을 바꾸면 번역된 갤러리와 **RTL** 레이아웃(`ar`, `he`)을 나란히 비교해 볼 수 있습니다.

---

## 6. Google Play 그래픽 이미지 스튜디오 (`1024 × 500`)

<p align="center">
  <img src="../images/ko/studio-feature-graphic.png" alt="안전 영역 가이드가 표시된 Google Play 그래픽 이미지 스튜디오" width="100%" />
</p>

1. **`배너`** 탭(`Cmd/Ctrl+2`)을 엽니다.
2. **3가지 배너 레이아웃**(`왼쪽 텍스트 • 오른쪽 휴대폰`, `중앙 미니멀`, `왼쪽 휴대폰 • 오른쪽 텍스트`) 중 하나를 선택합니다.
3. 활성 스토어 로캘의 **배지**, **헤드라인**, **태그라인**을 편집합니다.
4. **앱 아이콘 표시** 및 **휴대폰 미리보기 표시**를 토글합니다. 기본적으로 휴대폰 미리보기는 슬라이드 1을 사용하며, 원하는 경우 별도의 스크린샷을 드롭하거나 선택할 수 있습니다.
5. **`디자인`** 탭으로 전환해 색상과 패턴을 직접 꾸미거나, 하단의 **슬라이드 1에서 색상 동기화**를 클릭해 스크린샷과 색상을 자동으로 맞춥니다.
6. 점선으로 된 **안전 영역 가이드**는 헤드라인과 아이콘이 Google Play 자르기 영역에 걸리지 않도록 도와줍니다. 이 가이드는 **미리보기 전용**이며 내보낸 파일에는 **절대** 포함되지 않습니다.

<p align="center">
  <img src="../images/ko/output-feature-graphic.png" alt="내보낸 Google Play 그래픽 이미지 1024x500" width="80%" />
</p>

---

## 7. 앱 아이콘 팩 생성기

<p align="center">
  <img src="../images/ko/studio-icon-pack.png" alt="앱 아이콘 팩 생성기 및 스토어 목업" width="100%" />
</p>

1. **`아이콘`** 탭(`Cmd/Ctrl+3`)을 엽니다.
2. 정사각형 원본 아이콘(**PNG / JPG / WebP / SVG**, `resvg` 지원)을 드롭하거나 찾아보기로 선택하거나, **앱 이름**과 색상을 맞춘 내장 모노그램 엠블럼을 그대로 사용합니다.
3. **5가지 마스크**(`iOS Squircle`, `App Store 원본`, `Google Play`, `Android 원형`, `Adaptive FG` 66% 안전 영역)에서 아이콘이 어떻게 보이는지 확인합니다.
4. **iOS 홈 화면**과 **Google Play 등록 정보** 목업에서 실제 배치 상태를 검토하고, **작은 크기 가독성 확인** 스트립(`96px`, `64px`, `48px`, `32px`)을 점검합니다.
5. 오른쪽에서 내보내기 옵션을 토글합니다:
   - **App Store용 알파 평탄화**: `icons/app_store/AppStore_1024x1024.png`를 불투명 24비트 RGB PNG로 내보내 App Store Connect 거절을 방지합니다.
   - **Xcode `AppIcon.appiconset` 내보내기**: 크기별 iOS 아이콘 18종과 `Contents.json`을 생성합니다.
   - **Android `res/mipmap-*` 내보내기**: `mdpi` → `xxxhdpi` 해상도별로 `ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`를 생성합니다.
   - 추가로 `icons/google_play/PlayStore_512x512.png`(32비트 RGBA PNG, `<= 1024 KB`)도 함께 내보냅니다.

---

## 8. 현지화(32개 스토어 로캘), 규정 준수 검사 및 내보내기

<p align="center">
  <img src="../images/ko/studio-export.png" alt="내보내기 대상, 32개 스토어 로캘 및 규정 준수 검사" width="100%" />
</p>

1. **`내보내기`** 탭(`Cmd/Ctrl+4`)을 엽니다.
2. **내보내기 대상 선택 (2026 규격)**:
   - **Apple App Store Connect**: iPhone `6.3"`(`1206×2622`, 필수 기본값), `6.9"`(`1320×2868`), `6.5"`(`1284×2778`), iPad `13"`(`2064×2752`), iPad `11"`(`1668×2388`).
   - **Google Play Console**: 휴대전화 세로(`1080×1920`, 필수), 휴대전화 가로(`1920×1080`), 태블릿 `7"`(`1200×1920`), 태블릿 `10"`(`1600×2560`).
   - **추천**을 클릭하면 클릭 한 번으로 2026 표준 기본값을 모두 활성화할 수 있습니다.
3. **최대 32개 스토어 로캘 추가 및 관리**:
   - **원클릭 지역 팩 5종**(`글로벌 상위 5개`, `미주`, `동남아시아`, `유럽`, `동아시아`) 중 하나를 클릭합니다.
   - 또는 **주요 App Store 및 Google Play 로캘 32종**(`RTL` 자동 정렬을 지원하는 `ar`, `he` 및 `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el`, 유럽/미주 로캘)에서 개별 칩을 선택합니다.
   - 각 행에는 슬라이드 헤드라인 작성률(예: `4/4`)과 매핑된 Apple/Google Fastlane 코드가 표시됩니다.
4. **스토어 규정 준수 검사 확인**:
   - **출시 준비 상태** 배너(`통과 / 경고 / 오류`)를 확인하고 `전체`, `이슈`, `통과` 필터로 걸러봅니다.
   - ShipApp은 슬라이드 수, 필수 기기 대상, 불투명 24비트 RGB 채널(알파 채널 거절 방지), Google Play 용량 제한, 그래픽 이미지 해상도, 누락된 원본 파일 경로를 검증합니다.
   - 수정 후에는 언제든지 **다시 검사**를 클릭해 재검증하세요.
5. **전체 에셋 내보내기**:
   - **전체 에셋 내보내기**를 클릭하거나 `Cmd/Ctrl+E`를 누르고 실시간 진행률 표시줄을 확인합니다.
   - ShipApp은 **`Standard`**(`app_store/`, `google_play/`, `icons/`), **`Fastlane`**(`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` 및 `store_listings`가 존재할 경우 SEO 텍스트 파일), **`validation_report.json`**, 그리고 선택 사항인 **`<app>_store_assets.zip`**을 모두 생성합니다.
   - **폴더 열기**를 클릭해 내보낸 파일을 바로 확인하세요.

<p align="center">
  <img src="../images/ko/output-screenshots.png" alt="ShipApp으로 내보낸 App Store iPhone 6.3 스크린샷 샘플" width="100%" />
</p>

---

## 9. AI 스튜디오 — ASO/SEO 카피, 번역, 디자인 및 AI 배경

<p align="center">
  <img src="../images/ko/studio-ai.png" alt="ShipApp AI 스튜디오 작업 공간" width="100%" />
</p>

**`AI 스튜디오`** 탭(`Cmd/Ctrl+5`)을 열어 원하는 AI 제공자를 연결하고 카피라이팅, 현지화, 디자인 선택, 배경 아트워크 생성을 자동화하세요. *(전체 환경 변수와 모델 세부 정보는 [AI 연동 레퍼런스](../AI.md)를 참고하세요.)*

### 1단계: 제공자 설정 (안전한 로컬 저장)
- **왼쪽 패널 → AI 제공자 설정**: `OpenAI`, `Gemini`, `Claude`, `Ollama`(로컬 실행, API 키 불필요) 또는 `사용자 지정(Custom)`(OpenRouter, Groq, vLLM 등 OpenAI 호환 엔드포인트)을 선택합니다.
- **API 키**, **기본 URL**, **모델**을 입력합니다.
- 텍스트 전용 제공자(`Claude`, `Ollama`)를 사용하면서 AI 이미지 생성도 원한다면 **이미지 제공자 재정의**를 `OpenAI` 또는 `Gemini`로 설정하세요.
- **설정 저장**을 클릭합니다. 자격 증명은 Unix에서 **`0600`** 권한을 적용해 `~/.config/shipapp/ai_config.json`에만 안전하게 저장됩니다. **API 키는 `.shipapp.json`에 절대 기록되지 않습니다.**
- **연결 테스트**를 클릭해 녹색 `READY` 배지를 확인합니다.

### 2단계: 앱 브리프 및 브랜드 톤 입력
- **어떤 앱인가요?** 입력란에 앱의 핵심 기능, 타깃 사용자, 주요 차별점을 설명합니다.
- **브랜드 톤** 칩 중 하나(`전문적`, `유쾌한`, `미니멀`, `대담한`)를 선택합니다.

### 3단계: 4가지 AI 워크플로 중 원하는 작업 실행
1. **ASO 카피라이터**: 활성 로캘의 모든 슬라이드와 그래픽 이미지의 배지·헤드라인·부제목을 다시 작성하고, SEO 스토어 등록 메타데이터(`store_listings[locale]`, 실시간 `Play /30 • Short /80 • iOS KW /100` 글자 수 제한 표시)를 저장합니다.
2. **원클릭 번역 및 SEO 팩**: 로캘 팩(`프로젝트`, `글로벌 상위 5개`, `미주`, `유럽`, `동아시아`, `동남아시아`, `전체 32개`)을 선택한 뒤 다음 중 하나를 클릭합니다:
   - **번역**: 기존 슬라이드, 그래픽 이미지, SEO 등록 정보를 번역합니다.
   - **전체 SEO 팩**(선택적으로 **AI 배경 포함** 토글 가능): 현지화된 네이티브 SEO 카피와 로캘별 문화권에 맞춘 AI 배경을 생성합니다.
3. **AI 디자인 디렉터**: ShipApp의 **내장 템플릿 100종** 중 가장 적합한 스타일을 선정해 통일감 있는 헥스 색상 팔레트와 슬라이드별 레이아웃을 구성하고, **단 한 번의 실행 취소 가능 단계**(`Cmd/Ctrl+Z`)로 적용합니다.
4. **AI 이미지 생성기**: `슬라이드 배경`, `배너 배경`, `앱 아이콘` 중 대상을 고르고 **`모든 로캘`** 또는 **`현재 로캘만 (<active_locale>)`**(`localized_background_images[locale]`)을 선택한 뒤, 배경 안에 텍스트가 들어가지 않도록 시각적 프롬프트를 입력하고 **생성 및 적용**을 클릭합니다. 되돌리려면 **배경 지우기**를 사용하세요.

생성된 모든 SEO 메타데이터, 디자인 선정 이유, 번역 요약은 **AI 출력 미리보기** 패널에 즉시 표시됩니다.

---

## 10. 헤드리스 CLI 및 CI/CD 자동화

스크립트나 CI/CD 파이프라인에서 `shipapp` CLI를 직접 실행할 수 있습니다:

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

`--layout both`(또는 `fastlane`) 옵션 사용 시 자동으로 생성되는 Fastlane 디렉터리:
- **iOS (`deliver`)**: `screenshots_path`를 `<out>/fastlane/screenshots`로 설정하세요.
- **Android (`supply`)**: `metadata_path`를 `<out>/fastlane/metadata/android`로 설정하세요.

---

## 11. MCP 서버(`shipapp-mcp`)를 활용한 자동 게시

ShipApp은 **45개 도구**, **4개 리소스**, **4개 프롬프트**를 갖춘 순수 Rust 헤드리스 **Model Context Protocol (MCP)** stdio 서버(`shipapp-mcp` 또는 `shipapp mcp`)를 제공해 AI 어시스턴트(Antigravity, Cursor, Claude Desktop, Claude Code, VS Code)를 **Google Play Console** 및 **Apple App Store Connect**에 직접 연결합니다.

### 빠른 검증
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### 안전한 게시 워크플로
1. Google Play 서비스 계정 JSON(`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`)과 Apple App Store Connect `.p8` 키(`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`)를 설정합니다.
2. MCP 클라이언트 설정에 `shipapp-mcp`를 추가합니다(정확한 JSON 스니펫은 [MCP 서버 레퍼런스](../MCP.md) 참고).
3. 항상 **드라이런을 먼저** 실행하세요(`dry_run=true`, 기본값). 생성된 제목, 키워드, 설명, 이미지 해상도, 예정된 API 호출을 검토합니다.
4. 준비가 완료되었을 때만 실제 업로드를 실행합니다(`dry_run=false` 또는 CLI `--live`). Google Play 편집본은 기본적으로 커밋되지 않은 상태로 유지되며(`commit_google_play=false` / `--commit-play` 생략), Apple App Review 제출 역시 사용자가 명시적으로 확인할 때까지 초안 상태(`confirm_submit=false`)로 유지됩니다.

---

### 관련 문서
- **[README](../i18n/README.ko.md)** — 프로젝트 개요, 2026 스토어 규격 표 및 CI/CD 배지.
- **[AI 연동 레퍼런스](../AI.md)** — AI 제공자 5종 전체, 환경 변수, `ai_config.json`(`0600`) 및 CLI 플래그.
- **[MCP 서버 레퍼런스](../MCP.md)** — 자격 증명 설정, IDE/에이전트 구성 및 45개 도구 전체 레퍼런스.
