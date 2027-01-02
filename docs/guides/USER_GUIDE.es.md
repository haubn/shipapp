# Guía de usuario de ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · **Español** · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.es.md) · [Referencia de integración de IA](../AI.md) · [Referencia del servidor MCP](../MCP.md)

Te damos la bienvenida a la **Guía de usuario de ShipApp**, ilustrada paso a paso. ShipApp es un estudio de escritorio multiplataforma en Rust desarrollado con **GPUI 0.3 / GPUI Kit 1.2** (además de una CLI sin interfaz gráfica y un **servidor MCP**) para diseñar, validar, traducir y publicar recursos de **Apple App Store Connect** y **Google Play Console** (especificaciones de 2026).

## Índice

1. [Primeros pasos e instalación](#1-primeros-pasos-e-instalación)
2. [Vista general del espacio de trabajo y atajos de teclado](#2-vista-general-del-espacio-de-trabajo-y-atajos-de-teclado)
3. [Diseño de capturas de pantalla para App Store y Google Play](#3-diseño-de-capturas-de-pantalla-para-app-store-y-google-play)
4. [Más de 100 plantillas, diseños personalizados y superposiciones con arrastrar y soltar](#4-más-de-100-plantillas-diseños-personalizados-y-superposiciones-con-arrastrar-y-soltar)
5. [Vista previa de la tienda — App Store y Google Play](#5-vista-previa-de-la-tienda--app-store-y-google-play)
6. [Estudio de gráfico de funciones de Google Play (`1024 × 500`)](#6-estudio-de-gráfico-de-funciones-de-google-play-1024--500)
7. [Generador de paquetes de iconos de la app](#7-generador-de-paquetes-de-iconos-de-la-app)
8. [Localización (32 configuraciones regionales de tienda), comprobaciones de cumplimiento y exportación](#8-localización-32-configuraciones-regionales-de-tienda-comprobaciones-de-cumplimiento-y-exportación)
9. [Estudio IA — Textos ASO/SEO, traducción, diseño y fondos con IA](#9-estudio-ia--textos-asoseo-traducción-diseño-y-fondos-con-ia)
10. [CLI sin interfaz gráfica y automatización CI/CD](#10-cli-sin-interfaz-gráfica-y-automatización-cicd)
11. [Publicación automática con el servidor MCP (`shipapp-mcp`)](#11-publicación-automática-con-el-servidor-mcp-shipapp-mcp)

---

## 1. Primeros pasos e instalación

### Opción A: Descargar versiones precompiladas
Descarga el archivo comprimido para tu plataforma desde **GitHub Releases** (todos incluyen el estudio/CLI `shipapp`, el servidor `shipapp-mcp` sin interfaz gráfica y `SHA256SUMS.txt`):
- **macOS (Apple Silicon e Intel)**: `shipapp-<version>-macos-arm64.tar.gz` o `shipapp-<version>-macos-x64.tar.gz` (contiene `ShipApp.app` y `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` y `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` y `shipapp-mcp`).

### Opción B: Compilar desde el código fuente
Requisitos: toolchain de Rust (edición 2024, probado con `rustc 1.100`).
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

### Primer inicio y archivos de proyecto
1. **Cambiar el idioma de la interfaz del estudio** (20 idiomas, **inglés** por defecto): haz clic en la insignia de idioma (`EN`) en la esquina superior derecha de la barra de encabezado para abrir el selector desplegable de 3 columnas. Tu elección se guarda automáticamente entre reinicios.
2. **Alternar tema oscuro / claro**: haz clic en el icono de sol/luna en la esquina superior derecha de la barra de encabezado.
3. **Crear, abrir o guardar un proyecto `.shipapp.json`**:
   - Usa los iconos **Nuevo / Abrir / Guardar** en la barra de encabezado o pulsa `Cmd/Ctrl+O` (Abrir), `Cmd/Ctrl+S` (Guardar) y `Cmd/Ctrl+Shift+S` (Guardar como).
   - También puedes crear un proyecto inicial localizado directamente desde la CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Vista general del espacio de trabajo y atajos de teclado

<p align="center">
  <img src="../images/es/studio-screenshots.png" alt="Vista general del espacio de trabajo de ShipApp Studio" width="100%" />
</p>

El espacio de trabajo de ShipApp está organizado en cinco áreas claras:
1. **Barra de encabezado superior**: título de la app, botones **Deshacer / Rehacer**, pestañas principales (**Capturas**, **Banner**, **Icono**, **Exportar**, **Estudio IA**), selector de **configuración regional de contenido** activa (`en-US`), botones **Nuevo / Abrir / Guardar**, selector de **idioma de interfaz** (`EN`), cambio de **tema** y botón rápido **Exportar**.
2. **Panel izquierdo**: alterna entre `Diapositivas (1–10)` (añadir, duplicar, reordenar mediante arrastrar y soltar, eliminar) y la paleta rápida `Plantillas (100+)`.
3. **Escenario central**: lienzo en vivo con selector de modo (`Editor | App Store | Play | 100+ plantillas`), chips de dispositivo de destino (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) y un HUD inferior flotante para navegar entre diapositivas, ajustar el **zoom (`Ajustar / +/-`)**, activar o desactivar controladores de arrastre y pulsar **Elegir imagen…**.
4. **Inspector derecho**: controles contextuales organizados en pestañas (`Texto | Diseño | Capas | Equipo` en Capturas; `Texto | Diseño` en Gráfico de funciones).
5. **Barra de estado inferior**: muestra el archivo de proyecto actual y el punto de cambios sin guardar, la configuración regional activa, la diapositiva seleccionada, las dimensiones de destino, el historial de deshacer y el resumen de cumplimiento en vivo (`Correcto / Advertencia / Error`).

### Atajos de teclado

| Acción | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Deshacer / Rehacer | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Guardar / Guardar como | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Abrir proyecto | `Cmd+O` | `Ctrl+O` |
| Exportar paquete de recursos | `Cmd+E` | `Ctrl+E` |
| Añadir / duplicar diapositiva | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Cambiar pestañas del estudio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Acercar / alejar / restablecer | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(La escritura de texto se agrupa automáticamente en Deshacer/Rehacer para que pulsar `Cmd/Ctrl+Z` revierta cambios lógicos con fluidez.)*

---

## 3. Diseño de capturas de pantalla para App Store y Google Play

1. **Gestionar diapositivas (1–10)**
   - Haz clic en **+ Añadir diapositiva** (o pulsa `Cmd/Ctrl+N`) para crear una diapositiva.
   - Arrastra cualquier tarjeta de diapositiva en el panel izquierdo para reordenarla; usa los botones de la tarjeta para duplicarla o eliminarla.
   - Apple App Store acepta entre **1 y 10** capturas por tamaño de pantalla; Google Play recomienda entre **2 y 8** capturas por tipo de dispositivo.
2. **Importar capturas de la app**
   - Arrastra y suelta una captura **PNG / JPG / WebP** directamente sobre el lienzo central, o haz clic en **Elegir imagen…** en el HUD inferior.
   - En la pestaña **`Texto`** de la derecha, usa **Captura base** para la imagen predeterminada compartida o **Anulación por idioma** para asignar una captura localizada distinta al idioma activo.
3. **Editar textos localizados y tipografía**
   - Elige la configuración regional de tienda activa en el menú desplegable del globo en el encabezado (p. ej., `en-US`, `vi`, `ja`).
   - Edita **Insignia**, **Titular** (pulsa `Enter` para saltos de línea manuales) y **Subtítulo**.
   - Selecciona la tipografía **`Auto (Multilingüe)`** (recomendada) para que ShipApp elija automáticamente fuentes nativas del sistema para CJK, tailandés, devanagari, griego, cirílico, árabe y hebreo. Ajusta el **Tamaño del titular** con el deslizador.
4. **Personalizar fondos (pestaña `Diseño`)**
   - Cambia entre **Sólido**, **Degradado lineal** (con deslizador de ángulo) y **Resplandor de malla** usando los selectores `ColorSelect`.
   - Aplica cualquiera de los **8 patrones de fondo**: `Ninguno`, `Puntos`, `Franjas`, `Anillos`, `Orbes`, `Onda`, `División` y `Cuadrícula luminosa`.
   - Haz clic en **Aplicar a todo** para copiar el estilo a todas las diapositivas sin sobrescribir los textos localizados.
5. **Elegir diseño y marco de dispositivo (pestaña `Equipo`)**
   - Escoge entre **8 diseños**: `Texto arriba`, `Texto abajo`, `Centrado`, `Inclinado izquierda`, `Inclinado derecha`, `División izquierda`, `División derecha` y `Vista hero`.
   - Cambia el marco del dispositivo (**iPhone Dynamic Island**, **Android con cámara perforada**, **iPad/tableta** o **Sin marco**) y ajusta con precisión la escala, la sombra y los desplazamientos X/Y.
   - También puedes activar los **controladores de arrastre** en el HUD inferior y mover bloques de texto o marcos de dispositivo directamente sobre el lienzo con guías magnéticas de centrado.

---

## 4. Más de 100 plantillas, diseños personalizados y superposiciones con arrastrar y soltar

<p align="center">
  <img src="../images/es/studio-templates.png" alt="Galería de más de 100 plantillas y diseños personalizados de ShipApp" width="100%" />
</p>

1. **Explorar y filtrar 100 plantillas integradas**
   - Haz clic en **`100+ plantillas`** en la barra de modo central (o en la pestaña **`Plantillas (100+)`** del panel izquierdo).
   - Filtra por **10 categorías**: `Fintech`, `Social`, `Productividad`, `IA y tecnología`, `Comercio electrónico`, `Salud`, `Juegos`, `Educación`, `Viajes y comida` y `Minimalismo y lujo`.
   - Combina palabras clave de búsqueda con los filtros de tono **Todas / Oscuro / Claro** para localizar estilos rápidamente.
2. **Aplicar o arrastrar plantillas a las diapositivas**
   - Haz clic en **Aplicar** para dar estilo a la diapositiva actual, o en **Todo** para aplicar el tema a todo el conjunto conservando tus textos intactos.
   - Arrastra cualquier tarjeta de plantilla directamente sobre una tarjeta del panel izquierdo o sobre el lienzo del editor.
3. **Crear y guardar plantillas personalizadas**
   - Escribe un nombre en la barra de plantillas y haz clic en **Guardar plantilla** para almacenar el diseño de tu diapositiva actual como plantilla reutilizable (se guarda tanto en `.shipapp.json` como en `~/.config/shipapp/custom_templates.json`).
   - Haz clic en el icono de personalizar/duplicar de cualquier plantilla integrada para copiarla a **Personalizadas** y seguir ajustándola.
4. **Elementos superpuestos con arrastrar y soltar (pestaña `Capas`)**
   - Abre la pestaña **`Capas`** en el inspector derecho para añadir o arrastrar cualquiera de los **9 elementos superpuestos** a coordenadas exactas del lienzo: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` e `ImageSticker` (PNG/JPG/WebP/SVG).
   - Ajusta el texto, los colores, el ancho, la opacidad y la rotación de cada capa; arrástralas en el lienzo con guías magnéticas de centrado o pulsa eliminar para quitarlas.

---

## 5. Vista previa de la tienda — App Store y Google Play

<p align="center">
  <img src="../images/es/studio-storefront.png" alt="Vista previa simulada de las tiendas App Store y Google Play" width="100%" />
</p>

1. Haz clic en **`App Store`** o **`Play`** en la barra de modo central para simular cómo se verá tu carrusel completo de capturas en una ficha de tienda real.
2. Revisa el ritmo visual entre diapositivas contiguas: contraste de colores de fondo, equilibrio de longitud en los titulares y legibilidad en tamaño de miniatura.
3. Haz clic en cualquier captura de la galería simulada para volver directamente a editar esa diapositiva.
4. Cambia la configuración regional de tienda activa en el menú desplegable superior para inspeccionar lado a lado las galerías traducidas y los diseños **RTL** (`ar`, `he`).

---

## 6. Estudio de gráfico de funciones de Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/es/studio-feature-graphic.png" alt="Estudio de gráfico de funciones de Google Play con guía de zona segura" width="100%" />
</p>

1. Abre la pestaña **`Banner`** (`Cmd/Ctrl+2`).
2. Selecciona uno de los **3 diseños de banner** (`Texto izquierda • Teléfono derecha`, `Centrado minimalista`, `Teléfono izquierda • Texto derecha`).
3. Edita la **Insignia**, el **Titular** y el **Lema** localizados para la configuración regional de tienda activa.
4. Activa o desactiva **Mostrar icono de la app** y **Mostrar vista previa del teléfono**. De forma predeterminada, la vista previa del teléfono utiliza la diapositiva 1; puedes soltar o elegir otra captura si lo prefieres.
5. Cambia a la pestaña **`Diseño`** para personalizar colores y patrones, o pulsa **Sincronizar colores desde la diapositiva 1** en la parte inferior para igualarlos automáticamente con tus capturas.
6. La **guía de zona segura** discontinua ayuda a mantener titulares e iconos fuera de las zonas de recorte de Google Play: es **solo para vista previa** y **nunca** se incluye en los archivos exportados.

<p align="center">
  <img src="../images/es/output-feature-graphic.png" alt="Gráfico de funciones de Google Play exportado en 1024x500" width="80%" />
</p>

---

## 7. Generador de paquetes de iconos de la app

<p align="center">
  <img src="../images/es/studio-icon-pack.png" alt="Generador de paquetes de iconos de la app y maquetas de tienda" width="100%" />
</p>

1. Abre la pestaña **`Icono`** (`Cmd/Ctrl+3`).
2. Suelta o selecciona un icono cuadrado de origen (**PNG / JPG / WebP / SVG** mediante `resvg`), o conserva el emblema monograma integrado personalizado con el **nombre de tu app** y sus colores.
3. Inspecciona tu icono con **5 máscaras**: `Squircle iOS`, `App Store sin máscara`, `Google Play`, `Android redondo` y `Adaptive FG` (zona segura del 66 %).
4. Revisa el resultado real en las maquetas **Pantalla de inicio de iOS** y **Ficha de Google Play**, además de la tira de **comprobación de legibilidad en tamaño pequeño** (`96px`, `64px`, `48px`, `32px`).
5. Activa o desactiva las opciones de exportación a la derecha:
   - **Aplanar canal alfa para App Store**: exporta `icons/app_store/AppStore_1024x1024.png` como PNG RGB opaco de 24 bits (evita rechazos en App Store Connect).
   - **Exportar `AppIcon.appiconset` de Xcode**: genera 18 iconos de iOS en sus distintos tamaños junto con `Contents.json`.
   - **Exportar `res/mipmap-*` de Android**: genera `ic_launcher.png`, `ic_launcher_round.png` e `ic_launcher_foreground.png` desde `mdpi` → `xxxhdpi`.
   - También exporta `icons/google_play/PlayStore_512x512.png` (PNG RGBA de 32 bits, `<= 1024 KB`).

---

## 8. Localización (32 configuraciones regionales de tienda), comprobaciones de cumplimiento y exportación

<p align="center">
  <img src="../images/es/studio-export.png" alt="Destinos de exportación, 32 configuraciones regionales de tienda y comprobación de cumplimiento" width="100%" />
</p>

1. Abre la pestaña **`Exportar`** (`Cmd/Ctrl+4`).
2. **Elegir destinos de exportación (especificaciones de 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, predeterminado obligatorio), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Teléfono vertical (`1080×1920`, obligatorio), Teléfono horizontal (`1920×1080`), Tableta `7"` (`1200×1920`), Tableta `10"` (`1600×2560`).
   - Haz clic en **Recomendado** para habilitar los valores predeterminados estándar de 2026 con un solo clic.
3. **Añadir y gestionar hasta 32 configuraciones regionales de tienda**:
   - Haz clic en cualquiera de los **5 paquetes regionales de un clic**: `Global Top 5`, `América`, `Sudeste Asiático`, `Europa`, `Asia Oriental`.
   - O selecciona chips individuales entre las **32 configuraciones regionales populares de App Store y Google Play** (incluidos `ar` y `he` con alineación **RTL** automática, además de `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` e idiomas de Europa y América).
   - Cada fila muestra la cobertura de titulares de diapositivas (p. ej., `4/4`) y los códigos de Fastlane asignados para Apple y Google.
4. **Revisar la comprobación de cumplimiento de tienda**:
   - Inspecciona el panel **Preparación para lanzamiento** (`Correcto / Advertencia / Error`) y filtra por `Todas`, `Problemas` y `Correcto`.
   - ShipApp verifica el número de diapositivas, los destinos obligatorios, los canales RGB opacos de 24 bits (cero rechazos por transparencia), los límites de peso de Google Play, las dimensiones del gráfico de funciones y las rutas de origen ausentes.
   - Haz clic en **Revisar** en cualquier momento tras realizar cambios.
5. **Exportar paquete completo**:
   - Haz clic en **Exportar paquete completo** (o pulsa `Cmd/Ctrl+E`) y supervisa la barra de progreso en vivo.
   - ShipApp genera tanto la estructura **`Standard`** (`app_store/`, `google_play/`, `icons/`), como **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` y archivos de texto SEO cuando existen `store_listings`), **`validation_report.json`** y un **`<app>_store_assets.zip`** opcional.
   - Haz clic en **Mostrar carpeta** para inspeccionar los archivos exportados.

<p align="center">
  <img src="../images/es/output-screenshots.png" alt="Capturas de ejemplo de App Store iPhone 6.3 exportadas por ShipApp" width="100%" />
</p>

---

## 9. Estudio IA — Textos ASO/SEO, traducción, diseño y fondos con IA

<p align="center">
  <img src="../images/es/studio-ai.png" alt="Espacio de trabajo del Estudio IA de ShipApp" width="100%" />
</p>

Abre la pestaña **`Estudio IA`** (`Cmd/Ctrl+5`) para conectar tu proveedor de IA preferido y automatizar la redacción, la localización, la selección de diseño y la creación de fondos. *(Para consultar todas las variables de entorno y detalles de modelos, visita la [Referencia de integración de IA](../AI.md).)*

### Paso 1: Configurar un proveedor (almacenamiento local seguro)
- **Panel izquierdo → Configuración del proveedor de IA**: elige `OpenAI`, `Gemini`, `Claude`, `Ollama` (local, sin necesidad de clave API) o `Personalizado` (cualquier endpoint compatible con OpenAI como OpenRouter, Groq o vLLM).
- Introduce tu **clave API**, **URL base** y **modelo**.
- Para proveedores solo de texto (`Claude`, `Ollama`), establece **Anulación del proveedor de imágenes** en `OpenAI` o `Gemini` si también deseas generar imágenes con IA.
- Haz clic en **Guardar ajustes**: las credenciales se almacenan estrictamente en `~/.config/shipapp/ai_config.json` con permisos **`0600`** en Unix. **Las claves API nunca se escriben en `.shipapp.json`.**
- Haz clic en **Probar conexión** para confirmar la insignia verde `READY`.

### Paso 2: Completa el resumen de tu app y el tono de marca
- Describe las funciones principales, el público objetivo y los diferenciales clave en **¿Qué hace tu app?**.
- Elige un chip de **tono de marca**: `Profesional`, `Divertido`, `Minimalista` o `Audaz`.

### Paso 3: Ejecuta cualquiera de los 4 flujos de trabajo con IA
1. **Redactor ASO**: reescribe insignias, titulares y subtítulos de todas las diapositivas y del gráfico de funciones en el idioma activo, y guarda los metadatos SEO de la ficha (`store_listings[locale]`, mostrando en tiempo real los límites `Play /30 • Short /80 • iOS KW /100`).
2. **Traducción y pack SEO en 1 clic**: elige un paquete de idiomas (`Proyecto`, `Global Top 5`, `América`, `Europa`, `Asia Oriental`, `SEA`, `Los 32`) y pulsa:
   - **Traducir** para traducir las diapositivas existentes, el gráfico de funciones y las fichas SEO.
   - **Pack SEO completo** (con opción de activar **Con fondo IA**) para redactar textos SEO nativos y fondos con IA adaptados culturalmente a cada idioma.
3. **Director de diseño IA**: selecciona la mejor opción entre las **100 plantillas integradas** de ShipApp, genera una paleta hexadecimal coherente con diseños por diapositiva y lo aplica todo en **un único paso reversible** (`Cmd/Ctrl+Z`).
4. **Generador de imágenes IA**: elige `Fondo de diapositiva`, `Fondo de banner` o `Icono de app`, selecciona **`Todos los idiomas`** o **`Solo <active_locale>`** (`localized_background_images[locale]`), escribe un prompt visual (evita incluir texto dentro de los fondos) y pulsa **Generar y aplicar**. Usa **Quitar fondo** para revertir.

Todos los metadatos SEO generados, justificaciones de diseño y resúmenes de traducción aparecen de inmediato en el panel **Vista previa de salida de IA**.

---

## 10. CLI sin interfaz gráfica y automatización CI/CD

Usa la CLI `shipapp` directamente en scripts o pipelines de CI/CD:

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

Directorios de Fastlane generados automáticamente con `--layout both` (o `fastlane`):
- **iOS (`deliver`)**: establece `screenshots_path` en `<out>/fastlane/screenshots`.
- **Android (`supply`)**: establece `metadata_path` en `<out>/fastlane/metadata/android`.

---

## 11. Publicación automática con el servidor MCP (`shipapp-mcp`)

ShipApp incluye un servidor **Model Context Protocol (MCP)** stdio sin interfaz gráfica en Rust puro (`shipapp-mcp` o `shipapp mcp`) con **45 herramientas**, **4 recursos** y **4 prompts** que conectan asistentes de IA (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) directamente con **Google Play Console** y **Apple App Store Connect**.

### Verificación rápida
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Flujo de publicación seguro
1. Configura el archivo JSON de la cuenta de servicio de Google Play (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) y la clave `.p8` de Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Añade `shipapp-mcp` a la configuración de tu cliente MCP (consulta los fragmentos JSON exactos en la [Referencia del servidor MCP](../MCP.md)).
3. Ejecuta siempre primero en modo **simulación** (`dry_run=true`, predeterminado): revisa los títulos, palabras clave, descripciones, dimensiones de imágenes y llamadas API previstas.
4. Ejecuta la subida real solo cuando todo esté listo (`dry_run=false` o `--live` en la CLI). Las ediciones de Google Play permanecen sin confirmar por defecto (`commit_google_play=false` / omitir `--commit-play`), y los envíos a revisión de Apple App Review siguen en borrador (`confirm_submit=false`) hasta que lo confirmes explícitamente.

---

### Documentación relacionada
- **[README](../i18n/README.es.md)** — Resumen del proyecto, tabla de especificaciones de tienda de 2026 e insignias de CI/CD.
- **[Referencia de integración de IA](../AI.md)** — Los 5 proveedores de IA, variables de entorno, `ai_config.json` (`0600`) y opciones de CLI.
- **[Referencia del servidor MCP](../MCP.md)** — Configuración de credenciales, ajustes para IDE/agentes y referencia completa de las 45 herramientas.
