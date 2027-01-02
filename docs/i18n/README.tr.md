<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — GPUI Tabanlı App Store ve Google Play Stüdyosu

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · **Türkçe** · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Kullanım Kılavuzu — Resimli Adım Adım Dokümantasyon](../guides/USER_GUIDE.tr.md)**

**ShipApp**, **Apple App Store Connect** ve **Google Play Console** (2026 boyut standartları) için eksiksiz varlık paketleri oluşturan, doğrulayan ve yayınlayan, **GPUI 0.3 / GPUI Kit 1.2** ile geliştirilmiş (ayrıca başsız (headless) CLI ve **MCP sunucusu** içeren) platformlar arası bir Rust masaüstü stüdyosudur.

<p align="center">
  <img src="../images/tr/studio-screenshots.png" alt="ShipApp — GPUI Tabanlı Ekran Görüntüsü Stüdyosu" width="100%" />
</p>

## Stüdyo Arayüzü

| 100+ Şablon Galerisi ve Özel Tasarımlar (Sürükle ve Bırak) | Mağaza Önizlemesi (App Store / Google Play) |
| :---: | :---: |
| ![100+ Şablon Galerisi](../images/tr/studio-templates.png) | ![Mağaza Önizlemesi](../images/tr/studio-storefront.png) |

| Öne Çıkan Görsel Stüdyosu (`1024 × 500`) | Uygulama Simgesi Paketi ve Gerçek Mockup'lar |
| :---: | :---: |
| ![Öne Çıkan Görsel Stüdyosu](../images/tr/studio-feature-graphic.png) | ![Uygulama Simgesi Paketi](../images/tr/studio-icon-pack.png) |

### Dışa Aktarma, Yayın Hazırlığı ve 32 Mağaza Yereli
<p align="center">
  <img src="../images/tr/studio-export.png" alt="Dışa Aktarma, Yayın Hazırlığı ve 32 Mağaza Yereli" width="100%" />
</p>

## Doğrudan ShipApp'ten Dışa Aktarılan Örnek Varlıklar

### App Store Ekran Görüntüleri — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/tr/output-screenshots.png" alt="ShipApp tarafından dışa aktarılan örnek App Store iPhone 6.3 ekran görüntüleri" width="100%" />
</p>

### Google Play Öne Çıkan Görsel (`1024 × 500 px`, güvenli alan kılavuzları otomatik gizlenir)
<p align="center">
  <img src="../images/tr/output-feature-graphic.png" alt="ShipApp tarafından dışa aktarılan Google Play Öne Çıkan Görsel 1024x500" width="80%" />
</p>

## Temel Özellikler

1. **Ekran Görüntüsü Stüdyosu, 100+ Şablon ve Sürükle-Bırak Tuval**
   - 1–10 arası slayt yönetimi: ekleme, çoğaltma, **sürükle-bırak ile yeniden sıralama** ve silme; sol kenar çubuğu `Slaytlar | Şablonlar (100+)` arasında geçiş yapar.
   - Orta mod çubuğu, kayan yakınlaştırma göstergesi (`Sığdır / +/-`) ve çerçeve sürükleme anahtarı ile `Düzenleyici | App Store | Play | 100+ Şablon` görünümleri arasında geçiş yapar.
   - Arama, koyu/açık filtreler ve **8 arka plan deseni** (`Yok`, `Noktalar`, `Çizgiler`, `Halkalar`, `Küreler`, `Dalga`, `Bölünmüş`, `Parlayan Izgara`) ile **10 kategoride** (`Fintek`, `Sosyal`, `Üretkenlik`, `Yapay Zeka ve Teknoloji`, `E-Ticaret`, `Sağlık`, `Oyun`, `Eğitim`, `Seyahat ve Yemek`, `Minimal ve Lüks`) **100 yerleşik şablon**.
   - **Özel Şablonlar**: herhangi bir slaytı yeniden kullanılabilir şablon olarak kaydedin veya mevcut bir ön ayarı çoğaltın (`.shipapp.json` ve `~/.config/shipapp/custom_templates.json` dosyalarında saklanır).
   - **Canva Tarzı Sürükle ve Bırak**: şablonları tuvale veya slayt kartlarına sürükleyin; **`Katmanlar`** sekmesindeki **9 katman öğesini** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) doğrudan tam koordinatlara bırakın; metin bloklarını, cihaz çerçevelerini ve katmanları **manyetik ortalama kılavuzları** ve hızlı silme ile taşıyın.
   - iPhone Dynamic Island, Android kamera deliği (punch-hole), iPad/Tablet ve **Çerçevesiz** modları destekleyen **8 şematik yerleşim** (`Üstte Metin`, `Altta Metin`, `Ortalı`, `Sola Eğik`, `Sağa Eğik`, `Sola Bölünmüş`, `Sağa Bölünmüş`, `Öne Çıkan Görünüm`).
   - `ColorSelect` ile Düz Renk, Doğrusal Gradyan ve Ağ Parıltısı (Mesh Glow) arka planları ve sürükle-bırak **PNG / JPG / WebP** görsel içe aktarma.
