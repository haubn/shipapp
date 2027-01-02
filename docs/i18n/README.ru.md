<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — студия для App Store и Google Play на GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · **Русский** · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Руководство пользователя — Иллюстрированная пошаговая инструкция](../guides/USER_GUIDE.ru.md)**

**ShipApp** — кроссплатформенная настольная студия на Rust, построенная на **GPUI 0.3 / GPUI Kit 1.2** (а также headless CLI и **MCP-сервер**), которая генерирует, проверяет и публикует полные наборы графических материалов для **Apple App Store Connect** и **Google Play Console** (требования 2026 года).

<p align="center">
  <img src="../images/ru/studio-screenshots.png" alt="ShipApp — студия скриншотов на GPUI" width="100%" />
</p>

## Интерфейс студии

| Галерея из 100+ шаблонов и собственные дизайны (Drag & Drop) | Предпросмотр страницы в магазине (App Store / Google Play) |
| :---: | :---: |
| ![Галерея из 100+ шаблонов](../images/ru/studio-templates.png) | ![Предпросмотр страницы в магазине](../images/ru/studio-storefront.png) |

| Студия баннера Feature Graphic (`1024 × 500`) | Набор иконок приложения и реалистичные мокапы |
| :---: | :---: |
| ![Студия Feature Graphic](../images/ru/studio-feature-graphic.png) | ![Набор иконок приложения](../images/ru/studio-icon-pack.png) |

### Экспорт, готовность к релизу и 32 локали магазинов
<p align="center">
  <img src="../images/ru/studio-export.png" alt="Экспорт, готовность к релизу и 32 локали магазинов" width="100%" />
</p>

## Примеры материалов, экспортированных напрямую из ShipApp

### Скриншоты для App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/ru/output-screenshots.png" alt="Примеры скриншотов App Store для iPhone 6.3, экспортированных из ShipApp" width="100%" />
</p>

### Google Play Feature Graphic (`1024 × 500 px`, направляющие безопасной зоны автоматически скрыты)
<p align="center">
  <img src="../images/ru/output-feature-graphic.png" alt="Баннер Google Play Feature Graphic 1024x500, экспортированный из ShipApp" width="80%" />
</p>

## Ключевые возможности

1. **Студия скриншотов, 100+ шаблонов и холст с Drag-and-Drop**
   - Управление 1–10 слайдами: добавление, дублирование, **переупорядочивание перетаскиванием** и удаление; левая боковая панель переключается между `Slides | Presets (100+)`.
   - Центральная панель режимов переключается между `Editor | App Store | Play | 100+ Presets` с плавающим HUD масштаба (`Fit / +/-`) и переключателем перетаскивания рамок.
   - **100 встроенных шаблонов** в **10 категориях** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) с поиском, фильтрами тёмных/светлых тем и **8 фоновыми узорами** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Пользовательские шаблоны**: сохраняйте любой слайд как переиспользуемый шаблон или дублируйте любой пресет (сохраняются в `.shipapp.json` и `~/.config/shipapp/custom_templates.json`).
   - **Drag & Drop в стиле Canva**: перетаскивайте шаблоны на холст или карточки слайдов; перетаскивайте **9 элементов оверлея** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) из вкладки **`Layers`** прямо в точные координаты; перемещайте текстовые блоки, рамки устройств и оверлеи с **магнитной привязкой к центру** и быстрым удалением.
   - **8 схематичных макетов** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) с режимами iPhone Dynamic Island, Android punch-hole, iPad/Tablet и **Frameless** (без рамки).
   - Однотонный фон, линейный градиент и Mesh Glow с `ColorSelect`, а также импорт изображений **PNG / JPG / WebP** перетаскиванием.
2. **Студия баннера Google Play Feature Graphic (`1024 × 500`)**
   - 3 визуальные карточки макетов баннера, синхронизация цветов со слайдом 1 в один клик, многострочное поле `Textarea`, `ColorSelect` и прямой импорт скриншотов перетаскиванием.
   - Направляющие безопасной зоны (Safe-Zone Guides) отображаются **только в предпросмотре** и автоматически скрываются при экспорте.
