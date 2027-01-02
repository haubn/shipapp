<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Estudio para App Store y Google Play en GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · **Español** · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Guía de usuario — Documentación ilustrada paso a paso](../guides/USER_GUIDE.es.md)**

**ShipApp** es un estudio de escritorio multiplataforma en Rust desarrollado con **GPUI 0.3 / GPUI Kit 1.2** (además de una CLI sin interfaz gráfica y un **servidor MCP**) que genera, valida y publica paquetes completos de recursos para **Apple App Store Connect** y **Google Play Console** (dimensiones de 2026).

<p align="center">
  <img src="../images/es/studio-screenshots.png" alt="ShipApp — Estudio de capturas de pantalla en GPUI" width="100%" />
</p>

## Interfaz del estudio

| Galería de más de 100 plantillas y diseños personalizados (arrastrar y soltar) | Vista previa de la tienda (App Store / Google Play) |
| :---: | :---: |
| ![Galería de más de 100 plantillas](../images/es/studio-templates.png) | ![Vista previa de la tienda](../images/es/studio-storefront.png) |

| Estudio de gráfico de funciones (`1024 × 500`) | Paquete de iconos de la app y maquetas reales |
| :---: | :---: |
| ![Estudio de gráfico de funciones](../images/es/studio-feature-graphic.png) | ![Paquete de iconos de la app](../images/es/studio-icon-pack.png) |

### Exportación, preparación para lanzamiento y 32 configuraciones regionales de tienda
<p align="center">
  <img src="../images/es/studio-export.png" alt="Exportación, preparación para lanzamiento y 32 configuraciones regionales de tienda" width="100%" />
</p>

## Recursos de muestra exportados directamente desde ShipApp

### Capturas de pantalla de App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/es/output-screenshots.png" alt="Capturas de pantalla de muestra para iPhone 6.3 de App Store exportadas por ShipApp" width="100%" />
</p>

### Gráfico de funciones de Google Play (`1024 × 500 px`, guías de zona segura ocultas automáticamente)
<p align="center">
  <img src="../images/es/output-feature-graphic.png" alt="Gráfico de funciones de Google Play 1024x500 exportado por ShipApp" width="80%" />
</p>

## Características principales

1. **Estudio de capturas de pantalla, más de 100 plantillas y lienzo de arrastrar y soltar**
   - Gestiona de 1 a 10 diapositivas: añadir, duplicar, **reordenar arrastrando y soltando** y eliminar; la barra lateral izquierda alterna entre `Slides | Presets (100+)`.
   - La barra central de modos alterna entre `Editor | App Store | Play | 100+ Presets` con controles flotantes de zoom (`Fit / +/-`) y selector para arrastrar el marco.
   - **100 plantillas integradas** repartidas en **10 categorías** (`Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food`, `Minimal & Luxury`) con búsqueda, filtros oscuro/claro y **8 patrones de fondo** (`None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split`, `Glow Grid`).
   - **Plantillas personalizadas**: guarda cualquier diapositiva como plantilla reutilizable o duplica cualquier ajuste preestablecido (persistido en `.shipapp.json` y `~/.config/shipapp/custom_templates.json`).
   - **Arrastrar y soltar al estilo Canva**: arrastra plantillas sobre el lienzo o sobre las tarjetas de diapositivas; arrastra **9 elementos superpuestos** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) desde la pestaña **`Layers`** directamente a las coordenadas exactas; mueve bloques de texto, marcos de dispositivo y elementos superpuestos con **guías magnéticas de centrado** y eliminación rápida.
   - **8 diseños esquemáticos** (`Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right`, `Hero Peek`) con modos iPhone Dynamic Island, Android con perforación en pantalla, iPad/Tableta y **sin marco (Frameless)**.
   - Fondos sólidos, de degradado lineal y con resplandor en malla mediante `ColorSelect`, además de importación de imágenes **PNG / JPG / WebP** arrastrando y soltando.
2. **Estudio de gráfico de funciones de Google Play (`1024 × 500`)**
   - 3 tarjetas visuales de diseño de banner, sincronización de colores en un clic desde la diapositiva 1, `Textarea` multilínea, `ColorSelect` e importación directa de capturas arrastrando y soltando.
   - Las guías de zona segura son **solo para vista previa** y se ocultan automáticamente durante la exportación.
