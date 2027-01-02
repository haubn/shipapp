<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — استوديو App Store وGoogle Play المبني على GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · **العربية** · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[دليل المستخدم — شرح مصوّر خطوة بخطوة](../guides/USER_GUIDE.ar.md)**

**ShipApp** هو استوديو سطح مكتب متعدد المنصات مكتوب بلغة Rust ومبني على **GPUI 0.3 / GPUI Kit 1.2** (إضافةً إلى واجهة سطر أوامر CLI دون واجهة رسومية وخادم **MCP**) لإنشاء حزم الأصول الكاملة والتحقق منها ونشرها لمنصتَي **Apple App Store Connect** و**Google Play Console** (وفق أبعاد عام 2026).

<p align="center">
  <img src="../images/ar/studio-screenshots.png" alt="ShipApp — استوديو لقطات الشاشة على GPUI" width="100%" />
</p>

## واجهة الاستوديو

| معرض يضم أكثر من 100 قالب وتصاميم مخصّصة (سحب وإفلات) | معاينة واجهة المتجر (App Store / Google Play) |
| :---: | :---: |
| ![معرض أكثر من 100 قالب](../images/ar/studio-templates.png) | ![معاينة واجهة المتجر](../images/ar/studio-storefront.png) |

| استوديو الرسم المميّز Feature Graphic (`1024 × 500`) | حزمة أيقونات التطبيق والنماذج الواقعية |
| :---: | :---: |
| ![استوديو الرسم المميّز](../images/ar/studio-feature-graphic.png) | ![حزمة أيقونات التطبيق](../images/ar/studio-icon-pack.png) |

### التصدير وجاهزية الإطلاق و32 لغة متجر
<p align="center">
  <img src="../images/ar/studio-export.png" alt="التصدير وجاهزية الإطلاق و32 لغة متجر" width="100%" />
</p>

## نماذج أصول مُصدَّرة مباشرةً من ShipApp

### لقطات شاشة App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/ar/output-screenshots.png" alt="نماذج لقطات شاشة App Store لهاتف iPhone 6.3 المُصدَّرة من ShipApp" width="100%" />
</p>

### الرسم المميّز في Google Play (`1024 × 500 px`، إخفاء تلقائي لخطوط المنطقة الآمنة)
<p align="center">
  <img src="../images/ar/output-feature-graphic.png" alt="الرسم المميّز في Google Play بمقاس 1024x500 المُصدَّر من ShipApp" width="80%" />
</p>

## الميزات الرئيسية

1. **استوديو لقطات الشاشة، وأكثر من 100 قالب، ولوحة عمل بالسحب والإفلات**
   - إدارة 1–10 شرائح: الإضافة، والتكرار، و**إعادة الترتيب بالسحب والإفلات**، والحذف؛ يبدّل الشريط الجانبي الأيسر بين `الشرائح | القوالب الجاهزة (100+)`.
   - يبدّل شريط الأنماط الأوسط بين `المحرر | App Store | Play | +100 قالب جاهز` مع نافذة تكبير عائمة (`ملاءمة / +/-`) وزر تبديل سحب الإطار.
   - **100 قالب مدمج** موزّعة على **10 فئات** (`التقنية المالية`، `التواصل الاجتماعي`، `الإنتاجية`، `الذكاء الاصطناعي والتقنية`، `التجارة الإلكترونية`، `الصحة`، `الألعاب`، `التعليم`، `السفر والطعام`، `البساطة والفخامة`) مع البحث وفلاتر الداكن/الفاتح و**8 أنماط خلفية** (`بدون`، `نقاط`، `خطوط`، `حلقات`، `كرات ضوئية`، `موجات`، `تقسيم`، `شبكة متوهجة`).
   - **قوالب مخصّصة**: احفظ أي شريحة كقالب قابل لإعادة الاستخدام أو كرّر أي قالب جاهز (تُحفظ في `.shipapp.json` و`~/.config/shipapp/custom_templates.json`).
   - **سحب وإفلات بأسلوب Canva**: اسحب القوالب إلى لوحة العمل أو إلى بطاقات الشرائح؛ واسحب **9 عناصر تراكب** (`BadgePill`، `MetricCard`، `TextCallout`، `Shape`، `ImageSticker`) من تبويب **`Layers`** مباشرةً إلى الإحداثيات المطلوبة؛ مع تحريك كتل النصوص وإطارات الأجهزة والتراكبات بمساعدة **أدلة المحاذاة المغناطيسية للمنتصف** والحذف السريع.
   - **8 تخطيطات هيكلية** (`نص بالأعلى`، `نص بالأسفل`، `توسيط`، `إمالة لليسار`، `إمالة لليمين`، `تقسيم يسار`، `تقسيم يمين`، `إبراز علوي`) مع أوضاع iPhone Dynamic Island، وثقب الكاميرا في Android، وiPad/الأجهزة اللوحية، ووضع **بدون إطار (Frameless)**.
   - خلفيات بلون موحّد وتدرّج خطي وتوهّج شبكي مع `ColorSelect` واستيراد صور **PNG / JPG / WebP** بالسحب والإفلات.