2. **Google Play Öne Çıkan Görsel Stüdyosu (`1024 × 500`)**
   - 3 görsel afiş yerleşim kartı, Slayt 1'den tek tıkla renk eşitleme, çok satırlı `Textarea`, `ColorSelect` ve doğrudan sürükle-bırak ekran görüntüsü içe aktarma.
   - Güvenli Alan Kılavuzları **yalnızca önizleme amaçlıdır** ve dışa aktarma sırasında otomatik olarak gizlenir.
3. **Uygulama Simgesi Paketi Oluşturucu**
   - PNG / JPG / WebP / **SVG** (`resvg`) kaynak görsellerini sürükleyip bırakın veya göz atarak seçin.
   - 5 maske (`iOS Squircle`, `App Store Ham`, `Google Play`, `Android Yuvarlak`, `Uyarlanabilir Ön Plan`), **iOS Ana Ekran ve Google Play Store mockup'ları** ile küçük boyut okunabilirlik şeridi üzerinde anlık önizleme.
   - Dışa aktarılanlar:
     - `icons/app_store/AppStore_1024x1024.png` (24-bit RGB PNG, alfa kanalsız)
     - `icons/google_play/PlayStore_512x512.png` (32-bit RGBA PNG, `<= 1024 KB`)
     - Xcode `Contents.json` ile birlikte `icons/ios/AppIcon.appiconset/` (18 boyut)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Çoklu Dil: 32 Popüler Mağaza Yereli ve Çoklu Alfabe / RTL İşleme**
   - **32 popüler App Store Connect ve Google Play Console yerelini** (`en-US` varsayılan, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) ve özel BCP-47 etiketlerini destekler.
   - **5 tek tıkla bölgesel paket**: `Küresel İlk 5`, `Amerika`, `Güneydoğu Asya`, `Avrupa`, `Doğu Asya`.
   - Her yerel için başlangıç metinleri, **Fastlane iOS/Play kod eşlemesi**, slayt kapsama matrisi ve yerele özel ekran görüntüsü geçersiz kılmaları.
   - **CJK**, **Tayca**, **Devanagari**, **Yunanca**, **Kiril** ve **Vietnamca** için otomatik sistem yazı tipi seçimi; ayrıca **Arapça** (`ar`) ve **İbranice** (`he`) için otomatik **RTL** hizalaması.
5. **Otomatik Uyumluluk Doğrulayıcı ve Yayın Hazırlığı**
   - `Tümü / Hata / Uyarı / Başarılı` filtrelerine sahip Yayın Hazırlığı bandı ve dışa aktarma sonrası ikili dosya başlığı kontrolleri (boyutlar, RGB8/RGBA8 alfa kanalları, bayt sınırları, kaynak görsel yolları).
   - Dışa aktarılan varlıkların yanına `validation_report.json` dosyasını yazar.
6. **Standart / Fastlane (`deliver` ve `supply`) / İkisi Birden + ZIP Dışa Aktarma**
   - Dışa Aktar sekmesinde gerçek zamanlı dışa aktarma ilerleme çubuğu.
   - Standart: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` ve `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - İsteğe bağlı `<app>_store_assets.zip` arşivi.