3. **Generador de paquetes de iconos de la app**
   - Arrastra y suelta o examina archivos fuente PNG / JPG / WebP / **SVG** (`resvg`).
   - Vista previa instantánea con 5 máscaras (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **maquetas de pantalla de inicio de iOS y de Google Play Store**, y tira de legibilidad en tamaños pequeños.
   - Exportaciones:
     - `icons/app_store/AppStore_1024x1024.png` (PNG RGB de 24 bits, sin canal alfa)
     - `icons/google_play/PlayStore_512x512.png` (PNG RGBA de 32 bits, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` con `Contents.json` de Xcode (18 tamaños)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Multilingüe: 32 configuraciones regionales populares de tienda y renderizado multiescritura / RTL**
   - Compatible con **32 configuraciones regionales populares de App Store Connect y Google Play Console** (`en-US` por defecto, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) además de etiquetas BCP-47 personalizadas.
   - **5 paquetes regionales en un clic**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Textos iniciales por configuración regional, **mapeo de códigos de Fastlane para iOS/Play**, matriz de cobertura de diapositivas y capturas personalizadas por idioma/región.
   - Selección automática de fuentes del sistema para **CJK**, **tailandés**, **devanagari**, **griego**, **cirílico** y **vietnamita**, además de alineación **RTL** automática para **árabe** (`ar`) y **hebreo** (`he`).
5. **Validador automático de cumplimiento y preparación para lanzamiento**
   - Banner de preparación para lanzamiento con filtros `All / Error / Warn / Pass` y comprobaciones de cabecera binaria posteriores a la exportación (dimensiones, canales alfa RGB8/RGBA8, límites de bytes y rutas de imágenes fuente).
   - Genera `validation_report.json` junto a los recursos exportados.
6. **Exportación Standard / Fastlane (`deliver` y `supply`) / Ambos + ZIP**
   - Barra de progreso de exportación en tiempo real dentro de la pestaña Export.
   - Standard: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` y `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Archivo comprimido opcional `<app>_store_assets.zip`.
7. **Experiencia del estudio de escritorio: 20 idiomas de interfaz (inglés por defecto), deshacer/rehacer, atajos, barra de estado y temas**
   - **20 idiomas para la interfaz del estudio** (**inglés** por defecto) mediante un panel emergente de 3 columnas en la cabecera, con actualización en vivo de textos de marcador y persistencia: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Historial acotado de **deshacer / rehacer** con agrupación al escribir (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Atajos de teclado: `Cmd/Ctrl+S` (Guardar), `Cmd/Ctrl+Shift+S` (Guardar como), `Cmd/Ctrl+O` (Abrir), `Cmd/Ctrl+E` (Exportar), `Cmd/Ctrl+N` (Nueva diapositiva), `Cmd/Ctrl+D` (Duplicar diapositiva), `Cmd/Ctrl+1..4` (Pestañas), `Cmd/Ctrl+=/- /0` (Zoom).
   - Barra de estado inferior que muestra el archivo del proyecto / estado con cambios sin guardar, la configuración regional, la especificación de destino, la profundidad del historial de deshacer y la insignia de cumplimiento.
   - Selector instantáneo de **tema oscuro / claro**.
8. **Servidor MCP para Google Play Console y Apple App Store Connect (`shipapp-mcp`)**
   - Servidor stdio **Model Context Protocol (MCP)** sin interfaz gráfica escrito íntegramente en Rust (`rustls`, `ring` RS256, `p256` ES256 — sin dependencias de OpenSSL ni GUI), empaquetado tanto como `shipapp-mcp` como `shipapp mcp`.
   - Expone **36 herramientas**, **3 recursos** y **3 prompts** que cubren Google Play Android Publisher API v3 (ediciones, fichas de tienda, subida de capturas/iconos/gráfico de funciones, pistas de lanzamiento, paquetes AAB y reseñas), Apple App Store Connect API v1 (apps, versiones, localizaciones, subidas de capturas en 3 pasos con verificación MD5, compilaciones, grupos beta de TestFlight, reseñas y envíos a revisión), además de puentes de validación, exportación y sincronización de ShipApp.
   - Valores predeterminados seguros: ediciones sin confirmar (`commit=false`), sincronización de recursos en modo de prueba (`dry_run=true`), envíos de borrador a App Review (`confirm_submit=false`), cero registro de secretos y cero reenvío de tokens Bearer a URLs prefirmadas de subida de Apple. Consulta **[docs/MCP.md](../MCP.md)** para la configuración completa y ejemplos para clientes.

## Especificaciones de recursos de tienda (2026)

| Plataforma | Destino | Dimensiones | Formato de exportación |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(obligatorio)* | `1206 × 2622` | PNG / JPEG RGB de 24 bits (sin canal alfa) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG / JPEG RGB de 24 bits (sin canal alfa) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG / JPEG RGB de 24 bits (sin canal alfa) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG / JPEG RGB de 24 bits (sin canal alfa) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG / JPEG RGB de 24 bits (sin canal alfa) |
| Google Play | Teléfono vertical *(obligatorio 2–8 imágenes)* | `1080 × 1920` | PNG / JPEG RGB de 24 bits (`<= 8 MB`) |
| Google Play | Teléfono horizontal | `1920 × 1080` | PNG / JPEG RGB de 24 bits (`<= 8 MB`) |
| Google Play | Tableta 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG / JPEG RGB de 24 bits (`<= 8 MB`) |
| Google Play | Gráfico de funciones | `1024 × 500` | PNG / JPEG RGB de 24 bits (sin canal alfa) |
| Iconos de tienda | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (sin canal alfa) / RGBA8 (`<= 1024 KB`) |

## Requisitos del sistema

- Cadena de herramientas de **Rust** (edición 2024, probado con `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Desarrollo para el escritorio con C++).

## Uso

### Iniciar el estudio de escritorio GPUI
```bash
cargo run
```

### CLI sin interfaz gráfica para CI/CD
```bash
# Generar un proyecto de demostración (inglés en-US por defecto, con traducción de muestra en VI)
cargo run -- init-demo ./demo.shipapp.json

# Validar frente a las reglas de App Store y Google Play de 2026 (compatible con los 20 códigos de idioma de la interfaz)
cargo run -- validate ./demo.shipapp.json --lang en

# Exportar el paquete completo de recursos (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Integración con Fastlane:
- **iOS (`deliver`)**: define `screenshots_path` como `<out>/fastlane/screenshots`.
- **Android (`supply`)**: define `metadata_path` como `<out>/fastlane/metadata/android`.

### Inicio rápido del servidor MCP (`shipapp-mcp`)
```bash
# Compilar el binario MCP sin interfaz gráfica (sin dependencias de GUI)
cargo build -p shipapp-mcp --release

# Validar de forma segura las credenciales de Google Play y App Store Connect (sin imprimir secretos)
./target/release/shipapp-mcp --check-auth

# Ejecutar el servidor MCP por stdio (de forma independiente o mediante el binario principal)
./target/release/shipapp-mcp
# o: cargo run -- mcp
```

Las instrucciones completas de configuración, variables de entorno, configuraciones para Antigravity/Claude/Cursor/VS Code y la referencia de las 36 herramientas están en **[docs/MCP.md](../MCP.md)**.

## Pruebas

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI y lanzamientos)

Dos flujos de trabajo automatizados compilan para **macOS (ARM64 e Intel)**, **Windows (x64 & ARM64)** y **Linux (x64)** en **4 runners en paralelo**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: se ejecuta en pushes a `main`, Pull Requests y `workflow_dispatch`.
  - `lint-and-test`: ejecuta `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` y `cargo test -p shipapp-app --locked`.
  - `build`: compila binarios de lanzamiento para `shipapp` y `shipapp-mcp` en `macos-15-intel` (ARM64 + x86_64 con `lipo -archs`), `windows-latest` y `ubuntu-latest`, ejecuta pruebas rápidas de CLI + `--check-auth` y sube los archivos comprimidos con sumas de verificación `.sha256`.
  - Admite el parámetro `macos_runner` de `workflow_dispatch` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: se ejecuta en etiquetas `v*` (o `workflow_dispatch`), empaqueta los archivos comprimidos de `shipapp` + `shipapp-mcp` con `SHA256SUMS.txt` y publica una **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Arquitectura del espacio de trabajo

- `crates/shipapp-core`: modelo de proyecto (`.shipapp.json`), especificaciones de tienda de 2026, internacionalización de interfaz en 20 idiomas (inglés por defecto), 32 configuraciones regionales de tienda, más de 100 plantillas, renderizador en CPU (`tiny-skia` + `cosmic-text` + `resvg`), validador de cumplimiento y exportador por lotes/ZIP.
- `crates/shipapp-mcp`: servidor MCP stdio sin interfaz gráfica (`shipapp-mcp`) para Google Play Android Publisher API v3, Apple App Store Connect API v1 y puentes de sincronización de recursos de ShipApp (Rust puro con `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: estudio de escritorio en GPUI (`gpui-kit`) + CLI (`clap`, incluido `shipapp mcp`).
