# ShipApp-gebruikershandleiding

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · **Nederlands** · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.nl.md) · [AI-integratiereferentie](../AI.md) · [MCP-serverreferentie](../MCP.md)

Welkom bij de geïllustreerde stapsgewijze **ShipApp-gebruikershandleiding**. ShipApp is een cross-platform Rust-desktopstudio gebouwd met **GPUI 0.3 / GPUI Kit 1.2** (inclusief een headless CLI en **MCP-server**) voor het ontwerpen, valideren, vertalen en publiceren van assets voor **Apple App Store Connect** en **Google Play Console** (specificaties van 2026).

## Inhoudsopgave

1. [Aan de slag & installatie](#1-aan-de-slag--installatie)
2. [Overzicht van de werkruimte & sneltoetsen](#2-overzicht-van-de-werkruimte--sneltoetsen)
3. [Screenshots ontwerpen voor App Store & Google Play](#3-screenshots-ontwerpen-voor-app-store--google-play)
4. [100+ sjablonen, eigen ontwerpen & overlays met slepen en neerzetten](#4-100-sjablonen-eigen-ontwerpen--overlays-met-slepen-en-neerzetten)
5. [Winkelvoorbeeld — App Store & Google Play](#5-winkelvoorbeeld--app-store--google-play)
6. [Google Play Feature Graphic Studio (`1024 × 500`)](#6-google-play-feature-graphic-studio-1024--500)
7. [Generator voor app-icoonpakketten](#7-generator-voor-app-icoonpakketten)
8. [Lokalisatie (32 winkellocales), nalevingscontroles & exporteren](#8-lokalisatie-32-winkellocales-nalevingscontroles--exporteren)
9. [AI Studio — ASO/SEO-teksten, vertaling, ontwerp & AI-achtergronden](#9-ai-studio--asoseo-teksten-vertaling-ontwerp--ai-achtergronden)
10. [Headless CLI & CI/CD-automatisering](#10-headless-cli--cicd-automatisering)
11. [Automatisch publiceren met MCP-server (`shipapp-mcp`)](#11-automatisch-publiceren-met-mcp-server-shipapp-mcp)

---

## 1. Aan de slag & installatie

### Optie A: Vooraf gebouwde releases downloaden
Download het archief voor jouw platform via **GitHub Releases** (elk archief bevat zowel de `shipapp` Studio/CLI als de headless `shipapp-mcp`-server, plus `SHA256SUMS.txt`):
- **macOS (Apple Silicon & Intel)**: `shipapp-<version>-macos-arm64.tar.gz` of `shipapp-<version>-macos-x64.tar.gz` (bevat `ShipApp.app` en `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` en `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` en `shipapp-mcp`).

### Optie B: Bouwen vanuit de broncode
Vereisten: Rust-toolchain (editie 2024, getest met `rustc 1.100`).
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

### Eerste keer starten & projectbestanden
1. **De UI-taal van Studio wisselen** (20 talen, standaard **English**): klik op de taalbadge (`EN`) rechtsboven in de kopbalk om het taalmenu met 3 kolommen te openen. Je keuze blijft automatisch bewaard na het herstarten.
2. **Schakelen tussen donker en licht thema**: klik op het zon-/maanpictogram rechtsboven in de kopbalk.
3. **Een `.shipapp.json`-project aanmaken, openen of opslaan**:
   - Gebruik de pictogrammen **Nieuw / Openen / Opslaan** in de kopbalk of druk op `Cmd/Ctrl+O` (Openen), `Cmd/Ctrl+S` (Opslaan) en `Cmd/Ctrl+Shift+S` (Opslaan als).
   - Je kunt ook rechtstreeks via de CLI een gelokaliseerd startproject aanmaken:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Overzicht van de werkruimte & sneltoetsen

<p align="center">
  <img src="../images/nl/studio-screenshots.png" alt="Overzicht van de ShipApp Studio-werkruimte" width="100%" />
</p>

De ShipApp-werkruimte is opgebouwd uit vijf overzichtelijke zones:
1. **Bovenste kopbalk**: app-titel, knoppen voor **Ongedaan maken / Opnieuw**, hoofdtabbladen (**Screenshots**, **Banner**, **Icoon**, **Exporteren**, **AI Studio**), pop-over voor actieve **inhoudslocale** (`en-US`), knoppen voor **Nieuw / Openen / Opslaan**, **UI-taalkiezer** (`EN`), **themaschakelaar** en de snelle knop **Exporteren**.
2. **Linkerzijbalk**: schakelt tussen `Dia's (1–10)` (toevoegen, dupliceren, herordenen via slepen en neerzetten, verwijderen) en het snelpaneel `Sjablonen (100+)`.
3. **Middengebied**: live canvas met modusbalk (`Editor | App Store | Play | 100+ sjablonen`), apparaatdoelchips (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) en een zwevende HUD onderaan voor dianavigatie, **Zoom (`Fit / +/-`)**, schakelaar voor sleepgrepen en **Afbeelding kiezen…**.
4. **Rechterzijbalk (Inspector)**: contextgevoelige bedieningselementen verdeeld over tabbladen (`Inhoud | Design | Lagen | Apparaat` bij Screenshots; `Inhoud | Design` bij Uitgelichte afbeelding).
5. **Onderste statusbalk**: toont het huidige projectbestand en een stip bij niet-opgeslagen wijzigingen, de actieve locale, de geselecteerde dia, de doelafmetingen, de diepte van de undo-geschiedenis en een live nalevingssamenvatting (`OK / Waarsch. / Fout`).

### Sneltoetsen

| Actie | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Ongedaan maken / Opnieuw | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Opslaan / Opslaan als | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Project openen | `Cmd+O` | `Ctrl+O` |
| Assetpakket exporteren | `Cmd+E` | `Ctrl+E` |
| Dia toevoegen / dupliceren | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Wisselen tussen Studio-tabbladen (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Inzoomen / Uitzoomen / Herstellen | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Getypte tekst wordt automatisch gegroepeerd binnen Ongedaan maken / Opnieuw, zodat `Cmd/Ctrl+Z` logische bewerkingen soepel terugdraait.)*

---

## 3. Screenshots ontwerpen voor App Store & Google Play

1. **Dia's beheren (1–10)**
   - Klik op **+ Dia toevoegen** (of druk op `Cmd/Ctrl+N`) om een nieuwe dia aan te maken.
   - Sleep een diakaart in de linkerzijbalk om de volgorde te wijzigen; gebruik de knoppen op de kaart om te dupliceren of te verwijderen.
   - Apple App Store accepteert **1–10** screenshots per schermformaat; Google Play raadt **2–8** screenshots per apparaattype aan.
2. **App-screenshots importeren**
   - Sleep een **PNG / JPG / WebP**-screenshot rechtstreeks naar het middelste canvas of klik op **Afbeelding kiezen…** in de onderste HUD.
   - Gebruik in het rechtertabblad **`Inhoud`** de optie **Basisscreenshot** voor de gedeelde standaardafbeelding of **Taalafbeelding** om een aparte gelokaliseerde screenshot voor de actieve taal in te stellen.
3. **Gelokaliseerde teksten en typografie bewerken**
   - Kies de actieve winkellocale in de wereldbol-keuzelijst in de kopbalk (bijv. `en-US`, `vi`, `ja`).
   - Bewerk **Badge**, **Koptekst** (druk op `Enter` voor handmatige regelafbrekingen) en **Ondertitel**.
   - Kies **`Auto (Meertalig)`** als typografie-instelling (aanbevolen), zodat ShipApp automatisch geschikte systeemlettertypen kiest voor CJK, Thais, Devanagari, Grieks, Cyrillisch, Arabisch en Hebreeuws. Pas **Titelgrootte** aan met de schuifregelaar.
4. **Achtergronden aanpassen (tabblad `Design`)**
   - Schakel tussen **Effen**, **Lineair verloop** (met hoekschuifregelaar) en **Mesh Glow** met behulp van `ColorSelect`-kleurkiezers.
   - Pas een van de **8 achtergrondpatronen** toe: `Geen`, `Stippen`, `Strepen`, `Ringen`, `Bollen`, `Golf`, `Gesplitst` en `Glow-raster`.
   - Klik op **Op alles toepassen** om de vormgeving naar alle dia's te kopiëren zonder gelokaliseerde teksten te overschrijven.
5. **Indeling en apparaatframe kiezen (tabblad `Apparaat`)**
   - Kies uit **8 indelingen**: `Tekst boven`, `Tekst onder`, `Gecentreerd`, `Links gekanteld`, `Rechts gekanteld`, `Links gesplitst`, `Rechts gesplitst` en `Hero Peek`.
   - Wissel van apparaatframe (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** of **Zonder frame**) en stel schaal, schaduw en X/Y-verschuiving nauwkeurig af.
   - Je kunt ook de **sleepgrepen** in de onderste HUD inschakelen en tekstblokken of apparaatframes rechtstreeks op het canvas verslepen met magnetische uitlijnhulplijnen in het midden.

---

## 4. 100+ sjablonen, eigen ontwerpen & overlays met slepen en neerzetten

<p align="center">
  <img src="../images/nl/studio-templates.png" alt="ShipApp-galerij met 100+ sjablonen en eigen ontwerpen" width="100%" />
</p>

1. **Blader en filter door 100 ingebouwde sjablonen**
   - Klik op **`100+ sjablonen`** in de middelste modusbalk (of op het tabblad **`Sjablonen (100+)`** in de linkerzijbalk).
   - Filter op **10 categorieën**: `Fintech`, `Sociaal`, `Productiviteit`, `AI & Tech`, `E-commerce`, `Gezondheid`, `Gaming`, `Onderwijs`, `Reizen & Eten` en `Minimalistisch & Luxe`.
   - Combineer zoekwoorden met de filterknoppen **Alles / Donker / Licht** om snel de juiste stijl te vinden.
2. **Sjablonen toepassen of op dia's slepen**
   - Klik op **Toepassen** om de huidige dia op te maken, of op **Alles toepassen** om de volledige reeks van een thema te voorzien met behoud van je teksten.
   - Sleep een sjabloonkaart rechtstreeks naar een diakaart in de linkerzijbalk of naar de canvaseditor.
3. **Eigen sjablonen maken en opslaan**
   - Vul een naam in de sjabloonbalk in en klik op **Sjabloon opslaan** om je huidige dia-ontwerp op te slaan als herbruikbaar sjabloon (bewaard in zowel `.shipapp.json` als `~/.config/shipapp/custom_templates.json`).
   - Klik op het pictogram voor aanpassen/dupliceren op een ingebouwd sjabloon om het naar **Aangepast** te kopiëren en verder te verfijnen.
4. **Overlay-elementen slepen en neerzetten (tabblad `Lagen`)**
   - Open het tabblad **`Lagen`** in de rechterzijbalk om een van de **9 overlay-elementen** rechtstreeks naar exacte coördinaten op het canvas te slepen of toe te voegen: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` en `ImageSticker` (PNG/JPG/WebP/SVG).
   - Pas tekst, kleuren, breedte, dekking en rotatie van overlays aan; versleep elementen op het canvas met magnetische uitlijnhulplijnen in het midden; of klik op verwijderen om ze te wissen.

---

## 5. Winkelvoorbeeld — App Store & Google Play

<p align="center">
  <img src="../images/nl/studio-storefront.png" alt="Gesimuleerd winkelvoorbeeld voor App Store en Google Play" width="100%" />
</p>

1. Klik op **`App Store`** of **`Play`** in de middelste modusbalk om te simuleren hoe je volledige screenshotcarrousel eruitziet op een echte winkelpagina.
2. Controleer het visuele ritme tussen aangrenzende dia's: afwisselende achtergrondkleuren, evenwicht in lengte van de kopteksten en leesbaarheid op miniatuurformaat.
3. Klik op een willekeurige screenshot in de gesimuleerde winkelgalerij om direct terug te springen naar het bewerken van die dia.
4. Wijzig de actieve winkellocale in de keuzelijst bovenaan de kopbalk om vertaalde galerijen en **RTL**-indelingen (`ar`, `he`) naast elkaar te controleren.

---

## 6. Google Play Feature Graphic Studio (`1024 × 500`)

<p align="center">
  <img src="../images/nl/studio-feature-graphic.png" alt="Google Play Feature Graphic Studio met hulplijn voor veilige zone" width="100%" />
</p>

1. Open het tabblad **`Banner`** (`Cmd/Ctrl+2`).
2. Kies een van de **3 bannerindelingen** (`Tekst links • Tel. rechts`, `Minimalistisch midden`, `Tel. links • Tekst rechts`).
3. Bewerk de gelokaliseerde **Badge**, **Koptekst** en **Slogan** voor de actieve winkellocale.
4. Schakel **Toon app-icoon** en **Toon telefoon** in of uit. Standaard gebruikt de telefoonweergave automatisch dia 1; sleep of kies desgewenst een eigen screenshot.
5. Ga naar het tabblad **`Design`** om kleuren en patronen aan te passen, of klik onderaan op **Kleuren van dia 1** om automatisch aan te sluiten op je screenshots.
6. De gestippelde **hulplijn voor de veilige zone** helpt om kopteksten en iconen buiten de uitsnijdranden van Google Play te houden — deze is **alleen voor het voorbeeld** en wordt **nooit** in geëxporteerde bestanden meegenomen.

<p align="center">
  <img src="../images/nl/output-feature-graphic.png" alt="Geëxporteerde Google Play Feature Graphic 1024x500" width="80%" />
</p>

---

## 7. Generator voor app-icoonpakketten

<p align="center">
  <img src="../images/nl/studio-icon-pack.png" alt="Generator voor app-icoonpakketten en winkelmock-ups" width="100%" />
</p>

1. Open het tabblad **`Icoon`** (`Cmd/Ctrl+3`).
2. Sleep een vierkant bronicoon (**PNG / JPG / WebP / SVG** via `resvg`) of blader ernaar, of gebruik het ingebouwde monogramembleem dat je aanpast met je **app-naam** en kleuren.
3. Controleer je icoon in **5 maskers**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` en `Adaptive FG` (veilige zone van 66%).
4. Bekijk de weergave in de praktijk in de mock-ups van het **iOS-beginscherm** en de **Google Play-winkelpagina**, plus de strook **Leesbaarheid klein** (`96px`, `64px`, `48px`, `32px`).
5. Stel de exportopties rechts in:
   - **Alfa verwijderen (App Store)**: exporteert `icons/app_store/AppStore_1024x1024.png` als ondoorzichtige 24-bits RGB-PNG (voorkomt afkeuring door App Store Connect).
   - **Xcode `AppIcon.appiconset` exporteren**: genereert 18 iOS-iconen in alle vereiste formaten plus `Contents.json`.
   - **Android `res/mipmap-*` exporteren**: genereert `ic_launcher.png`, `ic_launcher_round.png` en `ic_launcher_foreground.png` voor `mdpi` → `xxxhdpi`.
   - Exporteert daarnaast `icons/google_play/PlayStore_512x512.png` (32-bits RGBA-PNG, `<= 1024 KB`).

---

## 8. Lokalisatie (32 winkellocales), nalevingscontroles & exporteren

<p align="center">
  <img src="../images/nl/studio-export.png" alt="Exportdoelen, 32 winkellocales en nalevingscontrole" width="100%" />
</p>

1. Open het tabblad **`Exporteren`** (`Cmd/Ctrl+4`).
2. **Exportdoelen kiezen (specificaties van 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, verplichte standaard), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Telefoon staand (`1080×1920`, verplicht), Telefoon liggend (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Klik op **Aanbevolen** om met één klik de standaardinstellingen van 2026 in te schakelen.
3. **Tot 32 winkellocales toevoegen en beheren**:
   - Klik op een van de **5 regionale pakketten met één klik**: `Global Top 5`, `Americas`, `Southeast Asia`, `Europe`, `East Asia`.
   - Of klik op losse chips uit de **32 populaire App Store- en Google Play-locales** (waaronder `ar` en `he` met automatische **RTL**-uitlijning, plus `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` en Europese en Amerikaanse locales).
   - Elke rij toont de dekking van diakopteksten (bijv. `4/4`) en de gekoppelde Apple-/Google-Fastlane-codes.
4. **Nalevingscontrole voor de winkels bekijken**:
   - Controleer de banner **Lanceringsgereedheid** (`OK / Waarsch. / Fout`) en filter tussen `Alles`, `Problemen` en `OK`.
   - ShipApp controleert het aantal dia's, vereiste apparaatdoelen, ondoorzichtige 24-bits RGB-kanalen (geen afkeuring door transparantie), bestandsgroottelimieten van Google Play, afmetingen van de uitgelichte afbeelding en ontbrekende bronpaden.
   - Klik na bewerkingen op elk moment op **Opnieuw check**.
5. **Volledig assetpakket exporteren**:
   - Klik op **Volledig pakket exporteren** (of druk op `Cmd/Ctrl+E`) en volg de live voortgangsbalk.
   - ShipApp schrijft zowel de **`Standard`**-structuur (`app_store/`, `google_play/`, `icons/`), de **`Fastlane`**-structuur (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` en SEO-tekstbestanden zodra `store_listings` aanwezig zijn), **`validation_report.json`** als een optioneel **`<app>_store_assets.zip`**.
   - Klik op **Map openen** om de geëxporteerde bestanden te bekijken.

<p align="center">
  <img src="../images/nl/output-screenshots.png" alt="Voorbeeld van App Store iPhone 6.3-screenshots geëxporteerd door ShipApp" width="100%" />
</p>

---

## 9. AI Studio — ASO/SEO-teksten, vertaling, ontwerp & AI-achtergronden

<p align="center">
  <img src="../images/nl/studio-ai.png" alt="ShipApp AI Studio-werkruimte" width="100%" />
</p>

Open het tabblad **`AI Studio`** (`Cmd/Ctrl+5`) om je favoriete AI-provider te koppelen en copywriting, lokalisatie, ontwerpkeuzes en achtergrondafbeeldingen te automatiseren. *(Zie [AI-integratiereferentie](../AI.md) voor alle omgevingsvariabelen en modeldetails.)*

### Stap 1: Een provider configureren (veilige lokale opslag)
- **Linkerpaneel → AI-providerinstellingen**: kies `OpenAI`, `Gemini`, `Claude`, `Ollama` (lokaal, geen API-sleutel vereist) of `Custom` (elk OpenAI-compatibel eindpunt zoals OpenRouter, Groq of vLLM).
- Vul je **API-sleutel**, **Base URL** en **Model** in.
- Voor tekst-only providers (`Claude`, `Ollama`) stel je **Afbeeldingsprovider** in op `OpenAI` of `Gemini` als je ook AI-afbeeldingen wilt genereren.
- Klik op **Instellingen opslaan** — inloggegevens worden uitsluitend opgeslagen in `~/.config/shipapp/ai_config.json` met **`0600`**-rechten op Unix. **API-sleutels worden nooit in `.shipapp.json` opgeslagen.**
- Klik op **Verbinding testen** om de groene badge `READY` te controleren.

### Stap 2: Je app-beschrijving en merktoon invullen
- Beschrijf de kernfuncties, doelgroep en belangrijkste onderscheidende kenmerken van je app in **Wat doet je app?**.
- Kies een chip bij **Merktoon**: `Professioneel`, `Speels`, `Minimaal` of `Krachtig`.

### Stap 3: Een van de 4 AI-workflows uitvoeren
1. **ASO-schrijver**: herschrijft badges, kopteksten en ondertitels voor alle dia's plus de uitgelichte afbeelding in de actieve locale en slaat SEO-winkelmetadata op (`store_listings[locale]`, inclusief live tekenlimieten `Play /30 • Short /80 • iOS KW /100`).
2. **1-klik vertaling & SEO-pakket**: kies een localepakket (`Project`, `Global Top 5`, `Americas`, `Europe`, `East Asia`, `SEA`, `All 32`) en klik vervolgens op:
   - **Vertalen** om bestaande dia's, uitgelichte afbeelding en SEO-vermeldingen te vertalen.
   - **Volledig SEO-pakket** (schakel optioneel **Met AI-achtergr.** in) om natuurlijke SEO-teksten en cultureel afgestemde AI-achtergronden per locale te genereren.
3. **AI-ontwerpregisseur**: kiest de beste match uit de **100 ingebouwde sjablonen** van ShipApp, stelt een samenhangend hex-kleurenpalet en indelingen per dia samen en past alles toe in **één stap die ongedaan gemaakt kan worden** (`Cmd/Ctrl+Z`).
4. **AI-beeldgenerator**: kies `Dia-achtergr.`, `Banner-achtergr.` of `App-icoon`, selecteer **`Alle talen`** of **`Alleen <active_locale>`** (`localized_background_images[locale]`), voer een visuele prompt in (plaats liever geen tekst in achtergronden) en klik op **Genereren & toepassen**. Gebruik **Wis achtergr.** om terug te zetten.

Alle gegenereerde SEO-metadata, ontwerpkeuzes en vertaalsamenvattingen verschijnen direct in het paneel **AI-uitvoervoorbeeld**.

---

## 10. Headless CLI & CI/CD-automatisering

Gebruik de `shipapp`-CLI rechtstreeks in scripts of CI/CD-pipelines:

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

Fastlane-mappen die automatisch worden gegenereerd met `--layout both` (of `fastlane`):
- **iOS (`deliver`)**: stel `screenshots_path` in op `<out>/fastlane/screenshots`.
- **Android (`supply`)**: stel `metadata_path` in op `<out>/fastlane/metadata/android`.

---

## 11. Automatisch publiceren met MCP-server (`shipapp-mcp`)

ShipApp levert een volledig in Rust geschreven headless **Model Context Protocol (MCP)**-stdio-server (`shipapp-mcp` of `shipapp mcp`) met **45 tools**, **4 resources** en **4 prompts**, waarmee AI-assistenten (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) rechtstreeks worden gekoppeld aan **Google Play Console** en **Apple App Store Connect**.

### Snelle controle
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Veilige publicatieworkflow
1. Configureer het JSON-bestand van je Google Play-serviceaccount (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) en je `.p8`-sleutel van Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Voeg `shipapp-mcp` toe aan de configuratie van je MCP-client (zie de exacte JSON-fragmenten in [MCP-serverreferentie](../MCP.md)).
3. Voer altijd **eerst een dry-run** uit (`dry_run=true`, standaard): controleer de gegenereerde titels, trefwoorden, beschrijvingen, afbeeldingsafmetingen en geplande API-aanroepen.
4. Voer pas een live upload uit wanneer je klaar bent (`dry_run=false` of CLI-vlag `--live`). Wijzigingen in Google Play blijven standaard niet gecommit (`commit_google_play=false` / laat `--commit-play` weg) en Apple App Review-indieningen blijven in conceptstatus (`confirm_submit=false`) totdat je expliciet bevestigt.

---

### Gerelateerde documentatie
- **[README](../i18n/README.nl.md)** — Projectoverzicht, tabel met winkelspecificaties van 2026 en CI/CD-badges.
- **[AI-integratiereferentie](../AI.md)** — Alle 5 AI-providers, omgevingsvariabelen, `ai_config.json` (`0600`) en CLI-vlaggen.
- **[MCP-serverreferentie](../MCP.md)** — Inloggegevens instellen, IDE-/agentconfiguraties en volledige referentie voor alle 45 tools.