7. **Masaüstü Stüdyo UX: 20 Arayüz Dili (Varsayılan İngilizce), Geri Al/Yinele, Kısayollar, Durum Çubuğu ve Temalar**
   - Canlı yer tutucu güncellemeleri ve kalıcı tercihlerle 3 sütunlu üst çubuk açılır penceresi üzerinden **20 Stüdyo arayüz dili** (varsayılan **İngilizce**): `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Yazma birleştirme (typing coalescing) destekli sınırlı **Geri Al / Yinele** (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Kısayollar: `Cmd/Ctrl+S` (Kaydet), `Cmd/Ctrl+Shift+S` (Farklı Kaydet), `Cmd/Ctrl+O` (Aç), `Cmd/Ctrl+E` (Dışa Aktar), `Cmd/Ctrl+N` (Yeni slayt), `Cmd/Ctrl+D` (Slaytı çoğalt), `Cmd/Ctrl+1..4` (Sekmeler), `Cmd/Ctrl+=/- /0` (Yakınlaştırma).
   - Proje dosyası / kaydedilmemiş değişiklik durumu, yerel ayar, hedef teknik özellik, geri alma derinliği ve uyumluluk rozetini gösteren alt Durum Çubuğu.
   - Anlık **Koyu / Açık tema** değiştirici.
8. **Google Play Console ve Apple App Store Connect için MCP Sunucusu (`shipapp-mcp`)**
   - Hem `shipapp-mcp` hem de `shipapp mcp` olarak paketlenmiş, saf Rust ile yazılmış başsız **Model Context Protocol (MCP)** stdio sunucusu (`rustls`, `ring` RS256, `p256` ES256 — OpenSSL veya GUI bağımlılığı yoktur).
   - Google Play Android Publisher API v3 (düzenlemeler, mağaza girişleri, ekran görüntüsü/simge/Öne Çıkan Görsel yüklemeleri, yayın kanalları, AAB paketleri, yorumlar), Apple App Store Connect API v1 (uygulamalar, sürümler, yerelleştirmeler, MD5 doğrulamalı 3 adımlı ekran görüntüsü yüklemeleri, derlemeler, TestFlight beta grupları, yorumlar, inceleme gönderimleri) ve ShipApp doğrulama/dışa aktarma/eşitleme köprülerini kapsayan **36 araç**, **3 kaynak** ve **3 istem (prompt)** sunar.
   - Güvenli varsayılanlar: onaylanmamış düzenlemeler (`commit=false`), prova amaçlı (dry-run) varlık eşitlemesi (`dry_run=true`), taslak App Review gönderimleri (`confirm_submit=false`), gizli bilgiler günlüğe kaydedilmez ve Bearer token değerleri önceden imzalanmış Apple yükleme URL'lerine iletilmez. Kurulum ve istemci yapılandırmalarının tamamı için **[docs/MCP.md](../MCP.md)** dosyasına bakın.

## 2026 Mağaza Varlık Teknik Özellikleri

| Platform | Hedef | Boyutlar | Dışa Aktarma Formatı |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(zorunlu)* | `1206 × 2622` | 24-bit RGB PNG / JPEG (alfa kanalsız) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | 24-bit RGB PNG / JPEG (alfa kanalsız) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | 24-bit RGB PNG / JPEG (alfa kanalsız) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | 24-bit RGB PNG / JPEG (alfa kanalsız) |
| Apple App Store | iPad 11" | `1668 × 2388` | 24-bit RGB PNG / JPEG (alfa kanalsız) |
| Google Play | Telefon Dikey *(2–8 görsel zorunlu)* | `1080 × 1920` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Telefon Yatay | `1920 × 1080` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | 24-bit RGB PNG / JPEG (`<= 8 MB`) |
| Google Play | Öne Çıkan Görsel (Feature Graphic) | `1024 × 500` | 24-bit RGB PNG / JPEG (alfa kanalsız) |
| Mağaza Simgeleri | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (alfa kanalsız) / RGBA8 (`<= 1024 KB`) |

## Sistem Gereksinimleri

- **Rust** araç zinciri (2024 sürümü, `rustc 1.100` ile test edilmiştir).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Komut Satırı Araçları (`xcode-select --install`).
- **Windows**: Visual Studio C++ Derleme Araçları (C++ ile masaüstü geliştirme).

## Kullanım

### GPUI Masaüstü Stüdyosunu Başlat
```bash
cargo run
```

### CI/CD için Başsız CLI
```bash
# Demo projesi oluştur (varsayılan İngilizce en-US, örnek VI çevirisiyle)
cargo run -- init-demo ./demo.shipapp.json

