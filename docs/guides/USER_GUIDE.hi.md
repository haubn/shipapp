# ShipApp उपयोगकर्ता मार्गदर्शिका

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · **हिन्दी** · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.hi.md) · [AI एकीकरण संदर्भ](../AI.md) · [MCP सर्वर संदर्भ](../MCP.md)

सचित्र, चरण-दर-चरण **ShipApp उपयोगकर्ता मार्गदर्शिका** में आपका स्वागत है। ShipApp **GPUI 0.3 / GPUI Kit 1.2** के साथ बनाया गया एक क्रॉस-प्लेटफ़ॉर्म Rust डेस्कटॉप स्टूडियो है (साथ में हेडलेस CLI और **MCP सर्वर**), जिसे **Apple App Store Connect** और **Google Play Console** के एसेट (2026 के विनिर्देशों) को डिज़ाइन, सत्यापित, अनुवादित और प्रकाशित करने के लिए तैयार किया गया है।

## विषय-सूची

1. [शुरुआत और इंस्टॉलेशन](#1-शुरुआत-और-इंस्टॉलेशन)
2. [वर्कस्पेस अवलोकन और कीबोर्ड शॉर्टकट](#2-वर्कस्पेस-अवलोकन-और-कीबोर्ड-शॉर्टकट)
3. [App Store और Google Play स्क्रीनशॉट डिज़ाइन करना](#3-app-store-और-google-play-स्क्रीनशॉट-डिज़ाइन-करना)
4. [100+ टेम्प्लेट, कस्टम डिज़ाइन और ड्रैग-एंड-ड्रॉप ओवरले](#4-100-टेम्प्लेट-कस्टम-डिज़ाइन-और-ड्रैग-एंड-ड्रॉप-ओवरले)
5. [स्टोरफ़्रंट प्रीव्यू — App Store और Google Play](#5-स्टोरफ़्रंट-प्रीव्यू--app-store-और-google-play)
6. [Google Play फ़ीचर ग्राफ़िक स्टूडियो (`1024 × 500`)](#6-google-play-फ़ीचर-ग्राफ़िक-स्टूडियो-1024--500)
7. [ऐप आइकन पैक जनरेटर](#7-ऐप-आइकन-पैक-जनरेटर)
8. [स्थानीयकरण (32 स्टोर लोकेल), अनुपालन जाँच और एक्सपोर्ट](#8-स्थानीयकरण-32-स्टोर-लोकेल-अनुपालन-जाँच-और-एक्सपोर्ट)
9. [AI स्टूडियो — ASO/SEO कॉपी, अनुवाद, डिज़ाइन और AI बैकग्राउंड](#9-ai-स्टूडियो--asoseo-कॉपी-अनुवाद-डिज़ाइन-और-ai-बैकग्राउंड)
10. [हेडलेस CLI और CI/CD ऑटोमेशन](#10-हेडलेस-cli-और-cicd-ऑटोमेशन)
11. [MCP सर्वर (`shipapp-mcp`) के साथ ऑटो-पब्लिशिंग](#11-mcp-सर्वर-shipapp-mcp-के-साथ-ऑटो-पब्लिशिंग)

---

## 1. शुरुआत और इंस्टॉलेशन

### विकल्प A: प्रीबिल्ट रिलीज़ डाउनलोड करें
**GitHub Releases** से अपने प्लेटफ़ॉर्म के लिए आर्काइव डाउनलोड करें (प्रत्येक आर्काइव में `shipapp` स्टूडियो/CLI, हेडलेस `shipapp-mcp` सर्वर और `SHA256SUMS.txt` शामिल होते हैं):
- **macOS (Apple Silicon और Intel)**: `shipapp-<version>-macos-arm64.tar.gz` या `shipapp-<version>-macos-x64.tar.gz` (`ShipApp.app` और `shipapp-mcp` शामिल)।
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` और `shipapp-mcp.exe`)।
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` और `shipapp-mcp`)।

### विकल्प B: सोर्स कोड से बिल्ड करें
आवश्यकताएँ: Rust टूलचेन (edition 2024, `rustc 1.100` के साथ जाँचा गया)।
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: `xcode-select --install`
- **Windows**: Visual Studio C++ Build Tools (*Desktop development with C++*)।

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### पहली बार लॉन्च करना और प्रोजेक्ट फ़ाइलें
1. **स्टूडियो UI भाषा बदलें** (20 भाषाएँ, **English** डिफ़ॉल्ट): 3-कॉलम भाषा पॉपओवर खोलने के लिए ऊपरी-दाएँ हेडर बार में भाषा बैज (`EN`) पर क्लिक करें। आपका चयन रीस्टार्ट के बाद भी अपने-आप सहेजा रहता है।
2. **डार्क / लाइट थीम टॉगल करें**: ऊपरी-दाएँ हेडर बार में सूर्य/चंद्रमा आइकन पर क्लिक करें।
3. **`.shipapp.json` प्रोजेक्ट बनाएँ, खोलें या सहेजें**:
   - हेडर बार में **New / Open / Save** आइकन का उपयोग करें या `Cmd/Ctrl+O` (खोलें), `Cmd/Ctrl+S` (सहेजें) और `Cmd/Ctrl+Shift+S` (नए नाम से सहेजें) दबाएँ।
   - आप सीधे CLI से भी स्थानीयकृत स्टार्टर प्रोजेक्ट शुरू कर सकते हैं:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. वर्कस्पेस अवलोकन और कीबोर्ड शॉर्टकट

<p align="center">
  <img src="../images/hi/studio-screenshots.png" alt="ShipApp स्टूडियो वर्कस्पेस अवलोकन" width="100%" />
</p>

ShipApp वर्कस्पेस पाँच स्पष्ट क्षेत्रों में व्यवस्थित है:
1. **शीर्ष हेडर बार**: ऐप शीर्षक, **Undo / Redo** बटन, मुख्य टैब (**Screenshots**, **Feature**, **Icon**, **Export**, **AI Studio**), सक्रिय **Content Locale** पॉपओवर (`en-US`), **New / Open / Save** बटन, **UI Language** चयनकर्ता (`EN`), **Theme** टॉगल और त्वरित **Export** बटन।
2. **बायाँ रेल (Left Rail)**: `Slides (1–10)` (जोड़ें, डुप्लीकेट करें, ड्रैग-एंड-ड्रॉप से क्रम बदलें, हटाएँ) और `Presets (100+)` क्विक पैलेट के बीच स्विच करता है।
3. **केंद्रीय स्टेज (Center Stage)**: मोड स्विचर (`Editor | App Store | Play | 100+ Presets`), डिवाइस टार्गेट चिप्स (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`), और स्लाइड नेविगेशन, **Zoom (`Fit / +/-`)**, ड्रैग-हैंडल टॉगल और **Pick Image…** के लिए एक फ़्लोटिंग निचला HUD।
4. **दायाँ इंस्पेक्टर (Right Inspector)**: संदर्भ-संवेदनशील नियंत्रण जो टैब में व्यवस्थित हैं (Screenshots पर `Content | Design | Layers | Device`; Feature Graphic पर `Content | Design`)।
5. **निचला स्टेटस बार (Bottom Status Bar)**: वर्तमान प्रोजेक्ट फ़ाइल और अनसेव्ड डॉट, सक्रिय लोकेल, चयनित स्लाइड, टार्गेट आयाम, अनडू डेप्थ और लाइव अनुपालन सारांश (`Pass / Warn / Error`) प्रदर्शित करता है।

### कीबोर्ड शॉर्टकट

| क्रिया | macOS | Windows / Linux |
| :--- | :--- | :--- |
| अनडू / रीडू (Undo / Redo) | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| सहेजें / नए नाम से सहेजें | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| प्रोजेक्ट खोलें | `Cmd+O` | `Ctrl+O` |
| एसेट पैक एक्सपोर्ट करें | `Cmd+E` | `Ctrl+E` |
| स्लाइड जोड़ें / डुप्लीकेट करें | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| स्टूडियो टैब स्विच करें (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| ज़ूम इन / आउट / रीसेट | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(टेक्स्ट टाइपिंग को अनडू/रीडू के भीतर स्वचालित रूप से समूहीकृत (coalesce) किया जाता है ताकि `Cmd/Ctrl+Z` दबाने पर तार्किक संपादन आसानी से पूर्ववत हो सकें।)*

---

## 3. App Store और Google Play स्क्रीनशॉट डिज़ाइन करना

1. **स्लाइड प्रबंधित करें (1–10)**
   - स्लाइड बनाने के लिए **+ Add slide** पर क्लिक करें (या `Cmd/Ctrl+N` दबाएँ)।
   - क्रम बदलने के लिए बाएँ रेल में किसी भी स्लाइड कार्ड को ड्रैग करें; डुप्लीकेट करने या हटाने के लिए कार्ड के बटन उपयोग करें।
   - Apple App Store प्रति डिस्प्ले आकार **1–10** स्क्रीनशॉट स्वीकार करता है; Google Play प्रति डिवाइस प्रकार **2–8** स्क्रीनशॉट की अनुशंसा करता है।
2. **ऐप स्क्रीनशॉट इम्पोर्ट करें**
   - **PNG / JPG / WebP** स्क्रीनशॉट को सीधे केंद्रीय कैनवास पर ड्रैग और ड्रॉप करें, या निचले HUD में **Pick Image…** पर क्लिक करें।
   - दाएँ **`Content`** टैब में, साझा डिफ़ॉल्ट इमेज के लिए **Base screenshot** का उपयोग करें, या सक्रिय भाषा के लिए अलग स्थानीयकृत ऐप स्क्रीनशॉट देने हेतु **Locale override** का उपयोग करें।
3. **स्थानीयकृत कॉपी और टाइपोग्राफ़ी संपादित करें**
   - हेडर ग्लोब ड्रॉपडाउन से सक्रिय स्टोर लोकेल चुनें (जैसे `en-US`, `vi`, `ja`)।
   - **Badge**, **Headline** (मैनुअल लाइन ब्रेक के लिए `Enter` दबाएँ) और **Subtitle** संपादित करें।
   - **`Auto (Multilingual)`** टाइपोग्राफ़ी चुनें (अनुशंसित) ताकि ShipApp CJK, थाई, देवनागरी, ग्रीक, सिरिलिक, अरबी और हिब्रू के लिए स्वचालित रूप से नेटिव सिस्टम फ़ॉन्ट चुन सके। स्लाइडर से **Headline Size** समायोजित करें।
4. **बैकग्राउंड कस्टमाइज़ करें (`Design` टैब)**
   - `ColorSelect` पिकर का उपयोग करके **Solid**, **Linear Gradient** (कोण स्लाइडर सहित) और **Mesh Glow** शैलियों के बीच स्विच करें।
   - **8 बैकग्राउंड पैटर्न** में से कोई भी लागू करें: `None`, `Dots`, `Stripes`, `Rings`, `Orbs`, `Wave`, `Split` और `Glow Grid`।
   - स्थानीयकृत टेक्स्ट को बदले बिना हर स्लाइड पर स्टाइलिंग कॉपी करने के लिए **Apply to All** पर क्लिक करें।
5. **लेआउट और डिवाइस फ़्रेम चुनें (`Device` टैब)**
   - **8 लेआउट** में से चुनें: `Text Top`, `Text Bottom`, `Centered`, `Tilt Left`, `Tilt Right`, `Split Left`, `Split Right` और `Hero Peek`।
   - डिवाइस फ़्रेम बदलें (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet**, या **Frameless**) और स्केल, शैडो व X/Y ऑफ़सेट को बारीकी से समायोजित करें।
   - आप निचले HUD में **ड्रैग हैंडल** टॉगल करके मैग्नेटिक सेंटर-स्नैप गाइड के साथ टेक्स्ट ब्लॉक या डिवाइस फ़्रेम को सीधे कैनवास पर ड्रैग कर सकते हैं।

---

## 4. 100+ टेम्प्लेट, कस्टम डिज़ाइन और ड्रैग-एंड-ड्रॉप ओवरले

<p align="center">
  <img src="../images/hi/studio-templates.png" alt="ShipApp 100+ टेम्प्लेट गैलरी और कस्टम डिज़ाइन" width="100%" />
</p>

1. **100 बिल्ट-इन प्रीसेट ब्राउज़ और फ़िल्टर करें**
   - केंद्र मोड बार में **`100+ Presets`** पर (या बाएँ रेल में **`Presets (100+)`** टैब पर) क्लिक करें।
   - **10 श्रेणियों** के अनुसार फ़िल्टर करें: `Fintech`, `Social`, `Productivity`, `AI & Tech`, `E-Commerce`, `Health`, `Gaming`, `Education`, `Travel & Food` और `Minimal & Luxury`।
   - शैलियों को तेज़ी से छाँटने के लिए खोज कीवर्ड को **All / Dark / Light** टोन पिल के साथ संयोजित करें।
2. **स्लाइड पर टेम्प्लेट लागू करें या ड्रैग करें**
   - वर्तमान स्लाइड को स्टाइल करने के लिए **Apply** पर क्लिक करें, या अपना टेक्स्ट बरकरार रखते हुए पूरे स्लाइड डेक को थीम देने के लिए **All** पर क्लिक करें।
   - किसी भी टेम्प्लेट कार्ड को सीधे बाएँ रेल में किसी स्लाइड कार्ड पर या कैनवास एडिटर पर ड्रैग करें।
3. **कस्टम टेम्प्लेट बनाएँ और सहेजें**
   - प्रीसेट बार में एक नाम दर्ज करें और अपनी वर्तमान स्लाइड डिज़ाइन को दोबारा उपयोग करने योग्य टेम्प्लेट के रूप में सहेजने के लिए **Save Slide Preset** पर क्लिक करें (`.shipapp.json` और `~/.config/shipapp/custom_templates.json` दोनों में सहेजा जाता है)।
   - आगे बदलाव करने के लिए किसी भी बिल्ट-इन प्रीसेट को **Custom** टेम्प्लेट में कॉपी करने हेतु कस्टमाइज़/डुप्लीकेट आइकन पर क्लिक करें।
4. **ड्रैग-एंड-ड्रॉप ओवरले एलिमेंट (`Layers` टैब)**
   - **9 ओवरले एलिमेंट** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, और `ImageSticker` — PNG/JPG/WebP/SVG) में से किसी को भी सीधे सटीक कैनवास कोऑर्डिनेट पर जोड़ने या ड्रैग करने के लिए दाएँ इंस्पेक्टर में **`Layers`** टैब खोलें।
   - ओवरले टेक्स्ट, रंग, चौड़ाई, अपारदर्शिता (opacity) और रोटेशन समायोजित करें; मैग्नेटिक सेंटर-स्नैप गाइड के साथ कैनवास पर एलिमेंट ड्रैग करें; या हटाने के लिए डिलीट पर क्लिक करें।

---

## 5. स्टोरफ़्रंट प्रीव्यू — App Store और Google Play

<p align="center">
  <img src="../images/hi/studio-storefront.png" alt="सिम्युलेटेड App Store और Google Play स्टोरफ़्रंट प्रीव्यू" width="100%" />
</p>

1. यह देखने के लिए कि आपका पूरा स्क्रीनशॉट कैरोसेल असली स्टोर लिस्टिंग पेज पर कैसा दिखाई देता है, केंद्र मोड बार में **`App Store`** या **`Play`** पर क्लिक करें।
2. आसपास की स्लाइड में विज़ुअल संतुलन जाँचें: बदलते बैकग्राउंड रंग, हेडलाइन की लंबाई का संतुलन और थंबनेल आकार में पठनीयता।
3. उस स्लाइड को तुरंत संपादित करने के लिए सिम्युलेटेड स्टोरफ़्रंट गैलरी में किसी भी स्क्रीनशॉट पर क्लिक करें।
4. अनूदित गैलरियों और **RTL** लेआउट (`ar`, `he`) को अगल-बगल देखने के लिए शीर्ष हेडर ड्रॉपडाउन में सक्रिय स्टोर लोकेल बदलें।

---

## 6. Google Play फ़ीचर ग्राफ़िक स्टूडियो (`1024 × 500`)

<p align="center">
  <img src="../images/hi/studio-feature-graphic.png" alt="सेफ़-ज़ोन गाइड के साथ Google Play फ़ीचर ग्राफ़िक स्टूडियो" width="100%" />
</p>

1. **`Feature`** टैब (`Cmd/Ctrl+2`) खोलें।
2. **3 बैनर लेआउट** में से एक चुनें (`Text Left • Phone Right`, `Centered Minimal`, `Phone Left • Text Right`)।
3. सक्रिय स्टोर लोकेल के लिए स्थानीयकृत **Badge**, **Headline** और **Tagline** संपादित करें।
4. **Show App Icon** और **Show Phone Preview** टॉगल करें। डिफ़ॉल्ट रूप से, फ़ोन प्रीव्यू अपने-आप Slide 1 का उपयोग करता है; चाहें तो कस्टम स्क्रीनशॉट ड्रॉप करें या चुनें।
5. रंग/पैटर्न कस्टमाइज़ करने के लिए **`Design`** टैब पर स्विच करें, या अपने स्क्रीनशॉट से अपने-आप मेल खाने के लिए नीचे **Sync colors from Slide 1** पर क्लिक करें।
6. डैश्ड **Safe-Zone Guide** हेडलाइन और आइकन को Google Play क्रॉपिंग क्षेत्रों से दूर रखने में मदद करता है — यह **केवल प्रीव्यू के लिए** है और एक्सपोर्ट की गई फ़ाइलों में **कभी भी** शामिल नहीं होता।

<p align="center">
  <img src="../images/hi/output-feature-graphic.png" alt="एक्सपोर्ट किया गया Google Play फ़ीचर ग्राफ़िक 1024x500" width="80%" />
</p>

---

## 7. ऐप आइकन पैक जनरेटर

<p align="center">
  <img src="../images/hi/studio-icon-pack.png" alt="ऐप आइकन पैक जनरेटर और स्टोर मॉकअप" width="100%" />
</p>

1. **`Icon`** टैब (`Cmd/Ctrl+3`) खोलें।
2. एक वर्गाकार सोर्स आइकन (**PNG / JPG / WebP / SVG**, `resvg` के ज़रिए) ड्रॉप करें या ब्राउज़ करके चुनें, या अपने **App Name** और रंगों के साथ बिल्ट-इन मोनोग्राम एम्बलम रखें।
3. अपने आइकन को **5 मास्क** पर जाँचें: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` और `Adaptive FG` (66% सेफ़ ज़ोन)।
4. **iOS Home Screen** और **Google Play Listing** मॉकअप में वास्तविक प्लेसमेंट देखें, साथ ही **छोटे आकार की पठनीयता जाँच** स्ट्रिप (`96px`, `64px`, `48px`, `32px`) की समीक्षा करें।
5. दाईं ओर एक्सपोर्ट विकल्प टॉगल करें:
   - **Flatten alpha for App Store**: `icons/app_store/AppStore_1024x1024.png` को अपारदर्शी 24-बिट RGB PNG के रूप में एक्सपोर्ट करता है (App Store Connect अस्वीकृति को रोकता है)।
   - **Export Xcode `AppIcon.appiconset`**: `Contents.json` के साथ 18 आकारों के iOS आइकन जनरेट करता है।
   - **Export Android `res/mipmap-*`**: `mdpi` → `xxxhdpi` के लिए `ic_launcher.png`, `ic_launcher_round.png` और `ic_launcher_foreground.png` जनरेट करता है।
   - साथ ही `icons/google_play/PlayStore_512x512.png` (32-बिट RGBA PNG, `<= 1024 KB`) भी एक्सपोर्ट करता है।

---

## 8. स्थानीयकरण (32 स्टोर लोकेल), अनुपालन जाँच और एक्सपोर्ट

<p align="center">
  <img src="../images/hi/studio-export.png" alt="एक्सपोर्ट टार्गेट, 32 स्टोर लोकेल और अनुपालन जाँच" width="100%" />
</p>

1. **`Export`** टैब (`Cmd/Ctrl+4`) खोलें।
2. **एक्सपोर्ट टार्गेट चुनें (2026 विनिर्देश)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, अनिवार्य डिफ़ॉल्ट), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`)।
   - **Google Play Console**: फ़ोन पोर्ट्रेट (`1080×1920`, अनिवार्य), फ़ोन लैंडस्केप (`1920×1080`), टैबलेट `7"` (`1200×1920`), टैबलेट `10"` (`1600×2560`)।
   - एक क्लिक में मानक 2026 डिफ़ॉल्ट सक्षम करने के लिए **Recommended** पर क्लिक करें।
3. **अधिकतम 32 स्टोर लोकेल जोड़ें और प्रबंधित करें**:
   - **5 एक-क्लिक रीजनल पैक** में से किसी पर क्लिक करें: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`।
   - या **32 लोकप्रिय App Store और Google Play लोकेल** में से अलग-अलग चिप्स पर क्लिक करें (जिनमें स्वचालित **RTL** अलाइनमेंट के साथ `ar` और `he`, साथ ही `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` और यूरोपीय/अमेरिकी लोकेल शामिल हैं)।
   - प्रत्येक पंक्ति स्लाइड हेडलाइन कवरेज (जैसे `4/4`) और मैप किए गए Apple/Google Fastlane कोड दिखाती है।
4. **स्टोर अनुपालन जाँच की समीक्षा करें**:
   - **Launch Readiness** बैनर (`Pass / Warn / Error`) की जाँच करें और `All`, `Issues` व `Pass` के बीच फ़िल्टर करें।
   - ShipApp स्लाइड संख्या, अनिवार्य डिवाइस टार्गेट, अपारदर्शी 24-बिट RGB चैनल (शून्य अल्फ़ा अस्वीकृति), Google Play बाइट सीमाएँ, फ़ीचर ग्राफ़िक आयाम और अनुपस्थित सोर्स पथों को सत्यापित करता है।
   - बदलाव करने के बाद किसी भी समय **Re-check** पर क्लिक करें।
5. **पूरा एसेट पैक एक्सपोर्ट करें**:
   - **Export Full Asset Pack** पर क्लिक करें (या `Cmd/Ctrl+E` दबाएँ) और लाइव प्रोग्रेस बार देखें।
   - ShipApp **`Standard`** (`app_store/`, `google_play/`, `icons/`), **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` और `store_listings` मौजूद होने पर SEO टेक्स्ट फ़ाइलें), **`validation_report.json`** और एक वैकल्पिक **`<app>_store_assets.zip`** लिखता है।
   - एक्सपोर्ट की गई फ़ाइलों को देखने के लिए **Reveal Folder** पर क्लिक करें।

<p align="center">
  <img src="../images/hi/output-screenshots.png" alt="ShipApp द्वारा एक्सपोर्ट किए गए सैंपल App Store iPhone 6.3 स्क्रीनशॉट" width="100%" />
</p>

---

## 9. AI स्टूडियो — ASO/SEO कॉपी, अनुवाद, डिज़ाइन और AI बैकग्राउंड

<p align="center">
  <img src="../images/hi/studio-ai.png" alt="ShipApp AI स्टूडियो वर्कस्पेस" width="100%" />
</p>

अपना पसंदीदा AI प्रदाता कनेक्ट करने और कॉपीराइटिंग, स्थानीयकरण, डिज़ाइन चयन व बैकग्राउंड आर्टवर्क को स्वचालित करने के लिए **`AI Studio`** टैब (`Cmd/Ctrl+5`) खोलें। *(संपूर्ण एनवायरनमेंट वेरिएबल और मॉडल विवरण के लिए [AI एकीकरण संदर्भ](../AI.md) देखें।)*

### चरण 1: प्रदाता कॉन्फ़िगर करें (सुरक्षित लोकल स्टोरेज)
- **बायाँ पैनल → AI Provider Settings**: `OpenAI`, `Gemini`, `Claude`, `Ollama` (लोकल, कोई API कुंजी आवश्यक नहीं), या `Custom` (कोई भी OpenAI-संगत एंडपॉइंट जैसे OpenRouter, Groq, या vLLM) चुनें।
- अपनी **API Key**, **Base URL** और **Model** दर्ज करें।
- केवल टेक्स्ट वाले प्रदाताओं (`Claude`, `Ollama`) के लिए, यदि आप AI इमेज जनरेशन भी चाहते हैं तो **Image Provider Override** को `OpenAI` या `Gemini` पर सेट करें।
- **Save Settings** पर क्लिक करें — क्रेडेंशियल केवल `~/.config/shipapp/ai_config.json` में Unix पर **`0600`** अनुमतियों के साथ सहेजे जाते हैं। **API कुंजियाँ कभी भी `.shipapp.json` में नहीं लिखी जाती हैं।**
- हरे `READY` बैज की पुष्टि करने के लिए **Test Connection** पर क्लिक करें।

### चरण 2: अपना ऐप ब्रीफ़ और ब्रांड टोन भरें
- **What does your app do?** में अपने ऐप की मुख्य विशेषताओं, लक्षित दर्शकों और प्रमुख खूबियों का वर्णन करें।
- एक **Brand Tone** चिप चुनें: `Professional`, `Playful`, `Minimal`, या `Bold`।

### चरण 3: 4 AI वर्कफ़्लो में से कोई भी चलाएँ
1. **ASO Copywriter**: सक्रिय लोकेल में सभी स्लाइड और फ़ीचर ग्राफ़िक के बैज, हेडलाइन व सबटाइटल को फिर से लिखता है, और SEO स्टोर लिस्टिंग मेटाडेटा (`store_listings[locale]`, लाइव `Play /30 • Short /80 • iOS KW /100` अक्षर सीमाओं सहित) सहेजता है।
2. **1-Click Translate & SEO Pack**: एक लोकेल पैक चुनें (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`), फिर क्लिक करें:
   - **Translate**: मौजूदा स्लाइड, फ़ीचर ग्राफ़िक और SEO लिस्टिंग का अनुवाद करने के लिए।
   - **Full SEO Pack** (वैकल्पिक रूप से **With AI BG** टॉगल करें): नेटिव SEO कॉपी और सांस्कृतिक रूप से अनुकूल प्रति-लोकेल AI बैकग्राउंड बनाने के लिए।
3. **AI Design Director**: ShipApp के **100 बिल्ट-इन टेम्प्लेट** में से सबसे उपयुक्त विकल्प चुनता है, एक सुसंगत हेक्स पैलेट और प्रति-स्लाइड लेआउट तैयार करता है, और उन्हें **एक अनडू करने योग्य चरण** (`Cmd/Ctrl+Z`) में लागू करता है।
4. **AI Image Generator**: `Slide BG`, `Feature BG`, या `App Icon` चुनें, **`All Locales`** या **`Only <active_locale>`** (`localized_background_images[locale]`) चुनें, विज़ुअल प्रॉम्प्ट दर्ज करें (बैकग्राउंड में टेक्स्ट डालने से बचें), और **Generate & Apply** पर क्लिक करें। वापस लौटने के लिए **Clear BG** उपयोग करें।

सभी जनरेट किए गए SEO मेटाडेटा, डिज़ाइन तर्क और अनुवाद सारांश तुरंत **AI Output Preview** पैनल में दिखाई देते हैं।

---

## 10. हेडलेस CLI और CI/CD ऑटोमेशन

स्क्रिप्ट या CI/CD पाइपलाइन में सीधे `shipapp` CLI का उपयोग करें:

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

`--layout both` (या `fastlane`) के साथ स्वचालित रूप से जनरेट होने वाली Fastlane निर्देशिकाएँ:
- **iOS (`deliver`)**: `screenshots_path` को `<out>/fastlane/screenshots` पर सेट करें।
- **Android (`supply`)**: `metadata_path` को `<out>/fastlane/metadata/android` पर सेट करें।

---

## 11. MCP सर्वर (`shipapp-mcp`) के साथ ऑटो-पब्लिशिंग

ShipApp एक प्योर-Rust हेडलेस **Model Context Protocol (MCP)** stdio सर्वर (`shipapp-mcp` या `shipapp mcp`) प्रदान करता है जिसमें **45 टूल**, **4 रिसोर्स** और **4 प्रॉम्प्ट** हैं, जो AI असिस्टेंट (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) को सीधे **Google Play Console** और **Apple App Store Connect** से जोड़ते हैं।

### त्वरित सत्यापन
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### सुरक्षित प्रकाशन वर्कफ़्लो
1. अपना Google Play Service Account JSON (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) और Apple App Store Connect `.p8` कुंजी (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`) कॉन्फ़िगर करें।
2. अपने MCP क्लाइंट कॉन्फ़िगरेशन में `shipapp-mcp` जोड़ें (सटीक JSON स्निपेट के लिए [MCP सर्वर संदर्भ](../MCP.md) देखें)।
3. हमेशा **पहले ड्राई-रन** चलाएँ (`dry_run=true`, डिफ़ॉल्ट): जनरेट किए गए शीर्षक, कीवर्ड, विवरण, इमेज आयाम और नियोजित API कॉल की समीक्षा करें।
4. तैयार होने पर ही लाइव अपलोड चलाएँ (`dry_run=false` या CLI `--live`)। Google Play एडिट्स डिफ़ॉल्ट रूप से अनकमिटेड रहते हैं (`commit_google_play=false` / `--commit-play` न लगाएँ), और जब तक आप स्पष्ट रूप से पुष्टि न करें, Apple App Review सबमिशन ड्राफ़्ट (`confirm_submit=false`) ही बने रहते हैं।

---

### संबंधित दस्तावेज़
- **[README](../i18n/README.hi.md)** — प्रोजेक्ट अवलोकन, 2026 स्टोर विनिर्देश तालिका और CI/CD बैज।
- **[AI एकीकरण संदर्भ](../AI.md)** — सभी 5 AI प्रदाता, एनवायरनमेंट वेरिएबल, `ai_config.json` (`0600`) और CLI फ़्लैग।
- **[MCP सर्वर संदर्भ](../MCP.md)** — क्रेडेंशियल सेटअप, IDE/एजेंट कॉन्फ़िगरेशन और संपूर्ण 45-टूल संदर्भ।
