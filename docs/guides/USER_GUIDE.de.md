# ShipApp-Benutzerhandbuch

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · **Deutsch** · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.de.md) · [KI-Integrationsreferenz](../AI.md) · [MCP-Server-Referenz](../MCP.md)

Willkommen beim bebilderten Schritt-für-Schritt-**ShipApp-Benutzerhandbuch**. ShipApp ist ein plattformübergreifendes Rust-Desktop-Studio auf Basis von **GPUI 0.3 / GPUI Kit 1.2** (zuzüglich einer Headless-CLI und eines **MCP-Servers**) zum Gestalten, Validieren, Übersetzen und Veröffentlichen von Assets für **Apple App Store Connect** und die **Google Play Console** (Spezifikationen 2026).

## Inhaltsverzeichnis

1. [Erste Schritte & Installation](#1-erste-schritte--installation)
2. [Arbeitsbereich & Tastenkürzel](#2-arbeitsbereich--tastenkürzel)
3. [App-Store- & Google-Play-Screenshots gestalten](#3-app-store---google-play-screenshots-gestalten)
4. [100+ Vorlagen, eigene Designs & Drag-and-Drop-Overlays](#4-100-vorlagen-eigene-designs--drag-and-drop-overlays)
5. [Storefront-Vorschau — App Store & Google Play](#5-storefront-vorschau--app-store--google-play)
6. [Google-Play-Funktionsgrafik-Studio (`1024 × 500`)](#6-google-play-funktionsgrafik-studio-1024--500)
7. [App-Icon-Paket-Generator](#7-app-icon-paket-generator)
8. [Lokalisierung (32 Store-Sprachversionen), Konformitätsprüfung & Export](#8-lokalisierung-32-store-sprachversionen-konformitätsprüfung--export)
9. [KI-Studio — ASO/SEO-Texte, Übersetzung, Design & KI-Hintergründe](#9-ki-studio--asoseo-texte-übersetzung-design--ki-hintergründe)
10. [Headless-CLI & CI/CD-Automatisierung](#10-headless-cli--cicd-automatisierung)
11. [Automatisierte Veröffentlichung mit dem MCP-Server (`shipapp-mcp`)](#11-automatisierte-veröffentlichung-mit-dem-mcp-server-shipapp-mcp)

---

## 1. Erste Schritte & Installation

### Option A: Vorkompilierte Releases herunterladen
Lade das Archiv für deine Plattform von **GitHub Releases** herunter (jedes Archiv enthält sowohl das Studio/die CLI `shipapp` als auch den Headless-Server `shipapp-mcp` sowie `SHA256SUMS.txt`):
- **macOS (Apple Silicon & Intel)**: `shipapp-<version>-macos-arm64.tar.gz` oder `shipapp-<version>-macos-x64.tar.gz` (enthält `ShipApp.app` und `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` und `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` und `shipapp-mcp`).

### Option B: Aus dem Quellcode kompilieren
Voraussetzungen: Rust-Toolchain (Edition 2024, getestet mit `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: `xcode-select --install`
- **Windows**: Visual Studio C++ Build Tools (*Desktopentwicklung mit C++*).

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### Erster Start & Projektdateien
1. **Sprache der Studio-Oberfläche wechseln** (20 Sprachen, Standard: **English**): Klicke auf das Sprachabzeichen (`EN`) oben rechts in der Kopfleiste, um das dreispaltige Sprachmenü zu öffnen. Deine Auswahl bleibt über Neustarts hinweg automatisch erhalten.
2. **Dunkles / Helles Design umschalten**: Klicke auf das Sonne-/Mond-Symbol oben rechts in der Kopfleiste.
3. **Eine `.shipapp.json`-Projektdatei erstellen, öffnen oder speichern**:
   - Nutze die Symbole **Neu / Öffnen / Speichern** in der Kopfleiste oder drücke `Cmd/Ctrl+O` (Öffnen), `Cmd/Ctrl+S` (Speichern) und `Cmd/Ctrl+Shift+S` (Speichern unter).
   - Du kannst ein lokalisiertes Starterprojekt auch direkt über die CLI anlegen:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Arbeitsbereich & Tastenkürzel

<p align="center">
  <img src="../images/de/studio-screenshots.png" alt="Übersicht des ShipApp-Studio-Arbeitsbereichs" width="100%" />
</p>

Der Arbeitsbereich von ShipApp gliedert sich in fünf übersichtliche Bereiche:
1. **Obere Kopfleiste**: App-Titel, Schaltflächen **Rückgängig / Wiederholen**, Haupttabs (**Screenshots**, **Banner**, **Icon**, **Export**, **KI-Studio**), Auswahl der aktiven **Inhaltssprache** (`en-US`), Schaltflächen **Neu / Öffnen / Speichern**, **UI-Sprachauswahl** (`DE`), **Design-Umschalter** und Schnellzugriff auf **Export**.
2. **Linke Seitenleiste**: Wechselt zwischen `Folien (1–10)` (hinzufügen, duplizieren, per Drag-and-Drop umsortieren, löschen) und der Schnellpalette `Vorlagen (100+)`.
3. **Mittlere Arbeitsfläche**: Live-Leinwand mit Modusumschalter (`Editor | App Store | Play | 100+ Vorlagen`), Zielgeräte-Chips (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) sowie einem schwebenden unteren HUD für Foliennavigation, **Zoom (`Einpassen / +/-`)**, Ziehpunkt-Umschalter und **Bild wählen…**.
4. **Rechter Inspektor**: Kontextbezogene Steuerelemente in Tabs (`Inhalt | Design | Ebenen | Gerät` bei Screenshots; `Inhalt | Design` bei der Funktionsgrafik).
5. **Untere Statusleiste**: Zeigt die aktuelle Projektdatei inklusive Indikator für ungespeicherte Änderungen, die aktive Sprachversion, die ausgewählte Folie, die Zielabmessungen, die Tiefe des Rückgängig-Verlaufs sowie eine Live-Zusammenfassung der Konformitätsprüfung (`OK / Warnung / Fehler`).

### Tastenkürzel

| Aktion | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Rückgängig / Wiederholen | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Speichern / Speichern unter | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Projekt öffnen | `Cmd+O` | `Ctrl+O` |
| Asset-Paket exportieren | `Cmd+E` | `Ctrl+E` |
| Folie hinzufügen / duplizieren | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Zwischen Studio-Tabs wechseln (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Vergrößern / Verkleinern / Zurücksetzen | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(Eingaben in Textfeldern werden im Verlauf für Rückgängig/Wiederholen automatisch zusammengefasst, sodass `Cmd/Ctrl+Z` logische Bearbeitungsschritte sauber rückgängig macht.)*

---

## 3. App-Store- & Google-Play-Screenshots gestalten

1. **Folien verwalten (1–10)**
   - Klicke auf **+ Folie hinzufügen** (oder drücke `Cmd/Ctrl+N`), um eine neue Folie zu erstellen.
   - Ziehe eine beliebige Folienkarte in der linken Seitenleiste, um die Reihenfolge zu ändern; über die Schaltflächen auf der Karte kannst du Folien duplizieren oder löschen.
   - Der Apple App Store akzeptiert **1–10** Screenshots pro Displaygröße; Google Play empfiehlt **2–8** Screenshots pro Gerätetyp.
2. **App-Screenshots importieren**
   - Ziehe einen **PNG- / JPG- / WebP**-Screenshot direkt auf die mittlere Arbeitsfläche oder klicke im unteren HUD auf **Bild wählen…**.
   - Nutze im rechten Tab **`Inhalt`** die Option **Basis-Screenshot** für das gemeinsame Standardbild oder **Bild pro Sprache**, um für die aktive Sprache einen eigenen lokalisierten App-Screenshot zu hinterlegen.
3. **Lokalisierte Texte & Typografie bearbeiten**
   - Wähle die aktive Store-Sprachversion über das Globus-Menü in der Kopfleiste (z. B. `en-US`, `vi`, `ja`).
   - Bearbeite **Badge**, **Überschrift** (drücke `Enter` für manuelle Zeilenumbrüche) und **Untertitel**.
   - Wähle die Typografie **`Auto (Mehrsprachig)`** (empfohlen), damit ShipApp automatisch native Systemschriften für CJK, Thai, Devanagari, Griechisch, Kyrillisch, Arabisch und Hebräisch auswählt. Passe die **Titelgröße** mit dem Schieberegler an.
4. **Hintergründe anpassen (Tab `Design`)**
   - Wechsle mithilfe der `ColorSelect`-Farbwähler zwischen **Einfarbig**, **Linearer Verlauf** (mit Winkelregler) und **Mesh Glow**.
   - Wende eines der **8 Hintergrundmuster** an: `Keine`, `Punkte`, `Streifen`, `Ringe`, `Orbs`, `Welle`, `Split` und `Glow Grid`.
   - Klicke auf **Auf alle**, um das Styling auf alle Folien zu übertragen, ohne lokalisierte Texte zu überschreiben.
5. **Layout & Geräterahmen wählen (Tab `Gerät`)**
   - Wähle aus **8 Layouts**: `Text oben`, `Text unten`, `Zentriert`, `Links gekippt`, `Rechts gekippt`, `Geteilt links`, `Geteilt rechts` und `Hero Peek`.
   - Wechsle zwischen Geräterahmen (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** oder **Ohne Rahmen**) und justiere Skalierung, Schatten sowie X-/Y-Versatz.
   - Alternativ kannst du im unteren HUD die **Ziehpunkte** aktivieren und Textblöcke oder Geräterahmen mit magnetischen Zentrierhilfslinien direkt auf der Leinwand verschieben.

---

## 4. 100+ Vorlagen, eigene Designs & Drag-and-Drop-Overlays

<p align="center">
  <img src="../images/de/studio-templates.png" alt="ShipApp-Vorlagengalerie mit über 100 Vorlagen und eigenen Designs" width="100%" />
</p>

1. **100 integrierte Vorlagen durchsuchen & filtern**
   - Klicke in der mittleren Modusleiste auf **`100+ Vorlagen`** (oder in der linken Seitenleiste auf den Tab **`Vorlagen (100+)`**).
   - Filtere nach **10 Kategorien**: `Finanzen`, `Social`, `Produktivität`, `KI & Tech`, `E-Commerce`, `Gesundheit`, `Gaming`, `Bildung`, `Reisen & Essen` und `Minimal & Luxus`.
   - Kombiniere Suchbegriffe mit den Farbton-Chips **Alle / Dunkel / Hell**, um passende Stile blitzschnell einzugrenzen.
2. **Vorlagen anwenden oder auf Folien ziehen**
   - Klicke auf **Anwenden**, um die aktuelle Folie zu gestalten, oder auf **Alle**, um das gesamte Folienset einheitlich anzupassen, ohne deinen Text zu verändern.
   - Ziehe eine beliebige Vorlagenkarte direkt auf eine Folienkarte in der linken Seitenleiste oder auf den Leinwand-Editor.
3. **Eigene Vorlagen erstellen & speichern**
   - Gib in der Vorlagenleiste einen Namen ein und klicke auf **Vorlage speichern**, um das Design deiner aktuellen Folie als wiederverwendbare Vorlage zu sichern (gespeichert sowohl in `.shipapp.json` als auch in `~/.config/shipapp/custom_templates.json`).
   - Klicke bei einer integrierten Vorlage auf das Anpass-/Duplizieren-Symbol, um sie zur weiteren Feinanpassung in die Kategorie **Eigen** zu kopieren.
4. **Drag-and-Drop-Overlay-Elemente (Tab `Ebenen`)**
   - Öffne im rechten Inspektor den Tab **`Ebenen`**, um eines der **9 Overlay-Elemente** hinzuzufügen oder direkt an exakte Koordinaten auf die Leinwand zu ziehen: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` und `ImageSticker` (PNG/JPG/WebP/SVG).
   - Passe Text, Farben, Breite, Deckkraft und Drehung der Overlays an; verschiebe Elemente mithilfe magnetischer Zentrierhilfslinien auf der Leinwand oder entferne sie per Klick auf Löschen.

---

## 5. Storefront-Vorschau — App Store & Google Play

<p align="center">
  <img src="../images/de/studio-storefront.png" alt="Simulierte Storefront-Vorschau für App Store und Google Play" width="100%" />
</p>

1. Klicke in der mittleren Modusleiste auf **`App Store`** oder **`Play`**, um zu simulieren, wie dein vollständiges Screenshot-Karussell auf einer echten Store-Seite wirkt.
2. Prüfe den visuellen Rhythmus benachbarter Folien: wechselnde Hintergrundfarben, ausgewogene Überschriftenlängen und gute Lesbarkeit im Vorschaumaßstab.
3. Klicke auf einen beliebigen Screenshot in der simulierten Store-Galerie, um direkt zur Bearbeitung dieser Folie zurückzuspringen.
4. Wechsle die aktive Store-Sprachversion über das obere Dropdown-Menü, um übersetzte Galerien und **RTL**-Layouts (`ar`, `he`) nebeneinander zu kontrollieren.

---

## 6. Google-Play-Funktionsgrafik-Studio (`1024 × 500`)

<p align="center">
  <img src="../images/de/studio-feature-graphic.png" alt="Google-Play-Funktionsgrafik-Studio mit Sicherheitszonen-Hilfslinie" width="100%" />
</p>

1. Öffne den Tab **`Banner`** (`Cmd/Ctrl+2`).
2. Wähle eines der **3 Banner-Layouts** (`Text links • Handy rechts`, `Zentriert minimal`, `Handy links • Text rechts`).
3. Bearbeite **Badge**, **Überschrift** und **Slogan** für die aktive Store-Sprachversion.
4. Aktiviere oder deaktiviere **App-Symbol zeigen** und **Handy zeigen**. Standardmäßig verwendet die Smartphone-Vorschau automatisch Folie 1; bei Bedarf kannst du einen eigenen Screenshot hineinziehen oder auswählen.
5. Wechsle zum Tab **`Design`**, um Farben und Muster anzupassen, oder klicke unten auf **Farben von Folie 1**, damit dein Banner automatisch zu deinen Screenshots passt.
6. Die gestrichelte **Sicherheitszonen-Hilfslinie** sorgt dafür, dass Überschriften und Symbole außerhalb der Beschnittbereiche von Google Play bleiben — sie dient **ausschließlich der Vorschau** und wird **niemals** in exportierte Dateien eingebrannt.

<p align="center">
  <img src="../images/de/output-feature-graphic.png" alt="Exportierte Google-Play-Funktionsgrafik 1024x500" width="80%" />
</p>

---

## 7. App-Icon-Paket-Generator

<p align="center">
  <img src="../images/de/studio-icon-pack.png" alt="App-Icon-Paket-Generator und Store-Mockups" width="100%" />
</p>

1. Öffne den Tab **`Icon`** (`Cmd/Ctrl+3`).
2. Ziehe ein quadratisches Quell-Icon (**PNG / JPG / WebP / SVG** über `resvg`) hinein oder wähle es aus — oder nutze das integrierte Monogramm-Emblem mit deinem **App-Namen** und eigenen Farben.
3. Prüfe dein Icon in **5 Masken**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` und `Adaptive FG` (66-%-Sicherheitszone).
4. Kontrolliere die Wirkung im Alltag anhand der Mockups für den **iOS-Home-Bildschirm** und den **Google-Play-Eintrag** sowie der **Lesbarkeitsprüfung für kleine Größen** (`96px`, `64px`, `48px`, `32px`).
5. Konfiguriere rechts die Exportoptionen:
   - **Alpha entfernen (App Store)**: exportiert `icons/app_store/AppStore_1024x1024.png` als deckendes 24-Bit-RGB-PNG (verhindert Ablehnungen in App Store Connect).
   - **Xcode `AppIcon.appiconset` exportieren**: erzeugt 18 skalierte iOS-Icons sowie `Contents.json`.
   - **Android `res/mipmap-*` exportieren**: erzeugt `ic_launcher.png`, `ic_launcher_round.png` und `ic_launcher_foreground.png` für alle Dichten von `mdpi` → `xxxhdpi`.
   - Zusätzlich wird `icons/google_play/PlayStore_512x512.png` (32-Bit-RGBA-PNG, `<= 1024 KB`) exportiert.

---

## 8. Lokalisierung (32 Store-Sprachversionen), Konformitätsprüfung & Export

<p align="center">
  <img src="../images/de/studio-export.png" alt="Exportziele, 32 Store-Sprachversionen und Konformitätsprüfung" width="100%" />
</p>

1. Öffne den Tab **`Export`** (`Cmd/Ctrl+4`).
2. **Exportziele wählen (Spezifikationen 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, erforderlicher Standard), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Smartphone Hochformat (`1080×1920`, erforderlich), Smartphone Querformat (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Klicke auf **Empfohlen**, um die Standardziele für 2026 mit einem Klick zu aktivieren.
3. **Bis zu 32 Store-Sprachversionen hinzufügen & verwalten**:
   - Klicke auf eines der **5 Ein-Klick-Regionspakete**: `Global Top 5`, `Amerika`, `Südostasien`, `Europa`, `Ostasien`.
   - Oder wähle einzelne Chips aus den **32 gängigen Sprachversionen für App Store & Google Play** (darunter `ar` und `he` mit automatischer **RTL**-Ausrichtung sowie `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` und europäische/amerikanische Sprachversionen).
   - Jede Zeile zeigt die Abdeckung der Folienüberschriften (z. B. `4/4`) sowie die zugeordneten Apple-/Google-Fastlane-Codes.
4. **Store-Konformitätsprüfung kontrollieren**:
   - Prüfe das Banner zur **Launch-Bereitschaft** (`OK / Warnung / Fehler`) und filtere nach `Alle`, `Probleme` und `OK`.
   - ShipApp prüft Folienanzahl, erforderliche Zielgeräte, deckende 24-Bit-RGB-Kanäle (keine Ablehnung wegen Alpha-Kanal), Byte-Obergrenzen von Google Play, Abmessungen der Funktionsgrafik sowie fehlende Quelldateipfade.
   - Nach Änderungen kannst du jederzeit auf **Neu prüfen** klicken.
5. **Komplettpaket exportieren**:
   - Klicke auf **Komplettpaket exportieren** (oder drücke `Cmd/Ctrl+E`) und verfolge den Live-Fortschrittsbalken.
   - ShipApp erstellt sowohl das Layout **`Standard`** (`app_store/`, `google_play/`, `icons/`), das Layout **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` sowie SEO-Textdateien, sofern `store_listings` vorhanden sind), die Datei **`validation_report.json`** als auch optional **`<app>_store_assets.zip`**.
   - Klicke auf **Ordner öffnen**, um die exportierten Dateien anzusehen.

<p align="center">
  <img src="../images/de/output-screenshots.png" alt="Von ShipApp exportierte Beispiel-Screenshots für App Store iPhone 6.3" width="100%" />
</p>

---

## 9. KI-Studio — ASO/SEO-Texte, Übersetzung, Design & KI-Hintergründe

<p align="center">
  <img src="../images/de/studio-ai.png" alt="Arbeitsbereich des ShipApp-KI-Studios" width="100%" />
</p>

Öffne den Tab **`KI-Studio`** (`Cmd/Ctrl+5`), um deinen bevorzugten KI-Anbieter einzubinden und Texterstellung, Lokalisierung, Designauswahl sowie Hintergrundgrafiken zu automatisieren. *(Alle Umgebungsvariablen und Modelldetails findest du in der [KI-Integrationsreferenz](../AI.md).)*

### Schritt 1: Anbieter konfigurieren (sichere lokale Speicherung)
- **Linkes Panel → KI-Anbieter-Einstellungen**: Wähle `OpenAI`, `Gemini`, `Claude`, `Ollama` (lokal, kein API-Schlüssel erforderlich) oder `Custom` (jeder OpenAI-kompatible Endpunkt wie OpenRouter, Groq oder vLLM).
- Gib **API-Schlüssel**, **Basis-URL** und **Modell** ein.
- Bei reinen Textanbietern (`Claude`, `Ollama`) lege **Bild-Anbieter-Override** auf `OpenAI` oder `Gemini` fest, wenn du zusätzlich KI-Bilder generieren möchtest.
- Klicke auf **Speichern** — die Zugangsdaten werden ausschließlich in `~/.config/shipapp/ai_config.json` mit den Dateirechten **`0600`** unter Unix abgelegt. **API-Schlüssel werden niemals in `.shipapp.json` gespeichert.**
- Klicke auf **Verbindung testen**, um das grüne Abzeichen `READY` zu bestätigen.

### Schritt 2: App-Kurzbeschreibung & Markenton festlegen
- Beschreibe unter **Was macht deine App?** die Kernfunktionen, die Zielgruppe und die wichtigsten Alleinstellungsmerkmale deiner App.
- Wähle einen Chip für den **Markenton**: `Professionell`, `Verspielt`, `Minimal` oder `Mutig`.

### Schritt 3: Einen der 4 KI-Workflows ausführen
1. **ASO-Texter**: Formuliert Badges, Überschriften und Untertitel für alle Folien sowie die Funktionsgrafik in der aktiven Sprachversion neu und speichert SEO-Store-Metadaten (`store_listings[locale]`, mit Live-Zeichenzählern `Play /30 • Short /80 • iOS KW /100`).
2. **Ein-Klick-Übersetzung & SEO-Paket**: Wähle ein Sprachpaket (`Projekt`, `Global Top 5`, `Amerika`, `Europa`, `Ostasien`, `Südostasien`, `Alle 32`) und klicke dann auf:
   - **Übersetzen**, um vorhandene Folien, die Funktionsgrafik und die SEO-Einträge zu übersetzen.
   - **Volles SEO-Paket** (optional mit aktiviertem **Mit KI-HG**), um native SEO-Texte sowie kulturell passende KI-Hintergründe je Sprachversion zu erzeugen.
3. **KI-Design-Director**: Wählt aus den **100 integrierten Vorlagen** von ShipApp die stärkste Übereinstimmung, erstellt eine stimmige Hex-Farbpalette samt individueller Folienlayouts und wendet alles in **einem einzigen rückgängig machbaren Schritt** (`Cmd/Ctrl+Z`) an.
4. **KI-Bildgenerator**: Wähle `Folien-HG`, `Banner-HG` oder `App-Icon`, entscheide dich für **`Alle Sprachen`** oder **`Nur <active_locale>`** (`localized_background_images[locale]`), gib einen visuellen Prompt ein (vermeide Text innerhalb von Hintergründen) und klicke auf **Erzeugen & anwenden**. Mit **HG löschen** kehrst du zum Ausgangszustand zurück.

Alle erzeugten SEO-Metadaten, Designbegründungen und Übersetzungszusammenfassungen erscheinen sofort im Panel **KI-Ausgabevorschau**.

---

## 10. Headless-CLI & CI/CD-Automatisierung

Nutze die CLI `shipapp` direkt in Skripten oder CI/CD-Pipelines:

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

Fastlane-Verzeichnisse, die mit `--layout both` (oder `fastlane`) automatisch erzeugt werden:
- **iOS (`deliver`)**: Setze `screenshots_path` auf `<out>/fastlane/screenshots`.
- **Android (`supply`)**: Setze `metadata_path` auf `<out>/fastlane/metadata/android`.

---

## 11. Automatisierte Veröffentlichung mit dem MCP-Server (`shipapp-mcp`)

ShipApp liefert einen in reinem Rust geschriebenen Headless-**Model-Context-Protocol-(MCP-)**Stdio-Server (`shipapp-mcp` oder `shipapp mcp`) mit **45 Tools**, **4 Ressourcen** und **4 Prompts**, der KI-Assistenten (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) direkt mit der **Google Play Console** und **Apple App Store Connect** verbindet.

### Schnelle Überprüfung
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Sicherer Veröffentlichungs-Workflow
1. Konfiguriere das JSON deines Google-Play-Dienstkontos (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) sowie deinen `.p8`-Schlüssel für Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Füge `shipapp-mcp` zur Konfiguration deines MCP-Clients hinzu (exakte JSON-Snippets findest du in der [MCP-Server-Referenz](../MCP.md)).
3. Führe **immer zuerst einen Probelauf (Dry-Run)** aus (`dry_run=true`, Standard): Prüfe die generierten Titel, Keywords, Beschreibungen, Bildabmessungen und geplanten API-Aufrufe.
4. Starte den Live-Upload erst, wenn alles bereit ist (`dry_run=false` oder CLI `--live`). Änderungen in Google Play bleiben standardmäßig unbestätigt (`commit_google_play=false` / `--commit-play` weglassen), und Apple-App-Review-Einreichungen bleiben im Entwurfsstatus (`confirm_submit=false`), bis du sie ausdrücklich bestätigst.

---

### Weiterführende Dokumentation
- **[README](../i18n/README.de.md)** — Projektübersicht, Tabelle der Store-Spezifikationen 2026 und CI/CD-Badges.
- **[KI-Integrationsreferenz](../AI.md)** — Alle 5 KI-Anbieter, Umgebungsvariablen, `ai_config.json` (`0600`) und CLI-Flags.
- **[MCP-Server-Referenz](../MCP.md)** — Einrichtung der Zugangsdaten, IDE-/Agent-Konfigurationen und vollständige Referenz aller 45 Tools.
