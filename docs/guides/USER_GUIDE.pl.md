# Podręcznik użytkownika ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · **Polski** · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.pl.md) · [Dokumentacja integracji AI](../AI.md) · [Dokumentacja serwera MCP](../MCP.md)

Witamy w ilustrowanym poradniku krok po kroku **ShipApp**. ShipApp to wieloplatformowe studio desktopowe w języku Rust zbudowane z wykorzystaniem **GPUI 0.3 / GPUI Kit 1.2** (wraz z headless CLI oraz **serwerem MCP**), przeznaczone do projektowania, walidacji, tłumaczenia i publikowania zasobów dla **Apple App Store Connect** oraz **Google Play Console** (specyfikacje na 2026 rok).

## Spis treści

1. [Pierwsze kroki i instalacja](#1-pierwsze-kroki-i-instalacja)
2. [Przegląd przestrzeni roboczej i skróty klawiszowe](#2-przegląd-przestrzeni-roboczej-i-skróty-klawiszowe)
3. [Projektowanie zrzutów ekranu dla App Store i Google Play](#3-projektowanie-zrzutów-ekranu-dla-app-store-i-google-play)
4. [100+ szablonów, własne projekty i nakładki typu przeciągnij i upuść](#4-100-szablonów-własne-projekty-i-nakładki-typu-przeciągnij-i-upuść)
5. [Podgląd sklepu — App Store i Google Play](#5-podgląd-sklepu--app-store-i-google-play)
6. [Studio grafiki głównej Google Play (`1024 × 500`)](#6-studio-grafiki-głównej-google-play-1024--500)
7. [Generator pakietu ikon aplikacji](#7-generator-pakietu-ikon-aplikacji)
8. [Lokalizacja (32 języki sklepów), sprawdzanie zgodności i eksport](#8-lokalizacja-32-języki-sklepów-sprawdzanie-zgodności-i-eksport)
9. [Studio AI — teksty ASO/SEO, tłumaczenia, projektowanie i tła AI](#9-studio-ai--teksty-asoseo-tłumaczenia-projektowanie-i-tła-ai)
10. [Headless CLI i automatyzacja CI/CD](#10-headless-cli-i-automatyzacja-cicd)
11. [Automatyczne publikowanie przez serwer MCP (`shipapp-mcp`)](#11-automatyczne-publikowanie-przez-serwer-mcp-shipapp-mcp)

---

## 1. Pierwsze kroki i instalacja

### Opcja A: Pobieranie gotowych wydań
Pobierz archiwum dla swojej platformy z **GitHub Releases** (każde archiwum zawiera zarówno studio/CLI `shipapp`, jak i headless serwer `shipapp-mcp` oraz plik `SHA256SUMS.txt`):
- **macOS (Apple Silicon i Intel)**: `shipapp-<version>-macos-arm64.tar.gz` lub `shipapp-<version>-macos-x64.tar.gz` (zawiera `ShipApp.app` oraz `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` oraz `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` oraz `shipapp-mcp`).

### Opcja B: Kompilacja ze źródeł
Wymagania: toolchain języka Rust (edycja 2024, testowano z `rustc 1.100`).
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

### Pierwsze uruchomienie i pliki projektów
1. **Zmiana języka interfejsu Studio** (20 języków, domyślnie **English**): kliknij znacznik języka (`EN`) w prawym górnym rogu paska nagłówka, aby otworzyć 3-kolumnowe menu wyboru języka. Twój wybór jest automatycznie zapisywany między uruchomieniami.
2. **Przełączanie motywu ciemnego / jasnego**: kliknij ikonę słońca/księżyca w prawym górnym rogu paska nagłówka.
3. **Tworzenie, otwieranie i zapisywanie projektu `.shipapp.json`**:
   - Użyj ikon **Nowy / Otwórz / Zapisz** na pasku nagłówka lub naciśnij `Cmd/Ctrl+O` (Otwórz), `Cmd/Ctrl+S` (Zapisz) i `Cmd/Ctrl+Shift+S` (Zapisz jako).
   - Możesz też utworzyć zlokalizowany projekt startowy bezpośrednio z poziomu CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Przegląd przestrzeni roboczej i skróty klawiszowe

<p align="center">
  <img src="../images/pl/studio-screenshots.png" alt="Przegląd przestrzeni roboczej ShipApp Studio" width="100%" />
</p>

Przestrzeń robocza ShipApp dzieli się na pięć przejrzystych obszarów:
1. **Górny pasek nagłówka**: nazwa aplikacji, przyciski **Cofnij / Ponów**, główne zakładki (**Zrzuty ekranu**, **Baner**, **Ikona**, **Eksport**, **Studio AI**), menu aktywnego **języka treści** (`en-US`), przyciski **Nowy / Otwórz / Zapisz**, wybór **języka interfejsu** (`EN`), przełącznik **motywu** oraz szybki przycisk **Eksport**.
2. **Lewy panel boczny**: przełącza między widokiem `Slajdy (1–10)` (dodawanie, duplikowanie, zmiana kolejności metodą przeciągnij i upuść, usuwanie) oraz szybką paletą `Szablony (100+)`.
3. **Środkowa scena**: podgląd płótna na żywo z przełącznikiem trybów (`Edytor | App Store | Play | 100+ szablonów`), etykietami docelowych urządzeń (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) oraz pływającym paskiem HUD na dole do nawigacji między slajdami, **powiększenia (`Fit / +/-`)**, przełączania uchwytów przeciągania i przycisku **Wybierz obraz…**.
4. **Prawy inspektor**: kontekstowe narzędzia pogrupowane w zakładkach (`Treść | Styl | Warstwy | Sprzęt` w widoku Zrzuty ekranu; `Treść | Styl` w widoku Grafika główna).
5. **Dolny pasek stanu**: wyświetla nazwę bieżącego pliku projektu i kropkę niezapisanych zmian, aktywny język, zaznaczony slajd, docelowe wymiary, głębokość historii cofania oraz podsumowanie zgodności na żywo (`OK / Ostrz. / Błąd`).

### Skróty klawiszowe

| Akcja | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Cofnij / Ponów | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Zapisz / Zapisz jako | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Otwórz projekt | `Cmd+O` | `Ctrl+O` |
| Eksportuj pakiet zasobów | `Cmd+E` | `Ctrl+E` |
| Dodaj / Duplikuj slajd | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Przełączanie zakładek Studio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Powiększ / Pomniejsz / Resetuj | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Wpisywany tekst jest automatycznie grupowany w historii Cofnij/Ponów, dzięki czemu `Cmd/Ctrl+Z` płynnie cofa logiczne fragmenty edycji.)*

---

## 3. Projektowanie zrzutów ekranu dla App Store i Google Play

1. **Zarządzanie slajdami (1–10)**
   - Kliknij **+ Dodaj slajd** (lub naciśnij `Cmd/Ctrl+N`), aby utworzyć nowy slajd.
   - Przeciągnij dowolną kartę slajdu w lewym panelu, aby zmienić kolejność; użyj przycisków na karcie do duplikowania lub usuwania.
   - Apple App Store akceptuje **1–10** zrzutów ekranu na każdy rozmiar wyświetlacza; Google Play zaleca **2–8** zrzutów na typ urządzenia.
2. **Importowanie zrzutów ekranu aplikacji**
   - Przeciągnij i upuść plik **PNG / JPG / WebP** bezpośrednio na środkowe płótno lub kliknij **Wybierz obraz…** w dolnym pasku HUD.
   - W prawej zakładce **`Treść`** użyj pola **Zrzut bazowy** dla współdzielonego obrazu domyślnego lub **Obraz dla języka**, aby podać osobny zlokalizowany zrzut ekranu dla bieżącego języka.
3. **Edycja zlokalizowanych tekstów i typografii**
   - Wybierz aktywny język sklepu z rozwijanego menu z ikoną globusa na pasku nagłówka (np. `en-US`, `vi`, `ja`).
   - Edytuj pola **Odznaka**, **Nagłówek** (naciśnij `Enter`, aby ręcznie przełamać wiersz) oraz **Podtytuł**.
   - Wybierz tryb typografii **`Auto (wielojęzyczny)`** (zalecane), aby ShipApp automatycznie dobrał natywne czcionki systemowe dla pisma CJK, tajskiego, dewanagari, greckiego, cyrylicy, arabskiego i hebrajskiego. Dostosuj **Rozmiar nagłówka** za pomocą suwaka.
4. **Dostosowywanie tła (zakładka `Styl`)**
   - Przełączaj między stylami **Jednolity**, **Gradient liniowy** (z suwakiem kąta) oraz **Poświata Mesh**, korzystając z próbników `ColorSelect`.
   - Zastosuj dowolny z **8 wzorów tła**: `Brak`, `Kropki`, `Paski`, `Kręgi`, `Kule`, `Fala`, `Podział` oraz `Siatka Glow`.
   - Kliknij **Zastosuj do wszystkich**, aby skopiować styl do każdego slajdu bez nadpisywania zlokalizowanych tekstów.
5. **Wybór układu i ramki urządzenia (zakładka `Sprzęt`)**
   - Wybierz jeden z **8 układów**: `Tekst u góry`, `Tekst na dole`, `Wyśrodkowany`, `W lewo`, `W prawo`, `Podział lewo`, `Podział prawo` oraz `Zbliżenie`.
   - Przełączaj ramki urządzeń (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** lub **Bez ramki**) i precyzyjnie ustaw skalę, cień oraz przesunięcie X/Y.
   - Możesz także włączyć **uchwyty przeciągania** w dolnym pasku HUD i przesuwać bloki tekstu lub ramki urządzeń bezpośrednio na płótnie z magnetycznym przyciąganiem do linii środkowych.

---

## 4. 100+ szablonów, własne projekty i nakładki typu przeciągnij i upuść

<p align="center">
  <img src="../images/pl/studio-templates.png" alt="Galeria 100+ szablonów i własnych projektów ShipApp" width="100%" />
</p>

1. **Przeglądanie i filtrowanie 100 wbudowanych szablonów**
   - Kliknij **`100+ szablonów`** na środkowym pasku trybów (lub zakładkę **`Szablony (100+)`** w lewym panelu bocznym).
   - Filtruj według **10 kategorii**: `Fintech`, `Społecznościowe`, `Produktywność`, `AI i Tech`, `E-commerce`, `Zdrowie`, `Gry`, `Edukacja`, `Podróże i jedzenie` oraz `Minimalizm i luksus`.
   - Łącz słowa kluczowe wyszukiwania z przyciskami tonacji **Wszystkie / Ciemny / Jasny**, aby szybko zawęzić listę stylów.
2. **Stosowanie lub przeciąganie szablonów na slajdy**
   - Kliknij **Zastosuj**, aby sformatować bieżący slajd, albo **Do wszystkich**, aby nadać motyw całej serii slajdów z zachowaniem własnych tekstów.
   - Przeciągnij dowolną kartę szablonu bezpośrednio na kartę slajdu w lewym panelu lub na płótno edytora.
3. **Tworzenie i zapisywanie własnych szablonów**
   - Wpisz nazwę na pasku szablonów i kliknij **Zapisz szablon**, aby zachować projekt bieżącego slajdu do ponownego użycia (zapisywany jednocześnie w `.shipapp.json` oraz `~/.config/shipapp/custom_templates.json`).
   - Kliknij ikonę dostosowywania/duplikowania na dowolnym wbudowanym szablonie, aby skopiować go do sekcji **Własne** i dalej modyfikować.
4. **Elementy nakładkowe typu przeciągnij i upuść (zakładka `Warstwy`)**
   - Otwórz zakładkę **`Warstwy`** w prawym inspektorze, aby dodać lub przeciągnąć dowolny z **9 elementów nakładkowych** dokładnie we wskazane współrzędne na płótnie: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` oraz `ImageSticker` (PNG/JPG/WebP/SVG).
   - Dostosuj tekst, kolory, szerokość, krycie i obrót nakładki; przesuwaj elementy na płótnie z magnetycznym przyciąganiem do linii środkowych; lub kliknij ikonę usuwania, aby je usunąć.

---

## 5. Podgląd sklepu — App Store i Google Play

<p align="center">
  <img src="../images/pl/studio-storefront.png" alt="Symulowany podgląd sklepu App Store i Google Play" width="100%" />
</p>

1. Kliknij **`App Store`** lub **`Play`** na środkowym pasku trybów, aby zasymulować wygląd pełnej karuzeli zrzutów ekranu na prawdziwej stronie sklepu.
2. Sprawdź rytm wizualny między sąsiadującymi slajdami: naprzemienne kolory tła, zrównoważoną długość nagłówków oraz czytelność miniaturek.
3. Kliknij dowolny zrzut ekranu w symulowanej galerii sklepu, aby natychmiast przejść z powrotem do edycji tego slajdu.
4. Zmień aktywny język sklepu w górnym menu rozwijanym, aby porównać przetłumaczone galerie oraz układy **RTL** (`ar`, `he`) obok siebie.

---

## 6. Studio grafiki głównej Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/pl/studio-feature-graphic.png" alt="Studio grafiki głównej Google Play z liniami strefy bezpiecznej" width="100%" />
</p>

1. Otwórz zakładkę **`Baner`** (`Cmd/Ctrl+2`).
2. Wybierz jeden z **3 układów banera** (`Tekst lewo • Tel. prawo`, `Minimalny środek`, `Tel. lewo • Tekst prawo`).
3. Edytuj zlokalizowane pola **Odznaka**, **Nagłówek** i **Slogan** dla aktywnego języka sklepu.
4. Przełącz opcje **Pokaż ikonę** oraz **Pokaż telefon**. Domyślnie podgląd w telefonie automatycznie korzysta ze slajdu 1; w razie potrzeby przeciągnij lub wybierz inny zrzut ekranu.
5. Przejdź do zakładki **`Styl`**, aby dostosować kolory i wzory, lub kliknij na dole **Synchronizuj ze slajdu 1**, aby automatycznie dopasować barwy do zrzutów ekranu.
6. Przerywana **linia strefy bezpiecznej** ułatwia utrzymanie nagłówków i ikon poza obszarami przycinanymi przez Google Play — jest widoczna **wyłącznie w podglądzie** i **nigdy** nie trafia do wyeksportowanych plików.

<p align="center">
  <img src="../images/pl/output-feature-graphic.png" alt="Wyeksportowana grafika główna Google Play 1024x500" width="80%" />
</p>

---

## 7. Generator pakietu ikon aplikacji

<p align="center">
  <img src="../images/pl/studio-icon-pack.png" alt="Generator pakietu ikon aplikacji i makiety sklepów" width="100%" />
</p>

1. Otwórz zakładkę **`Ikona`** (`Cmd/Ctrl+3`).
2. Przeciągnij i upuść lub wskaż kwadratowy plik źródłowy ikony (**PNG / JPG / WebP / SVG** przez `resvg`) albo pozostań przy wbudowanym emblemacie z monogramem dostosowanym do **nazwy aplikacji** i kolorów.
3. Sprawdź wygląd ikony w **5 maskach**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` oraz `Adaptive FG` (strefa bezpieczna 66%).
4. Oceń rzeczywistą prezentację na makietach **ekranu głównego iOS** i **strony sklepu Google Play**, a także na pasku **Czytelność małych ikon** (`96px`, `64px`, `48px`, `32px`).
5. Skonfiguruj opcje eksportu po prawej stronie:
   - **Usuń alfa (App Store)**: eksportuje `icons/app_store/AppStore_1024x1024.png` jako nieprzezroczysty 24-bitowy plik RGB PNG (zapobiega odrzuceniu przez App Store Connect).
   - **Eksportuj Xcode `AppIcon.appiconset`**: generuje 18 rozmiarów ikon iOS wraz z plikiem `Contents.json`.
   - **Eksportuj Android `res/mipmap-*`**: generuje pliki `ic_launcher.png`, `ic_launcher_round.png` oraz `ic_launcher_foreground.png` dla gęstości `mdpi` → `xxxhdpi`.
   - Eksportuje również `icons/google_play/PlayStore_512x512.png` (32-bitowy RGBA PNG, `<= 1024 KB`).

---

## 8. Lokalizacja (32 języki sklepów), sprawdzanie zgodności i eksport

<p align="center">
  <img src="../images/pl/studio-export.png" alt="Cele eksportu, 32 języki sklepów i sprawdzanie zgodności" width="100%" />
</p>

1. Otwórz zakładkę **`Eksport`** (`Cmd/Ctrl+4`).
2. **Wybór celów eksportu (specyfikacje na 2026 rok)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, wymagany domyślny), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Telefon pionowo (`1080×1920`, wymagany), Telefon poziomo (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Kliknij **Zalecane**, aby jednym kliknięciem włączyć standardowy zestaw na 2026 rok.
3. **Dodawanie i zarządzanie nawet 32 językami sklepów**:
   - Kliknij dowolny z **5 pakietów regionalnych jednym kliknięciem**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Możesz też wybierać pojedyncze etykiety spośród **32 popularnych języków App Store i Google Play** (w tym `ar` i `he` z automatycznym wyrównaniem **RTL**, a także `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` oraz języki europejskie i amerykańskie).
   - Każdy wiersz pokazuje pokrycie nagłówków slajdów (np. `4/4`) oraz powiązane kody Fastlane dla Apple i Google.
4. **Przegląd raportu zgodności ze sklepami**:
   - Sprawdź pasek **Gotowość do publikacji** (`OK / Ostrz. / Błąd`) i filtruj wyniki według `Wszystkie`, `Problemy` oraz `OK`.
   - ShipApp weryfikuje liczbę slajdów, wymagane rozmiary docelowe, nieprzezroczyste kanały 24-bitowe RGB (brak odrzuceń za kanał alfa), limity rozmiaru plików Google Play, wymiary grafiki głównej oraz brakujące ścieżki źródłowe.
   - Po wprowadzeniu poprawek kliknij **Sprawdź ponownie** w dowolnym momencie.
5. **Eksport pełnego pakietu zasobów**:
   - Kliknij **Eksportuj pełny pakiet** (lub naciśnij `Cmd/Ctrl+E`) i obserwuj pasek postępu na żywo.
   - ShipApp zapisuje jednocześnie układ **`Standard`** (`app_store/`, `google_play/`, `icons/`), układ **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` oraz pliki tekstowe SEO, gdy istnieją `store_listings`), plik **`validation_report.json`** i opcjonalne archiwum **`<app>_store_assets.zip`**.
   - Kliknij **Otwórz folder**, aby obejrzeć wyeksportowane pliki.

<p align="center">
  <img src="../images/pl/output-screenshots.png" alt="Przykładowe zrzuty ekranu App Store iPhone 6.3 wyeksportowane przez ShipApp" width="100%" />
</p>

---

## 9. Studio AI — teksty ASO/SEO, tłumaczenia, projektowanie i tła AI

<p align="center">
  <img src="../images/pl/studio-ai.png" alt="Przestrzeń robocza ShipApp Studio AI" width="100%" />
</p>

Otwórz zakładkę **`Studio AI`** (`Cmd/Ctrl+5`), aby połączyć preferowanego dostawcę AI i zautomatyzować copywriting, lokalizację, dobór szablonów oraz generowanie teł. *(Pełną listę zmiennych środowiskowych i szczegółów dotyczących modeli znajdziesz w [Dokumentacji integracji AI](../AI.md).)*

### Krok 1: Konfiguracja dostawcy (bezpieczny zapis lokalny)
- **Lewy panel → Ustawienia dostawcy AI**: wybierz `OpenAI`, `Gemini`, `Claude`, `Ollama` (lokalny, nie wymaga klucza API) lub `Custom` (dowolny endpoint zgodny z OpenAI, np. OpenRouter, Groq lub vLLM).
- Wprowadź swój **Klucz API**, **Base URL** i **Model**.
- Dla dostawców wyłącznie tekstowych (`Claude`, `Ollama`) ustaw pole **Dostawca obrazów** na `OpenAI` lub `Gemini`, jeśli chcesz także generować grafiki AI.
- Kliknij **Zapisz ustawienia** — dane uwierzytelniające są przechowywane wyłącznie w pliku `~/.config/shipapp/ai_config.json` z uprawnieniami **`0600`** w systemach Unix. **Klucze API nigdy nie są zapisywane w `.shipapp.json`.**
- Kliknij **Testuj połączenie**, aby potwierdzić zieloną etykietę `READY`.

### Krok 2: Opis aplikacji i ton marki
- Opisz kluczowe funkcje aplikacji, grupę docelową i główne wyróżniki w polu **Co robi Twoja aplikacja?**.
- Wybierz etykietę przy **Ton marki**: `Profesjonalny`, `Żartobliwy`, `Minimal` lub `Odważny`.

### Krok 3: Uruchomienie dowolnego z 4 przepływów AI
1. **Copywriter ASO**: przeredagowuje odznaki, nagłówki i podtytuły dla wszystkich slajdów oraz grafiki głównej w aktywnym języku, a także zapisuje metadane SEO karty sklepu (`store_listings[locale]`, pokazując na żywo limity znaków `Play /30 • Short /80 • iOS KW /100`).
2. **Tłumaczenie 1 kliknięciem i pakiet SEO**: wybierz zestaw języków (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`), a następnie kliknij:
   - **Tłumacz**, aby przetłumaczyć istniejące slajdy, grafikę główną i opisy SEO.
   - **Pełny pakiet SEO** (opcjonalnie włącz **Z tłem AI**), aby wygenerować naturalne teksty SEO oraz dopasowane kulturowo tła AI dla każdego języka.
3. **Dyrektor designu AI**: wybiera najlepiej dopasowany projekt spośród **100 wbudowanych szablonów** ShipApp, generuje spójną paletę kolorów hex oraz układy dla poszczególnych slajdów i stosuje całość w **jednym kroku możliwym do cofnięcia** (`Cmd/Ctrl+Z`).
4. **Generator obrazów AI**: wybierz `Tło slajdu`, `Tło banera` lub `Ikona aplikacji`, zaznacz **`Wszystkie języki`** lub **`Tylko <active_locale>`** (`localized_background_images[locale]`), wpisz prompt wizualny (unikaj umieszczania tekstu w tłach) i kliknij **Generuj i zastosuj**. Aby przywrócić poprzedni stan, użyj **Usuń tło**.

Wszystkie wygenerowane metadane SEO, uzasadnienia projektowe i podsumowania tłumaczeń od razu pojawiają się w panelu **Podgląd wyniku AI**.

---

## 10. Headless CLI i automatyzacja CI/CD

Korzystaj z CLI `shipapp` bezpośrednio w skryptach lub potokach CI/CD:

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

Katalogi Fastlane generowane automatycznie przy opcji `--layout both` (lub `fastlane`):
- **iOS (`deliver`)**: ustaw `screenshots_path` na `<out>/fastlane/screenshots`.
- **Android (`supply`)**: ustaw `metadata_path` na `<out>/fastlane/metadata/android`.

---

## 11. Automatyczne publikowanie przez serwer MCP (`shipapp-mcp`)

ShipApp zawiera napisany w czystym języku Rust headless serwer stdio **Model Context Protocol (MCP)** (`shipapp-mcp` lub `shipapp mcp`) z **45 narzędziami**, **4 zasobami** i **4 promptami**, łączący asystentów AI (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) bezpośrednio z **Google Play Console** oraz **Apple App Store Connect**.

### Szybka weryfikacja
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Bezpieczny przepływ publikowania
1. Skonfiguruj plik JSON konta usługi Google Play (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) oraz klucz `.p8` Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Dodaj `shipapp-mcp` do konfiguracji swojego klienta MCP (dokładne fragmenty JSON znajdziesz w [Dokumentacji serwera MCP](../MCP.md)).
3. Zawsze najpierw uruchamiaj **tryb próbny (dry-run)** (`dry_run=true`, domyślnie): sprawdź wygenerowane tytuły, słowa kluczowe, opisy, wymiary obrazów oraz planowane wywołania API.
4. Przesyłanie na żywo wykonuj dopiero po weryfikacji (`dry_run=false` lub flaga CLI `--live`). Edycje w Google Play domyślnie pozostają niezatwierdzone (`commit_google_play=false` / pomiń `--commit-play`), a zgłoszenia do Apple App Review pozostają w stanie szkicu (`confirm_submit=false`), dopóki wyraźnie ich nie potwierdzisz.

---

### Powiązana dokumentacja
- **[README](../i18n/README.pl.md)** — Przegląd projektu, tabela specyfikacji sklepów na 2026 rok i odznaki CI/CD.
- **[Dokumentacja integracji AI](../AI.md)** — Wszystkich 5 dostawców AI, zmienne środowiskowe, `ai_config.json` (`0600`) i flagi CLI.
- **[Dokumentacja serwera MCP](../MCP.md)** — Konfiguracja poświadczeń, ustawienia IDE/agentów oraz pełny opis 45 narzędzi.