2. **استوديو الرسم المميّز لمتجر Google Play (`1024 × 500`)**
   - 3 بطاقات مرئية لتخطيطات البانر، ومزامنة الألوان بنقرة واحدة من الشريحة 1، وحقل `Textarea` متعدد الأسطر، و`ColorSelect`، واستيراد لقطات الشاشة مباشرةً بالسحب والإفلات.
   - أدلة المنطقة الآمنة **للمعاينة فقط** وتُخفى تلقائيًا عند التصدير.
3. **مولّد حزمة أيقونات التطبيق**
   - اسحب وأفلت أو تصفّح الملف الأصلي بصيغة PNG / JPG / WebP / **SVG** (`resvg`).
   - معاينة فورية عبر 5 أقنعة (`iOS Squircle`، `App Store الخام`، `Google Play`، `Android دائري`، `Adaptive FG`)، و**نماذج واقعية للشاشة الرئيسية في iOS ومتجر Google Play**، وشريط اختبار الوضوح عند الأحجام الصغيرة.
   - المخرجات المُصدَّرة:
     - `icons/app_store/AppStore_1024x1024.png` (صورة PNG بتنسيق 24-bit RGB، بدون قناة شفافية alpha)
     - `icons/google_play/PlayStore_512x512.png` (صورة PNG بتنسيق 32-bit RGBA، بحجم `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` مع ملف Xcode `Contents.json` (18 حجمًا)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **تعدد اللغات: 32 لغة متجر شائعة وعرض متعدّد أنظمة الكتابة ودعم RTL**
   - يدعم **32 لغة شائعة في App Store Connect وGoogle Play Console** (`en-US` افتراضيًا، `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) بالإضافة إلى وسوم BCP-47 مخصّصة.
   - **5 حزم إقليمية بنقرة واحدة**: `أهم 5 لغات عالمية`، `الأمريكتان`، `جنوب شرق آسيا`، `أوروبا`، `شرق آسيا`.
   - نصوص جاهزة أولية لكل لغة، و**ربط رموز Fastlane لنظامي iOS/Play**، ومصفوفة تغطية الشرائح، وتجاوز لقطات الشاشة لكل لغة على حدة.
   - اختيار تلقائي لخطوط النظام لأنظمة الكتابة **CJK**، و**التايلاندية**، و**الديفاناغارية**، و**اليونانية**، و**السيريلية**، و**الفيتنامية**، بالإضافة إلى محاذاة **RTL** التلقائية للّغتين **العربية** (`ar`) و**العبرية** (`he`).
5. **مُدقّق الامتثال التلقائي وجاهزية الإطلاق**
   - شريط جاهزية الإطلاق مع فلاتر `الكل / خطأ / تحذير / نجاح` وفحوصات الترويسة الثنائية بعد التصدير (الأبعاد، وقنوات الشفافية alpha في RGB8/RGBA8، وحدود الحجم بالبايت، ومسارات الصور المصدرية).
   - يُنشئ ملف `validation_report.json` بجانب الأصول المُصدَّرة.
6. **التصدير القياسي / Fastlane (`deliver` و`supply`) / كلاهما + ZIP**
   - شريط تقدّم التصدير الفوري داخل تبويب التصدير.
   - القياسي: `app_store/<locale>/<target>/01_slide.png`، `google_play/<locale>/...`، `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` و`fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - أرشيف `<app>_store_assets.zip` اختياري.
7. **تجربة استخدام استوديو سطح المكتب: 20 لغة واجهة (الإنجليزية افتراضيًا)، والتراجع/الإعادة، والاختصارات، وشريط الحالة، والسمات**
   - **20 لغة لواجهة الاستوديو** (الافتراضية **الإنجليزية**) عبر نافذة منبثقة من 3 أعمدة في الشريط العلوي مع تحديث فوري للنصوص الإرشادية وحفظ التفضيل: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - سجل محدود لعمليات **التراجع / الإعادة** مع دمج الكتابة المتتالية (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - الاختصارات: `Cmd/Ctrl+S` (حفظ)، `Cmd/Ctrl+Shift+S` (حفظ باسم)، `Cmd/Ctrl+O` (فتح)، `Cmd/Ctrl+E` (تصدير)، `Cmd/Ctrl+N` (شريحة جديدة)، `Cmd/Ctrl+D` (تكرار شريحة)، `Cmd/Ctrl+1..4` (التبويبات)، `Cmd/Ctrl+=/- /0` (التكبير والتصغير).
   - شريط حالة سفلي يعرض ملف المشروع / حالة التعديلات غير المحفوظة، واللغة، ومواصفة الهدف، وعمق سجل التراجع، وشارة الامتثال.
   - مبدّل فوري بين **السمة الداكنة والفاتحة**.
8. **خادم MCP لـ Google Play Console وApple App Store Connect (`shipapp-mcp`)**
   - خادم **Model Context Protocol (MCP)** عبر stdio دون واجهة رسومية مكتوب بلغة Rust الخالصة (`rustls`، `ring` RS256، `p256` ES256 — دون أي تبعية لـ OpenSSL أو لواجهة رسومية)، ومُحزَّم بصيغتَي `shipapp-mcp` و`shipapp mcp`.
   - يوفّر **36 أداة** و**3 موارد** و**3 موجّهات (prompts)** تغطي واجهة Google Play Android Publisher API v3 (التعديلات، وقوائم المتجر، ورفع لقطات الشاشة والأيقونات والرسم المميّز، والمسارات، وحزم AAB، والمراجعات)، وواجهة Apple App Store Connect API v1 (التطبيقات، والإصدارات، والترجمات، ورفع لقطات الشاشة من 3 خطوات مع التحقق بـ MD5، والنسخ المبنية builds، ومجموعات TestFlight التجريبية، والمراجعات، وطلبات المراجعة)، وجسور التحقق والتصدير والمزامنة في ShipApp.
   - إعدادات افتراضية آمنة: تعديلات غير مُعتمَدة (`commit=false`)، ومزامنة أصول تجريبية دون تنفيذ فعلي (`dry_run=true`)، ومسودّات لطلبات مراجعة التطبيقات (`confirm_submit=false`)، وعدم تسجيل أي أسرار، وعدم تمرير رمز Bearer إلى روابط الرفع الموقّعة مسبقًا من Apple. راجع **[docs/MCP.md](../MCP.md)** للاطلاع على دليل الإعداد الكامل وإعدادات العملاء.

## مواصفات أصول المتاجر لعام 2026

| المنصة | الهدف | الأبعاد | صيغة التصدير |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(مطلوب)* | `1206 × 2622` | PNG / JPEG بتنسيق 24-bit RGB (بدون alpha) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG / JPEG بتنسيق 24-bit RGB (بدون alpha) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG / JPEG بتنسيق 24-bit RGB (بدون alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG / JPEG بتنسيق 24-bit RGB (بدون alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG / JPEG بتنسيق 24-bit RGB (بدون alpha) |
| Google Play | هاتف عمودي *(مطلوب 2–8 صور)* | `1080 × 1920` | PNG / JPEG بتنسيق 24-bit RGB (`<= 8 MB`) |
| Google Play | هاتف أفقي | `1920 × 1080` | PNG / JPEG بتنسيق 24-bit RGB (`<= 8 MB`) |
| Google Play | جهاز لوحي 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG / JPEG بتنسيق 24-bit RGB (`<= 8 MB`) |
| Google Play | الرسم المميّز Feature Graphic | `1024 × 500` | PNG / JPEG بتنسيق 24-bit RGB (بدون alpha) |
| أيقونات المتجر | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (بدون alpha) / RGBA8 (`<= 1024 KB`) |

## متطلبات النظام

- سلسلة أدوات **Rust** (الإصدار edition 2024، مُختبَر باستخدام `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: أدوات سطر أوامر Xcode (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (التطوير لسطح المكتب باستخدام C++).

## الاستخدام

### تشغيل استوديو سطح المكتب GPUI
```bash
cargo run
```

### واجهة سطر الأوامر CLI دون واجهة رسومية للتكامل المستمر CI/CD
```bash
# إنشاء مشروع تجريبي (اللغة الإنجليزية en-US افتراضيًا، مع ترجمة تجريبية باللغة الفيتنامية VI)
cargo run -- init-demo ./demo.shipapp.json

# التحقق من الامتثال لقواعد App Store وGoogle Play لعام 2026 (يدعم جميع رموز لغات الواجهة العشرين)
cargo run -- validate ./demo.shipapp.json --lang en

# تصدير حزمة الأصول الكاملة (القياسية + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

تكامل Fastlane:
- **iOS (`deliver`)**: اضبط `screenshots_path` على `<out>/fastlane/screenshots`.
- **Android (`supply`)**: اضبط `metadata_path` على `<out>/fastlane/metadata/android`.

### بدء سريع لخادم MCP (`shipapp-mcp`)
```bash
# بناء الملف التنفيذي لخادم MCP دون واجهة رسومية (بدون تبعيات GUI)
cargo build -p shipapp-mcp --release

# التحقق من بيانات اعتماد Google Play وApp Store Connect بأمان (دون طباعة أي أسرار)
./target/release/shipapp-mcp --check-auth

# تشغيل خادم MCP عبر stdio (بشكل مستقل أو عبر الملف التنفيذي الرئيسي)
./target/release/shipapp-mcp
# أو: cargo run -- mcp
```

تتوفر تعليمات الإعداد الكاملة، ومتغيرات البيئة، وإعدادات Antigravity/Claude/Cursor/VS Code، ومرجع الأدوات الـ 36 في **[docs/MCP.md](../MCP.md)**.

## الاختبارات

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (التكامل المستمر والإصدارات)

يبني مسارا عمل تلقائيان نسخًا لأنظمة **macOS (ARM64 وIntel)**، و**Windows (x64 & ARM64)**، و**Linux (x64)** عبر **4 مشغّلات متوازية (runners)**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: يعمل عند الدفع (push) إلى `main`، وطلبات السحب (Pull Requests)، و`workflow_dispatch`.
  - `lint-and-test`: ينفّذ `cargo clippy --workspace --all-targets -- -D warnings`، و`cargo test -p shipapp-core --release --locked`، و`cargo test -p shipapp-mcp --locked`، و`cargo test -p shipapp-app --locked`.
  - `build`: يترجم الملفات التنفيذية للإصدار لكل من `shipapp` و`shipapp-mcp` على `macos-15-intel` (ARM64 + x86_64 باستخدام `lipo -archs`)، و`windows-latest`، و`ubuntu-latest`، ويشغّل اختبارات الدخان لـ CLI و`--check-auth`، ويرفع الأرشيفات مع مجاميع التحقق `.sha256`.
  - يدعم مدخل `macos_runner` عبر `workflow_dispatch` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: يعمل عند دفع الوسوم `v*` (أو `workflow_dispatch`)، ويُحزّم أرشيفات `shipapp` + `shipapp-mcp` مع ملف `SHA256SUMS.txt`، وينشر **إصدار GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## بنية مساحة العمل

- `crates/shipapp-core`: نموذج المشروع (`.shipapp.json`)، ومواصفات المتاجر لعام 2026، وتدويل واجهة المستخدم بـ 20 لغة (الإنجليزية افتراضيًا)، و32 لغة متجر، وأكثر من 100 قالب، ومُصيّر CPU (`tiny-skia` + `cosmic-text` + `resvg`)، ومُدقّق الامتثال، ومُصدّر الدفعات وأرشيف ZIP.
- `crates/shipapp-mcp`: خادم MCP عبر stdio دون واجهة رسومية (`shipapp-mcp`) لواجهة Google Play Android Publisher API v3، وواجهة Apple App Store Connect API v1، وجسور مزامنة أصول ShipApp (`rustls` + `ring` + `p256` بلغة Rust الخالصة).
- `crates/shipapp-app`: استوديو سطح المكتب المبني على GPUI (`gpui-kit`) + واجهة CLI (`clap`، وتشمل `shipapp mcp`).
