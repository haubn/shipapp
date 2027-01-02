# ShipApp Kullanım Kılavuzu

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · **Türkçe** · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.tr.md) · [AI Entegrasyon Referansı](../AI.md) · [MCP Sunucusu Referansı](../MCP.md)

Resimli, adım adım **ShipApp Kullanım Kılavuzu**na hoş geldiniz. ShipApp; **Apple App Store Connect** ve **Google Play Console** varlıklarını (2026 teknik özellikleri) tasarlamak, doğrulamak, çevirmek ve yayınlamak için **GPUI 0.3 / GPUI Kit 1.2** ile geliştirilmiş (ayrıca başsız CLI ve **MCP sunucusu** içeren) platformlar arası bir Rust masaüstü stüdyosudur.

## İçindekiler

1. [Başlangıç ve Kurulum](#1-başlangıç-ve-kurulum)
2. [Çalışma Alanına Genel Bakış ve Klavye Kısayolları](#2-çalışma-alanına-genel-bakış-ve-klavye-kısayolları)
3. [App Store ve Google Play Ekran Görüntüsü Tasarımı](#3-app-store-ve-google-play-ekran-görüntüsü-tasarımı)
4. [100+ Şablon, Özel Tasarımlar ve Sürükle-Bırak Katmanlar](#4-100-şablon-özel-tasarımlar-ve-sürükle-bırak-katmanlar)
5. [Mağaza Önizlemesi — App Store ve Google Play](#5-mağaza-önizlemesi--app-store-ve-google-play)
6. [Google Play Öne Çıkan Görsel Stüdyosu (`1024 × 500`)](#6-google-play-öne-çıkan-görsel-stüdyosu-1024--500)
7. [Uygulama Simgesi Paketi Oluşturucu](#7-uygulama-simgesi-paketi-oluşturucu)
8. [Yerelleştirme (32 Mağaza Yereli), Uyumluluk Kontrolleri ve Dışa Aktarma](#8-yerelleştirme-32-mağaza-yereli-uyumluluk-kontrolleri-ve-dışa-aktarma)
9. [AI Studio — ASO/SEO Metni, Çeviri, Tasarım ve Yapay Zeka Arka Planları](#9-ai-studio--asoseo-metni-çeviri-tasarım-ve-yapay-zeka-arka-planları)
10. [Başsız CLI ve CI/CD Otomasyonu](#10-başsız-cli-ve-cicd-otomasyonu)
11. [MCP Sunucusu (`shipapp-mcp`) ile Otomatik Yayınlama](#11-mcp-sunucusu-shipapp-mcp-ile-otomatik-yayınlama)

---

## 1. Başlangıç ve Kurulum

### Seçenek A: Hazır Sürümleri İndirin
Platformunuza uygun arşivi **GitHub Releases** sayfasından indirin (her arşiv hem `shipapp` Stüdyo/CLI hem de başsız `shipapp-mcp` sunucusu ile `SHA256SUMS.txt` dosyasını içerir):
- **macOS (Apple Silicon ve Intel)**: `shipapp-<version>-macos-arm64.tar.gz` veya `shipapp-<version>-macos-x64.tar.gz` (`ShipApp.app` ve `shipapp-mcp` içerir).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` ve `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` ve `shipapp-mcp`).

### Seçenek B: Kaynak Koddan Derleyin
Gereksinimler: Rust araç zinciri (2024 sürümü, `rustc 1.100` ile test edilmiştir).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: `xcode-select --install`
- **Windows**: Visual Studio C++ Derleme Araçları (*Desktop development with C++*).

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### İlk Çalıştırma ve Proje Dosyaları
1. **Stüdyo arayüz dilini değiştirin** (20 dil, varsayılan **English**): 3 sütunlu dil açılır penceresini açmak için sağ üst başlık çubuğundaki dil rozetine (`EN`) tıklayın. Seçiminiz yeniden başlatmalar arasında otomatik olarak korunur.
2. **Koyu / Açık tema arasında geçiş yapın**: sağ üst başlık çubuğundaki güneş/ay simgesine tıklayın.
3. **Bir `.shipapp.json` projesi oluşturun, açın veya kaydedin**:
   - Başlık çubuğundaki **New / Open / Save** simgelerini kullanın veya `Cmd/Ctrl+O` (Aç), `Cmd/Ctrl+S` (Kaydet) ve `Cmd/Ctrl+Shift+S` (Farklı Kaydet) kısayollarına basın.
   - Yerelleştirilmiş bir başlangıç projesini doğrudan CLI üzerinden de oluşturabilirsiniz:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Çalışma Alanına Genel Bakış ve Klavye Kısayolları

<p align="center">
  <img src="../images/tr/studio-screenshots.png" alt="ShipApp Stüdyo Çalışma Alanına Genel Bakış" width="100%" />
</p>

ShipApp çalışma alanı beş net bölgeye ayrılmıştır:
1. **Üst Başlık Çubuğu**: Uygulama başlığı, **Geri Al / Yinele (Undo / Redo)** düğmeleri, ana sekmeler (**Screenshots**, **Feature**, **Icon**, **Export**, **AI Studio**), etkin **Content Locale** açılır menüsü (`en-US`), **New / Open / Save** düğmeleri, **UI Language** seçici (`EN`), **Theme** anahtarı ve hızlı **Export** düğmesi.
2. **Sol Panel**: `Slaytlar (1–10)` (ekle, çoğalt, sürükle-bırak ile sırala, sil) ve `Şablonlar (100+)` hızlı paleti arasında geçiş yapar.
3. **Orta Sahne**: Mod seçici (`Düzenleyici | App Store | Play | 100+ Şablon`), cihaz hedef etiketleri (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) ve slayt gezinme, **Yakınlaştırma (`Sığdır / +/-`)**, sürükleme tutamacı anahtarı ile **Pick Image…** düğmesini içeren kayan alt HUD.
4. **Sağ Denetçi**: Sekmeler hâlinde düzenlenmiş bağlama duyarlı kontroller (Ekran Görüntüleri bölümünde `Content | Design | Layers | Device`; Öne Çıkan Görsel bölümünde `Content | Design`).
5. **Alt Durum Çubuğu**: Geçerli proje dosyasını ve kaydedilmemiş değişiklik noktasını, etkin yereli, seçili slaytı, hedef boyutları, geri alma derinliğini ve canlı uyumluluk özetini (`Pass / Warn / Error`) gösterir.

### Klavye Kısayolları

| Eylem | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Geri Al / Yinele | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Kaydet / Farklı Kaydet | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Proje Aç | `Cmd+O` | `Ctrl+O` |
| Varlık Paketini Dışa Aktar | `Cmd+E` | `Ctrl+E` |
| Slayt Ekle / Çoğalt | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Stüdyo Sekmelerini Değiştir (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Yakınlaştır / Uzaklaştır / Sıfırla | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Metin yazma işlemleri Geri Al/Yinele içinde otomatik olarak birleştirilir; böylece `Cmd/Ctrl+Z` tuşuna basmak mantıksal düzenlemeleri akıcı biçimde geri alır.)*

---

## 3. App Store ve Google Play Ekran Görüntüsü Tasarımı

1. **Slaytları yönetin (1–10)**
   - Slayt oluşturmak için **+ Add slide** düğmesine tıklayın (veya `Cmd/Ctrl+N` tuşlarına basın).
   - Sırasını değiştirmek için sol paneldeki herhangi bir slayt kartını sürükleyin; çoğaltmak veya silmek için kart düğmelerini kullanın.
   - Apple App Store, ekran boyutu başına **1–10** ekran görüntüsü kabul eder; Google Play, cihaz türü başına **2–8** ekran görüntüsü önerir.
2. **Uygulama ekran görüntülerini içe aktarın**
   - Bir **PNG / JPG / WebP** ekran görüntüsünü doğrudan orta tuvale sürükleyip bırakın veya alt HUD üzerindeki **Pick Image…** düğmesine tıklayın.
   - Sağdaki **`Content`** sekmesinde ortak varsayılan görsel için **Base screenshot** seçeneğini, etkin dil için ayrı bir yerelleştirilmiş uygulama ekran görüntüsü sağlamak üzere **Locale override** seçeneğini kullanın.
3. **Yerelleştirilmiş metin ve tipografiyi düzenleyin**
   - Üst çubuktaki küre açılır menüsünden etkin mağaza yerelini seçin (ör. `en-US`, `vi`, `ja`).
   - **Badge**, **Headline** (manuel satır sonu için `Enter` tuşuna basın) ve **Subtitle** alanlarını düzenleyin.
   - ShipApp'in CJK, Tayca, Devanagari, Yunanca, Kiril, Arapça ve İbranice için otomatik olarak yerel sistem yazı tiplerini seçmesi adına **`Auto (Multilingual)`** tipografisini tercih edin (önerilir). **Headline Size** değerini kaydırıcıyla ayarlayın.
4. **Arka planları özelleştirin (`Design` sekmesi)**
   - `ColorSelect` seçicilerini kullanarak **Solid**, **Linear Gradient** (açı kaydırıcısı ile) ve **Mesh Glow** stilleri arasında geçiş yapın.
   - **8 arka plan deseninden** herhangi birini uygulayın: `None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split` ve `Glow Grid`.
   - Yerelleştirilmiş metinlerin üzerine yazmadan stili tüm slaytlara kopyalamak için **Apply to All** düğmesine tıklayın.
5. **Yerleşim ve cihaz çerçevesi seçin (`Device` sekmesi)**
   - **8 yerleşimden** birini seçin: `Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right` ve `Hero Peek`.
   - Cihaz çerçevelerini değiştirin (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** veya **Frameless**) ve ölçek, gölge ile X/Y konum kaydırmalarını hassas biçimde ayarlayın.
   - Ayrıca alt HUD'da **sürükleme tutamaçlarını** açıp metin bloklarını veya cihaz çerçevelerini manyetik ortalama kılavuzlarıyla doğrudan tuval üzerinde sürükleyebilirsiniz.

---

## 4. 100+ Şablon, Özel Tasarımlar ve Sürükle-Bırak Katmanlar

<p align="center">
  <img src="../images/tr/studio-templates.png" alt="ShipApp 100+ Şablon Galerisi ve Özel Tasarımlar" width="100%" />
</p>

1. **100 yerleşik ön ayara göz atın ve filtreleyin**
   - Orta mod çubuğundaki **`100+ Presets`** düğmesine (veya sol paneldeki **`Presets (100+)`** sekmesine) tıklayın.
   - **10 kategoriye** göre filtreleyin: `Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food` ve `Minimal & Luxury`.
   - Stilleri hızla daraltmak için arama anahtar kelimelerini **All / Dark / Light** ton seçenekleriyle birleştirin.
2. **Şablonları slaytlara uygulayın veya sürükleyin**
   - Geçerli slayta stil uygulamak için **Apply**, metninizi koruyarak tüm slayt destesine tema uygulamak için **All** düğmesine tıklayın.
   - Herhangi bir şablon kartını doğrudan sol paneldeki bir slayt kartına veya tuval düzenleyicisine sürükleyin.
3. **Özel şablonlar oluşturun ve kaydedin**
   - Ön ayar çubuğuna bir ad girin ve geçerli slayt tasarımınızı yeniden kullanılabilir bir şablon olarak saklamak için **Save Slide Preset** düğmesine tıklayın (hem `.shipapp.json` hem de `~/.config/shipapp/custom_templates.json` dosyalarına kaydedilir).
   - Daha fazla ince ayar yapmak üzere herhangi bir yerleşik ön ayarı **Custom** şablonlarına kopyalamak için özelleştir/çoğalt simgesine tıklayın.
4. **Sürükle-bırak katman öğeleri (`Layers` sekmesi)**
   - **9 katman öğesinden** herhangi birini doğrudan tam tuval koordinatlarına eklemek veya sürüklemek için sağ denetçideki **`Layers`** sekmesini açın: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` ve `ImageSticker` (PNG/JPG/WebP/SVG).
   - Katman metnini, renklerini, genişliğini, opaklığını ve döndürme açısını ayarlayın; öğeleri manyetik ortalama kılavuzlarıyla tuvalde sürükleyin veya kaldırmak için sil düğmesine tıklayın.

---

## 5. Mağaza Önizlemesi — App Store ve Google Play

<p align="center">
  <img src="../images/tr/studio-storefront.png" alt="Simüle Edilmiş App Store ve Google Play Mağaza Önizlemesi" width="100%" />
</p>

1. Tüm ekran görüntüsü serinizin gerçek bir mağaza sayfasında nasıl görüneceğini simüle etmek için orta mod çubuğunda **`App Store`** veya **`Play`** seçeneğine tıklayın.
2. Komşu slaytlar arasındaki görsel ritmi kontrol edin: dönüşümlü arka plan renkleri, başlık uzunluğu dengesi ve küçük resim boyutunda okunabilirlik.
3. O slaytı doğrudan düzenlemeye geri dönmek için simüle edilmiş mağaza galerisindeki herhangi bir ekran görüntüsüne tıklayın.
4. Çevrilmiş galerileri ve **RTL** yerleşimlerini (`ar`, `he`) yan yana incelemek için üst başlık açılır menüsünden etkin mağaza yerelini değiştirin.

---

## 6. Google Play Öne Çıkan Görsel Stüdyosu (`1024 × 500`)

<p align="center">
  <img src="../images/tr/studio-feature-graphic.png" alt="Güvenli Alan Kılavuzlu Google Play Öne Çıkan Görsel Stüdyosu" width="100%" />
</p>

1. **`Feature`** sekmesini açın (`Cmd/Ctrl+2`).
2. **3 afiş yerleşiminden** birini seçin (`Text Left • Phone Right`, `Centered Minimal`, `Phone Left • Text Right`).
3. Etkin mağaza yereli için yerelleştirilmiş **Badge**, **Headline** ve **Tagline** alanlarını düzenleyin.
4. **Show App Icon** ve **Show Phone Preview** seçeneklerini açıp kapatın. Varsayılan olarak telefon önizlemesi otomatik biçimde Slayt 1'i kullanır; isterseniz özel bir ekran görüntüsü bırakın veya seçin.
5. Renkleri/desenleri özelleştirmek için **`Design`** sekmesine geçin veya ekran görüntülerinizle otomatik uyum sağlaması için alttaki **Sync colors from Slide 1** düğmesine tıklayın.
6. Kesik çizgili **Safe-Zone Guide**, başlıkları ve simgeleri Google Play kırpma alanlarından uzak tutmaya yardımcı olur — **yalnızca önizleme amaçlıdır** ve dışa aktarılan dosyalara **asla** dahil edilmez.

<p align="center">
  <img src="../images/tr/output-feature-graphic.png" alt="Dışa Aktarılan Google Play Öne Çıkan Görsel 1024x500" width="80%" />
</p>

---

## 7. Uygulama Simgesi Paketi Oluşturucu

<p align="center">
  <img src="../images/tr/studio-icon-pack.png" alt="Uygulama Simgesi Paketi Oluşturucu ve Mağaza Mockup'ları" width="100%" />
</p>

1. **`Icon`** sekmesini açın (`Cmd/Ctrl+3`).
2. Kare biçimli bir kaynak simge bırakın veya göz atarak seçin (`resvg` aracılığıyla **PNG / JPG / WebP / SVG**) ya da **App Name** ve renklerinizle özelleştirilen yerleşik monogram amblemini koruyun.
3. Simgenizi **5 maske** üzerinde inceleyin: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` ve `Adaptive FG` (%66 güvenli alan).
4. **iOS Home Screen** ve **Google Play Listing** mockup'larındaki gerçek dünya görünümünün yanı sıra **küçük boyut okunabilirlik kontrol** şeridini (`96px`, `64px`, `48px`, `32px`) gözden geçirin.
5. Sağ taraftaki dışa aktarma seçeneklerini ayarlayın:
   - **Flatten alpha for App Store**: `icons/app_store/AppStore_1024x1024.png` dosyasını opak 24-bit RGB PNG olarak dışa aktarır (App Store Connect reddini önler).
   - **Export Xcode `AppIcon.appiconset`**: `Contents.json` ile birlikte 18 farklı boyutta iOS simgesi oluşturur.
   - **Export Android `res/mipmap-*`**: `mdpi` → `xxxhdpi` aralığında `ic_launcher.png`, `ic_launcher_round.png` ve `ic_launcher_foreground.png` dosyalarını oluşturur.
   - Ayrıca `icons/google_play/PlayStore_512x512.png` (32-bit RGBA PNG, `<= 1024 KB`) dosyasını dışa aktarır.

---

## 8. Yerelleştirme (32 Mağaza Yereli), Uyumluluk Kontrolleri ve Dışa Aktarma

<p align="center">
  <img src="../images/tr/studio-export.png" alt="Dışa Aktarma Hedefleri, 32 Mağaza Yereli ve Uyumluluk Kontrolü" width="100%" />
</p>

1. **`Export`** sekmesini açın (`Cmd/Ctrl+4`).
2. **Dışa Aktarma Hedeflerini Seçin (2026 Teknik Özellikleri)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, zorunlu varsayılan), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Telefon Dikey (`1080×1920`, zorunlu), Telefon Yatay (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Standart 2026 varsayılanlarını tek tıkla etkinleştirmek için **Recommended** düğmesine tıklayın.
3. **32'ye kadar Mağaza Yereli ekleyin ve yönetin**:
   - **5 tek tıkla bölgesel paketten** herhangi birine tıklayın: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Veya **32 popüler App Store ve Google Play yereli** arasından tekil etiketlere tıklayın (otomatik **RTL** hizalamalı `ar` ve `he` dahil; ayrıca `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` ve Avrupa/Amerika yerelleri).
   - Her satır slayt başlık kapsamını (ör. `4/4`) ve eşlenen Apple/Google Fastlane kodlarını gösterir.
4. **Mağaza Uyumluluk Kontrolünü inceleyin**:
   - **Launch Readiness** bandını (`Pass / Warn / Error`) kontrol edin ve `All`, `Issues` ile `Pass` arasında filtreleyin.
   - ShipApp; slayt sayılarını, zorunlu cihaz hedeflerini, opak 24-bit RGB kanallarını (alfa kanalı reddi yok), Google Play bayt sınırlarını, Öne Çıkan Görsel boyutlarını ve eksik kaynak yollarını doğrular.
   - Düzenleme yaptıktan sonra istediğiniz zaman **Re-check** düğmesine tıklayın.
5. **Tüm Varlık Paketini Dışa Aktarın**:
   - **Export Full Asset Pack** düğmesine tıklayın (veya `Cmd/Ctrl+E` tuşlarına basın) ve canlı ilerleme çubuğunu takip edin.
   - ShipApp hem **`Standard`** (`app_store/`, `google_play/`, `icons/`), hem **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` ve `store_listings` mevcutsa SEO metin dosyaları), **`validation_report.json`** hem de isteğe bağlı **`<app>_store_assets.zip`** dosyasını oluşturur.
   - Dışa aktarılan dosyaları incelemek için **Reveal Folder** düğmesine tıklayın.

<p align="center">
  <img src="../images/tr/output-screenshots.png" alt="ShipApp Tarafından Dışa Aktarılan Örnek App Store iPhone 6.3 Ekran Görüntüleri" width="100%" />
</p>

---

## 9. AI Studio — ASO/SEO Metni, Çeviri, Tasarım ve Yapay Zeka Arka Planları

<p align="center">
  <img src="../images/tr/studio-ai.png" alt="ShipApp AI Studio Çalışma Alanı" width="100%" />
</p>

Tercih ettiğiniz yapay zeka sağlayıcısını bağlamak ve metin yazarlığı, yerelleştirme, tasarım seçimi ile arka plan görsellerini otomatikleştirmek için **`AI Studio`** sekmesini (`Cmd/Ctrl+5`) açın. *(Tüm ortam değişkenleri ve model ayrıntıları için [AI Entegrasyon Referansı](../AI.md) belgesine bakın.)*

### Adım 1: Sağlayıcı Yapılandırın (Güvenli Yerel Depolama)
- **Sol panel → AI Provider Settings**: `OpenAI`, `Gemini`, `Claude`, `Ollama` (yerel, API anahtarı gerekmez) veya `Custom` (OpenRouter, Groq veya vLLM gibi OpenAI uyumlu herhangi bir uç nokta) seçin.
- **API Key**, **Base URL** ve **Model** bilgilerinizi girin.
- Yalnızca metin destekleyen sağlayıcılar (`Claude`, `Ollama`) için yapay zeka görsel üretimi de istiyorsanız **Image Provider Override** değerini `OpenAI` veya `Gemini` olarak ayarlayın.
- **Save Settings** düğmesine tıklayın — kimlik bilgileri yalnızca `~/.config/shipapp/ai_config.json` dosyasında, Unix üzerinde **`0600`** izinleriyle saklanır. **API anahtarları asla `.shipapp.json` dosyasına yazılmaz.**
- Yeşil `READY` rozetini doğrulamak için **Test Connection** düğmesine tıklayın.

### Adım 2: Uygulama Özetinizi ve Marka Tonunuzu Girin
- **What does your app do?** alanında uygulamanızın temel özelliklerini, hedef kitlesini ve ayırt edici yönlerini açıklayın.
- Bir **Brand Tone** etiketi seçin: `Professional`, `Playful`, `Minimal` veya `Bold`.

### Adım 3: 4 Yapay Zeka İş Akışından Birini Çalıştırın
1. **ASO Copywriter**: etkin yerelde tüm slaytlar ve Öne Çıkan Görsel için rozetleri, başlıkları ve alt başlıkları yeniden yazar; ayrıca SEO mağaza girişi meta verilerini (`store_listings[locale]`, canlı `Play /30 • Short /80 • iOS KW /100` karakter sınırlarıyla) kaydeder.
2. **1-Click Translate & SEO Pack**: bir yerel paketi seçin (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`), ardından tıklayın:
   - Mevcut slaytları, Öne Çıkan Görseli ve SEO girişlerini çevirmek için **Translate**.
   - Doğal SEO metinleri ve kültürel açıdan uyarlanmış yerel bazlı yapay zeka arka planları oluşturmak için **Full SEO Pack** (isteğe bağlı **With AI BG** anahtarını açarak).
3. **AI Design Director**: ShipApp'in **100 yerleşik şablonu** arasından en güçlü eşleşmeyi seçer, uyumlu bir hex renk paleti ve slayt bazlı yerleşimler oluşturur ve bunları **geri alınabilir tek bir adımda** (`Cmd/Ctrl+Z`) uygular.
4. **AI Image Generator**: `Slide BG`, `Feature BG` veya `App Icon` seçin; **`All Locales`** veya **`Only <active_locale>`** (`localized_background_images[locale]`) belirleyin; bir görsel istem girin (arka planların içine metin koymaktan kaçının) ve **Generate & Apply** düğmesine tıklayın. Geri almak için **Clear BG** seçeneğini kullanın.

Oluşturulan tüm SEO meta verileri, tasarım gerekçeleri ve çeviri özetleri hemen **AI Output Preview** panelinde görünür.

---

## 10. Başsız CLI ve CI/CD Otomasyonu

`shipapp` CLI aracını doğrudan betiklerde veya CI/CD işlem hatlarında kullanın:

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

`--layout both` (veya `fastlane`) ile otomatik oluşturulan Fastlane dizinleri:
- **iOS (`deliver`)**: `screenshots_path` değerini `<out>/fastlane/screenshots` olarak ayarlayın.
- **Android (`supply`)**: `metadata_path` değerini `<out>/fastlane/metadata/android` olarak ayarlayın.

---

## 11. MCP Sunucusu (`shipapp-mcp`) ile Otomatik Yayınlama

ShipApp, yapay zeka asistanlarını (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) doğrudan **Google Play Console** ve **Apple App Store Connect**'e bağlayan, **45 araç**, **4 kaynak** ve **4 istem (prompt)** içeren saf Rust başsız **Model Context Protocol (MCP)** stdio sunucusu (`shipapp-mcp` veya `shipapp mcp`) ile birlikte gelir.

### Hızlı Doğrulama
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Güvenli Yayınlama İş Akışı
1. Google Play Service Account JSON dosyanızı (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) ve Apple App Store Connect `.p8` anahtarınızı (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`) yapılandırın.
2. MCP istemci yapılandırmanıza `shipapp-mcp` sunucusunu ekleyin (birebir JSON örnekleri için [MCP Sunucusu Referansı](../MCP.md) belgesine bakın).
3. Her zaman **önce prova çalıştırması (dry-run)** yapın (`dry_run=true`, varsayılan): oluşturulan başlıkları, anahtar kelimeleri, açıklamaları, görsel boyutlarını ve planlanan API çağrılarını inceleyin.
4. Canlı yüklemeyi yalnızca hazır olduğunuzda çalıştırın (`dry_run=false` veya CLI `--live`). Google Play düzenlemeleri varsayılan olarak onaylanmamış durumda kalır (`commit_google_play=false` / `--commit-play` eklemeyin) ve siz açıkça onaylayana kadar Apple App Review gönderimleri taslak olarak (`confirm_submit=false`) tutulur.

---

### İlgili Belgeler
- **[README](../i18n/README.tr.md)** — Proje özeti, 2026 mağaza teknik özellik tablosu ve CI/CD rozetleri.
- **[AI Entegrasyon Referansı](../AI.md)** — 5 yapay zeka sağlayıcısının tamamı, ortam değişkenleri, `ai_config.json` (`0600`) ve CLI bayrakları.
- **[MCP Sunucusu Referansı](../MCP.md)** — Kimlik bilgisi kurulumu, IDE/ajan yapılandırmaları ve 45 aracın tam başvurusu.