3. **Генератор набора иконок приложения**
   - Перетащите или выберите исходное изображение PNG / JPG / WebP / **SVG** (`resvg`).
   - Мгновенный предпросмотр в 5 масках (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **мокапы главного экрана iOS и Google Play Store**, а также лента проверки читаемости в малых размерах.
   - Экспортируемые файлы:
     - `icons/app_store/AppStore_1024x1024.png` (24-битный RGB PNG, без альфа-канала)
     - `icons/google_play/PlayStore_512x512.png` (32-битный RGBA PNG, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` с Xcode `Contents.json` (18 размеров)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Мультиязычность: 32 популярные локали магазинов, разные письменности и RTL**
   - Поддерживает **32 популярные локали App Store Connect и Google Play Console** (`en-US` по умолчанию, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) и пользовательские теги BCP-47.
   - **5 региональных наборов в один клик**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Стартовые тексты для каждой локали, **сопоставление кодов Fastlane для iOS/Play**, матрица покрытия слайдов и переопределение скриншотов для отдельных локалей.
   - Автоматический выбор системных шрифтов для **CJK**, **тайского**, **деванагари**, **греческого**, **кириллицы**, **вьетнамского**, а также автоматическое выравнивание **RTL** для **арабского** (`ar`) и **иврита** (`he`).
5. **Автоматический валидатор соответствия и готовность к релизу**
   - Баннер готовности к релизу (Launch Readiness) с фильтрами `All / Error / Warn / Pass` и проверкой бинарных заголовков после экспорта (размеры, альфа-каналы RGB8/RGBA8, ограничения объёма файлов, пути к исходным изображениям).
   - Записывает `validation_report.json` рядом с экспортированными материалами.
6. **Экспорт: Standard / Fastlane (`deliver` и `supply`) / Both + ZIP**
   - Индикатор прогресса экспорта в реальном времени во вкладке Export.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` и `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Опциональный архив `<app>_store_assets.zip`.
7. **UX настольной студии: 20 языков интерфейса (по умолчанию английский), Undo/Redo, горячие клавиши, строка состояния и темы**
   - **20 языков интерфейса студии** (по умолчанию **английский**) во всплывающем 3-колоночном меню в заголовке с мгновенным обновлением плейсхолдеров и сохранением выбора: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Ограниченная история **Undo / Redo** с группировкой при вводе текста (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Горячие клавиши: `Cmd/Ctrl+S` (сохранить), `Cmd/Ctrl+Shift+S` (сохранить как), `Cmd/Ctrl+O` (открыть), `Cmd/Ctrl+E` (экспорт), `Cmd/Ctrl+N` (новый слайд), `Cmd/Ctrl+D` (дублировать слайд), `Cmd/Ctrl+1..4` (вкладки), `Cmd/Ctrl+=/- /0` (масштаб).
   - Нижняя строка состояния с файлом проекта / индикатором несохранённых изменений, локалью, целевой спецификацией, глубиной отмены и значком соответствия.
   - Мгновенное переключение **тёмной / светлой темы**.
8. **MCP-сервер для Google Play Console и Apple App Store Connect (`shipapp-mcp`)**
   - Headless stdio-сервер **Model Context Protocol (MCP)** на чистом Rust (`rustls`, `ring` RS256, `p256` ES256 — без OpenSSL и GUI-зависимостей), поставляется как `shipapp-mcp` и `shipapp mcp`.
   - Предоставляет **36 инструментов**, **3 ресурса** и **3 промпта**, охватывающих Google Play Android Publisher API v3 (редактирования, описания страниц, загрузка скриншотов/иконок/Feature Graphic, треки, AAB-бандлы, отзывы), Apple App Store Connect API v1 (приложения, версии, локализации, 3-этапная загрузка скриншотов с проверкой MD5, сборки, бета-группы TestFlight, отзывы, отправка на проверку) и мосты валидации/экспорта/синхронизации ShipApp.
   - Безопасные настройки по умолчанию: неподтверждённые редактирования (`commit=false`), пробная синхронизация ресурсов (`dry_run=true`), черновики заявок на App Review (`confirm_submit=false`), отсутствие логирования секретов и отсутствие передачи Bearer-токена на предварительно подписанные URL загрузки Apple. Полная настройка и конфигурации клиентов приведены в **[docs/MCP.md](../MCP.md)**.

## Спецификации материалов магазинов (2026)

| Платформа | Цель | Размеры | Формат экспорта |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(обязательно)* | `1206 × 2622` | 24-битный RGB PNG / JPEG (без альфа-канала) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-битный RGB PNG / JPEG (без альфа-канала) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-битный RGB PNG / JPEG (без альфа-канала) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-битный RGB PNG / JPEG (без альфа-канала) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-битный RGB PNG / JPEG (без альфа-канала) |
| Google Play | Телефон, портрет *(обязательно 2–8 изображений)* | `1080 × 1920` | 24-битный RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Телефон, альбом | `1920 × 1080` | 24-битный RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Планшет 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-битный RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Feature Graphic | `1024 × 500` | 24-битный RGB PNG / JPEG (без альфа-канала) |
| Иконки магазинов | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (без альфа-канала) / RGBA8 (`<= 1024 KB`) |

## Системные требования

- Инструментарий **Rust** (edition 2024, протестировано с `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (разработка классических приложений на C++).

## Использование

### Запуск настольной студии на GPUI
```bash
cargo run
```

### Headless CLI для CI/CD
```bash
# Создать демо-проект (по умолчанию английский en-US с примером перевода на VI)
cargo run -- init-demo ./demo.shipapp.json

# Проверить соответствие правилам App Store и Google Play 2026 (поддерживаются все 20 кодов языков интерфейса)
cargo run -- validate ./demo.shipapp.json --lang en

# Экспортировать полный набор материалов (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Интеграция с Fastlane:
- **iOS (`deliver`)**: задайте `screenshots_path` равным `<out>/fastlane/screenshots`.
- **Android (`supply`)**: задайте `metadata_path` равным `<out>/fastlane/metadata/android`.

### Быстрый старт MCP-сервера (`shipapp-mcp`)
```bash
# Собрать headless-бинарник MCP (без GUI-зависимостей)
cargo build -p shipapp-mcp --release

# Безопасно проверить учётные данные Google Play и App Store Connect (без вывода секретов)
./target/release/shipapp-mcp --check-auth

# Запустить stdio MCP-сервер (отдельно или через основной бинарник)
./target/release/shipapp-mcp
# или: cargo run -- mcp
```

Полные инструкции по настройке, переменные окружения, конфигурации для Antigravity/Claude/Cursor/VS Code и справочник по 36 инструментам находятся в **[docs/MCP.md](../MCP.md)**.

## Тестирование

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI и релизы)

Два автоматизированных workflow собирают **macOS (ARM64 и Intel)**, **Windows (x64 & ARM64)** и **Linux (x64)** на **4 параллельных раннерах**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: запускается при push в `main`, Pull Request и `workflow_dispatch`.
  - `lint-and-test`: выполняет `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` и `cargo test -p shipapp-app --locked`.
  - `build`: компилирует релизные бинарники для `shipapp` и `shipapp-mcp` на `macos-15-intel` (ARM64 + x86_64 с `lipo -archs`), `windows-latest` и `ubuntu-latest`, запускает smoke-тесты CLI и `--check-auth`, а также загружает архивы с контрольными суммами `.sha256`.
  - Поддерживает входной параметр `workflow_dispatch` `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: запускается по тегам `v*` (или через `workflow_dispatch`), упаковывает архивы `shipapp` + `shipapp-mcp` вместе с `SHA256SUMS.txt` и публикует **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Архитектура workspace

- `crates/shipapp-core`: модель проекта (`.shipapp.json`), спецификации магазинов 2026 года, локализация интерфейса на 20 языков (английский по умолчанию), 32 локали магазинов, 100+ шаблонов, CPU-рендерер (`tiny-skia` + `cosmic-text` + `resvg`), валидатор соответствия и пакетный экспортер/ZIP.
- `crates/shipapp-mcp`: headless stdio MCP-сервер (`shipapp-mcp`) для Google Play Android Publisher API v3, Apple App Store Connect API v1 и мостов синхронизации ресурсов ShipApp (чистый Rust: `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: настольная студия на GPUI (`gpui-kit`) + CLI (`clap`, включая `shipapp mcp`).