# 2026 App Store ve Google Play kurallarına göre doğrula (20 arayüz dil kodunun tamamını destekler)
cargo run -- validate ./demo.shipapp.json --lang en

# Eksiksiz varlık paketini dışa aktar (Standart + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Fastlane entegrasyonu:
- **iOS (`deliver`)**: `screenshots_path` değerini `<out>/fastlane/screenshots` olarak ayarlayın.
- **Android (`supply`)**: `metadata_path` değerini `<out>/fastlane/metadata/android` olarak ayarlayın.

### MCP Sunucusu Hızlı Başlangıç (`shipapp-mcp`)
```bash
# Başsız MCP ikili dosyasını derle (GUI bağımlılığı yoktur)
cargo build -p shipapp-mcp --release

# Google Play ve App Store Connect kimlik bilgilerini güvenli biçimde doğrula (gizli bilgiler yazdırılmaz)
./target/release/shipapp-mcp --check-auth

# stdio MCP sunucusunu çalıştır (tek başına veya ana ikili dosya üzerinden)
./target/release/shipapp-mcp
# veya: cargo run -- mcp
```

Kurulum talimatlarının tamamı, ortam değişkenleri, Antigravity/Claude/Cursor/VS Code yapılandırmaları ve 36 araçlık başvuru kılavuzu **[docs/MCP.md](../MCP.md)** dosyasında yer alır.

## Test

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI ve Sürüm)

İki otomatik iş akışı, **4 paralel çalıştırıcı (runner)** üzerinde **macOS (ARM64 ve Intel)**, **Windows (x64 & ARM64)** ve **Linux (x64)** derlemelerini oluşturur:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: `main` dalına yapılan gönderimlerde (push), Çekme İsteklerinde (Pull Request) ve `workflow_dispatch` ile çalışır.
  - `lint-and-test`: `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` ve `cargo test -p shipapp-app --locked` komutlarını çalıştırır.
  - `build`: `macos-15-intel` (`lipo -archs` ile ARM64 + x86_64), `windows-latest` ve `ubuntu-latest` üzerinde hem `shipapp` hem de `shipapp-mcp` için sürüm (release) ikili dosyalarını derler, CLI + `--check-auth` duman (smoke) testlerini çalıştırır ve `.sha256` sağlama toplamlarıyla arşivleri yükler.
  - `workflow_dispatch` girdisi olarak `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`) değerini destekler.
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: `v*` etiketlerinde (veya `workflow_dispatch` ile) çalışır, `shipapp` + `shipapp-mcp` arşivlerini `SHA256SUMS.txt` ile paketler ve bir **GitHub Release** yayınlar:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Çalışma Alanı Mimarisi

- `crates/shipapp-core`: Proje modeli (`.shipapp.json`), 2026 mağaza teknik özellikleri, 20 dilli arayüz yerelleştirmesi (varsayılan İngilizce), 32 mağaza yereli, 100+ şablon, CPU işleyici (`tiny-skia` + `cosmic-text` + `resvg`), uyumluluk doğrulayıcı ve toplu dışa aktarıcı/ZIP.
- `crates/shipapp-mcp`: Google Play Android Publisher API v3, Apple App Store Connect API v1 ve ShipApp varlık eşitleme köprüleri için başsız MCP stdio sunucusu (`shipapp-mcp`) (saf Rust `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: GPUI masaüstü stüdyosu (`gpui-kit`) + CLI (`clap`, `shipapp mcp` dahil).
