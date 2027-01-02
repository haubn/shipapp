# Guida utente di ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · **Italiano** · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.it.md) · [Riferimento integrazione IA](../AI.md) · [Riferimento server MCP](../MCP.md)

Benvenuto nella **Guida utente di ShipApp** illustrata passo dopo passo. ShipApp è uno studio desktop multipiattaforma scritto in Rust e basato su **GPUI 0.3 / GPUI Kit 1.2** (oltre a una CLI headless e a un **server MCP**) per progettare, validare, tradurre e pubblicare gli asset per **Apple App Store Connect** e **Google Play Console** (specifiche 2026).

## Sommario

1. [Primi passi e installazione](#1-primi-passi-e-installazione)
2. [Panoramica dell'area di lavoro e scorciatoie da tastiera](#2-panoramica-dellarea-di-lavoro-e-scorciatoie-da-tastiera)
3. [Progettazione degli screenshot per App Store e Google Play](#3-progettazione-degli-screenshot-per-app-store-e-google-play)
4. [100+ modelli, design personalizzati e overlay drag-and-drop](#4-100-modelli-design-personalizzati-e-overlay-drag-and-drop)
5. [Anteprima Storefront — App Store e Google Play](#5-anteprima-storefront--app-store-e-google-play)
6. [Studio Feature Graphic di Google Play (`1024 × 500`)](#6-studio-feature-graphic-di-google-play-1024--500)
7. [Generatore di pacchetti icone app](#7-generatore-di-pacchetti-icone-app)
8. [Localizzazione (32 lingue dello store), controlli di conformità ed esportazione](#8-localizzazione-32-lingue-dello-store-controlli-di-conformità-ed-esportazione)
9. [Studio IA — Testi ASO/SEO, traduzione, design e sfondi IA](#9-studio-ia--testi-asoseo-traduzione-design-e-sfondi-ia)
10. [CLI headless e automazione CI/CD](#10-cli-headless-e-automazione-cicd)
11. [Pubblicazione automatica con il server MCP (`shipapp-mcp`)](#11-pubblicazione-automatica-con-il-server-mcp-shipapp-mcp)

---

## 1. Primi passi e installazione

### Opzione A: Scarica le release precompilate
Scarica l'archivio per la tua piattaforma da **GitHub Releases** (ogni archivio include sia lo studio/CLI `shipapp` sia il server headless `shipapp-mcp`, più `SHA256SUMS.txt`):
- **macOS (Apple Silicon e Intel)**: `shipapp-<version>-macos-arm64.tar.gz` o `shipapp-<version>-macos-x64.tar.gz` (contiene `ShipApp.app` e `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` e `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` e `shipapp-mcp`).

### Opzione B: Compila dal codice sorgente
Requisiti: toolchain Rust (edizione 2024, testata con `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: `xcode-select --install`
- **Windows**: Visual Studio C++ Build Tools (*Sviluppo di applicazioni desktop con C++*).

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### Primo avvio e file di progetto
1. **Cambia la lingua dell'interfaccia dello studio** (20 lingue, **English** predefinita): fai clic sul badge lingua (`EN`) in alto a destra nella barra superiore per aprire il menu a 3 colonne. La scelta viene salvata automaticamente ai riavvii successivi.
2. **Attiva o disattiva il tema scuro / chiaro**: fai clic sull'icona sole/luna in alto a destra nella barra superiore.
3. **Crea, apri o salva un progetto `.shipapp.json`**:
   - Usa le icone **Nuovo / Apri / Salva** nella barra superiore oppure premi `Cmd/Ctrl+O` (Apri), `Cmd/Ctrl+S` (Salva) e `Cmd/Ctrl+Shift+S` (Salva con nome).
   - Puoi anche generare subito un progetto iniziale localizzato dalla CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Panoramica dell'area di lavoro e scorciatoie da tastiera

<p align="center">
  <img src="../images/it/studio-screenshots.png" alt="Panoramica dell'area di lavoro di ShipApp Studio" width="100%" />
</p>

L'area di lavoro di ShipApp è suddivisa in cinque sezioni chiare:
1. **Barra superiore**: titolo dell'app, pulsanti **Annulla / Ripeti**, schede principali (**Screenshot**, **Banner**, **Icona**, **Esporta**, **Studio IA**), selettore della **Lingua dei contenuti** attiva (`en-US`), pulsanti **Nuovo / Apri / Salva**, selettore **Lingua UI** (`IT`), selettore **Tema** e pulsante rapido **Esporta**.
2. **Barra laterale sinistra**: alterna tra `Slide (1–10)` (aggiunta, duplicazione, riordino tramite drag-and-drop, eliminazione) e la palette rapida `Modelli (100+)`.
3. **Area centrale**: canvas in tempo reale con selettore modalità (`Editor | App Store | Play | 100+ modelli`), chip dei dispositivi di destinazione (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) e una barra HUD inferiore mobile per navigare tra le slide, regolare lo **Zoom (`Adatta / +/-`)**, attivare le maniglie di trascinamento e fare clic su **Scegli immagine…**.
4. **Ispettore destro**: controlli contestuali organizzati in schede (`Testo | Design | Livelli | Device` per gli Screenshot; `Testo | Design` per il Feature Graphic).
5. **Barra di stato inferiore**: mostra il file di progetto corrente e il pallino di modifiche non salvate, la lingua attiva, la slide selezionata, le dimensioni di destinazione, la profondità della cronologia di annullamento e il riepilogo di conformità in tempo reale (`OK / Avviso / Errore`).

### Scorciatoie da tastiera

| Azione | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Annulla / Ripeti | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Salva / Salva con nome | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Apri progetto | `Cmd+O` | `Ctrl+O` |
| Esporta pacchetto asset | `Cmd+E` | `Ctrl+E` |
| Aggiungi / Duplica slide | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Cambia scheda dello studio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Ingrandisci / Riduci / Reimposta zoom | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(La digitazione del testo viene raggruppata automaticamente nella cronologia Annulla/Ripeti, così `Cmd/Ctrl+Z` annulla le modifiche logiche in modo fluido.)*

---

## 3. Progettazione degli screenshot per App Store e Google Play

1. **Gestisci le slide (1–10)**
   - Fai clic su **+ Aggiungi slide** (oppure premi `Cmd/Ctrl+N`) per creare una nuova slide.
   - Trascina qualsiasi scheda nella barra laterale sinistra per riordinarla; usa i pulsanti sulla scheda per duplicare o eliminare.
   - Apple App Store accetta **1–10** screenshot per dimensione di display; Google Play consiglia **2–8** screenshot per tipo di dispositivo.
2. **Importa gli screenshot dell'app**
   - Trascina uno screenshot **PNG / JPG / WebP** direttamente sul canvas centrale, oppure fai clic su **Scegli immagine…** nella barra HUD inferiore.
   - Nella scheda destra **`Testo`**, usa **Screenshot base** per l'immagine predefinita condivisa oppure **Immagine per lingua** per caricare uno screenshot localizzato specifico per la lingua attiva.
3. **Modifica testi localizzati e tipografia**
   - Seleziona la lingua dello store attiva dal menu a tendina con icona del globo nella barra superiore (ad esempio `en-US`, `vi`, `ja`).
   - Modifica **Badge**, **Titolo** (premi `Enter` per andare a capo manualmente) e **Sottotitolo**.
   - Scegli la tipografia **`Auto (multilingua)`** (consigliata) affinché ShipApp selezioni automaticamente i font di sistema nativi per CJK, thai, devanagari, greco, cirillico, arabo ed ebraico. Regola la **Dimensione titolo** con il cursore.
4. **Personalizza gli sfondi (scheda `Design`)**
   - Passa da **Tinta unita** a **Gradiente lineare** (con cursore angolazione) e **Bagliore Mesh** utilizzando i selettori `ColorSelect`.
   - Applica uno degli **8 pattern di sfondo**: `Nessuno`, `Puntini`, `Strisce`, `Anelli`, `Sfere`, `Onda`, `Diviso` e `Griglia luminosa`.
   - Fai clic su **Applica a tutti** per copiare lo stile su tutte le slide senza sovrascrivere i testi localizzati.
5. **Scegli layout e cornice dispositivo (scheda `Device`)**
   - Scegli tra **8 layout**: `Testo in alto`, `Testo in basso`, `Centrato`, `Inclinato a sinistra`, `Inclinato a destra`, `Diviso a sinistra`, `Diviso a destra` e `Hero Peek`.
   - Cambia cornice (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** o **Senza cornice**) e regola con precisione scala, ombra e scostamenti X/Y.
   - Puoi anche attivare le **maniglie di trascinamento** nella barra HUD inferiore e spostare blocchi di testo o cornici direttamente sul canvas con guide magnetiche di allineamento al centro.

---

## 4. 100+ modelli, design personalizzati e overlay drag-and-drop

<p align="center">
  <img src="../images/it/studio-templates.png" alt="Galleria con oltre 100 modelli e design personalizzati di ShipApp" width="100%" />
</p>

1. **Sfoglia e filtra 100 modelli integrati**
   - Fai clic su **`100+ modelli`** nella barra modalità centrale (oppure sulla scheda **`Modelli (100+)`** nella barra laterale sinistra).
   - Filtra per **10 categorie**: `Fintech`, `Social`, `Produttività`, `IA & Tech`, `E-Commerce`, `Salute`, `Gaming`, `Istruzione`, `Viaggi & Food` e `Minimal & Lusso`.
   - Combina parole chiave di ricerca con i filtri tono **Tutti / Scuro / Chiaro** per individuare rapidamente lo stile adatto.
2. **Applica o trascina i modelli sulle slide**
   - Fai clic su **Applica** per impostare lo stile della slide corrente oppure su **Tutti** per applicare il tema all'intero set di slide mantenendo intatti i tuoi testi.
   - Trascina qualsiasi scheda modello direttamente su una slide nella barra laterale sinistra oppure sull'editor del canvas.
3. **Crea e salva modelli personalizzati**
   - Inserisci un nome nella barra dei modelli e fai clic su **Salva modello** per salvare il design della slide corrente come modello riutilizzabile (archiviato sia in `.shipapp.json` sia in `~/.config/shipapp/custom_templates.json`).
   - Fai clic sull'icona personalizza/duplica su qualsiasi modello integrato per copiarlo tra i modelli **Personalizzato** e perfezionarlo ulteriormente.
4. **Elementi overlay drag-and-drop (scheda `Livelli`)**
   - Apri la scheda **`Livelli`** nell'ispettore destro per aggiungere o trascinare uno qualsiasi dei **9 elementi overlay** in coordinate esatte del canvas: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` e `ImageSticker` (PNG/JPG/WebP/SVG).
   - Regola testo, colori, larghezza, opacità e rotazione; trascina gli elementi sul canvas sfruttando le guide magnetiche di centratura oppure fai clic su elimina per rimuoverli.

---

## 5. Anteprima Storefront — App Store e Google Play

<p align="center">
  <img src="../images/it/studio-storefront.png" alt="Anteprima simulata dello Storefront su App Store e Google Play" width="100%" />
</p>

1. Fai clic su **`App Store`** o **`Play`** nella barra modalità centrale per simulare l'aspetto dell'intero carosello di screenshot su una vera scheda dello store.
2. Verifica il ritmo visivo tra slide adiacenti: alternanza dei colori di sfondo, equilibrio nella lunghezza dei titoli e leggibilità in formato miniatura.
3. Fai clic su uno screenshot qualsiasi nella galleria simulata per tornare immediatamente alla modifica di quella slide.
4. Cambia la lingua dello store attiva nel menu a tendina della barra superiore per confrontare gallerie tradotte e layout **RTL** (`ar`, `he`).

---

## 6. Studio Feature Graphic di Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/it/studio-feature-graphic.png" alt="Studio Feature Graphic di Google Play con guida dell'area sicura" width="100%" />
</p>

1. Apri la scheda **`Banner`** (`Cmd/Ctrl+2`).
2. Seleziona uno dei **3 layout banner** (`Testo a sinistra • Telefono a destra`, `Centrato minimale`, `Telefono a sinistra • Testo a destra`).
3. Modifica **Badge**, **Titolo** e **Tagline** localizzati per la lingua attiva dello store.
4. Attiva o disattiva **Mostra icona** e **Mostra telefono**. Per impostazione predefinita l'anteprima del telefono usa automaticamente la Slide 1; se preferisci, puoi trascinare o scegliere uno screenshot personalizzato.
5. Passa alla scheda **`Design`** per personalizzare colori e pattern oppure fai clic su **Sincr. colori da Slide 1** in basso per coordinare automaticamente il banner agli screenshot.
6. La **Guida area sicura** tratteggiata aiuta a mantenere titoli e icone lontani dalle aree di ritaglio di Google Play: è visibile **solo in anteprima** e non viene **mai** inclusa nei file esportati.

<p align="center">
  <img src="../images/it/output-feature-graphic.png" alt="Feature Graphic di Google Play esportato 1024x500" width="80%" />
</p>

---

## 7. Generatore di pacchetti icone app

<p align="center">
  <img src="../images/it/studio-icon-pack.png" alt="Generatore di pacchetti icone app e mockup degli store" width="100%" />
</p>

1. Apri la scheda **`Icona`** (`Cmd/Ctrl+3`).
2. Trascina o seleziona un'icona sorgente quadrata (**PNG / JPG / WebP / SVG** tramite `resvg`), oppure mantieni l'emblema monogramma integrato personalizzato con il **Nome app** e i tuoi colori.
3. Esamina l'icona attraverso **5 maschere**: `iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round` e `Adaptive FG` (area sicura al 66%).
4. Controlla la resa reale nei mockup **Schermata Home iOS** e **Scheda Google Play**, insieme alla striscia di **verifica leggibilità a dimensioni ridotte** (`96px`, `64px`, `48px`, `32px`).
5. Attiva le opzioni di esportazione sulla destra:
   - **Rimuovi alfa (App Store)**: esporta `icons/app_store/AppStore_1024x1024.png` come PNG RGB opaco a 24 bit (evita il rifiuto in App Store Connect).
   - **Esporta `AppIcon.appiconset` per Xcode**: genera 18 icone iOS ridimensionate più `Contents.json`.
   - **Esporta `res/mipmap-*` per Android**: genera `ic_launcher.png`, `ic_launcher_round.png` e `ic_launcher_foreground.png` da `mdpi` → `xxxhdpi`.
   - Esporta inoltre `icons/google_play/PlayStore_512x512.png` (PNG RGBA a 32 bit, `<= 1024 KB`).

---

## 8. Localizzazione (32 lingue dello store), controlli di conformità ed esportazione

<p align="center">
  <img src="../images/it/studio-export.png" alt="Target di esportazione, 32 lingue dello store e controllo di conformità" width="100%" />
</p>

1. Apri la scheda **`Esporta`** (`Cmd/Ctrl+4`).
2. **Scegli i target di esportazione (specifiche 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, predefinito obbligatorio), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Telefono verticale (`1080×1920`, obbligatorio), Telefono orizzontale (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Fai clic su **Consigliato** per attivare con un clic i valori predefiniti standard 2026.
3. **Aggiungi e gestisci fino a 32 lingue dello store**:
   - Fai clic su uno dei **5 pacchetti regionali con un clic**: `Global Top 5`, `Americhe`, `Sud-est asiatico`, `Europa`, `Asia orientale`.
   - Oppure seleziona singoli chip dalle **32 lingue più diffuse su App Store e Google Play** (tra cui `ar` e `he` con allineamento **RTL** automatico, oltre a `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` e lingue europee/americane).
   - Ogni riga mostra la copertura dei titoli delle slide (ad es. `4/4`) e i codici Fastlane Apple/Google mappati.
4. **Esamina il controllo di conformità dello store**:
   - Controlla il banner **Idoneità al lancio** (`OK / Avviso / Errore`) e filtra tra `Tutti`, `Avvisi` e `OK`.
   - ShipApp verifica il numero di slide, i dispositivi richiesti, i canali RGB opachi a 24 bit (zero rifiuti per trasparenza), i limiti in byte di Google Play, le dimensioni del Feature Graphic e i percorsi dei file sorgente mancanti.
   - Fai clic su **Ricontrolla** in qualsiasi momento dopo aver apportato modifiche.
5. **Esporta il pacchetto completo**:
   - Fai clic su **Esporta pacchetto completo** (oppure premi `Cmd/Ctrl+E`) e segui la barra di avanzamento in tempo reale.
   - ShipApp genera sia il layout **`Standard`** (`app_store/`, `google_play/`, `icons/`), sia **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` e file di testo SEO se è presente `store_listings`), sia **`validation_report.json`** e, opzionalmente, **`<app>_store_assets.zip`**.
   - Fai clic su **Apri cartella** per ispezionare i file esportati.

<p align="center">
  <img src="../images/it/output-screenshots.png" alt="Screenshot di esempio App Store iPhone 6.3 esportati da ShipApp" width="100%" />
</p>

---

## 9. Studio IA — Testi ASO/SEO, traduzione, design e sfondi IA

<p align="center">
  <img src="../images/it/studio-ai.png" alt="Area di lavoro di ShipApp Studio IA" width="100%" />
</p>

Apri la scheda **`Studio IA`** (`Cmd/Ctrl+5`) per collegare il tuo provider IA preferito e automatizzare copywriting, localizzazione, scelta del design e grafiche di sfondo. *(Per l'elenco completo delle variabili d'ambiente e dei modelli, consulta il [Riferimento integrazione IA](../AI.md).)*

### Passaggio 1: Configura un provider (archiviazione locale sicura)
- **Pannello sinistro → Impostazioni provider IA**: scegli `OpenAI`, `Gemini`, `Claude`, `Ollama` (locale, nessuna chiave API richiesta) oppure `Custom` (qualsiasi endpoint compatibile OpenAI come OpenRouter, Groq o vLLM).
- Inserisci **Chiave API**, **URL base** e **Modello**.
- Per i provider solo testuali (`Claude`, `Ollama`), imposta **Provider immagini** su `OpenAI` o `Gemini` se desideri generare anche immagini con l'IA.
- Fai clic su **Salva**: le credenziali vengono memorizzate esclusivamente in `~/.config/shipapp/ai_config.json` con permessi **`0600`** su Unix. **Le chiavi API non vengono mai salvate in `.shipapp.json`.**
- Fai clic su **Test connessione** per verificare il badge verde `READY`.

### Passaggio 2: Compila il brief dell'app e il tono del brand
- Descrivi funzioni principali, pubblico di destinazione ed elementi distintivi in **Cosa fa la tua app?**.
- Scegli un chip per il **Tono del brand**: `Professionale`, `Giocoso`, `Minimale` o `Deciso`.

### Passaggio 3: Avvia uno qualsiasi dei 4 flussi di lavoro IA
1. **Copywriter ASO**: riscrive badge, titoli e sottotitoli di tutte le slide e del Feature Graphic nella lingua attiva e salva i metadati SEO della scheda (`store_listings[locale]`, mostrando in tempo reale i limiti di caratteri `Play /30 • Short /80 • iOS KW /100`).
2. **Traduci e pacchetto SEO in 1 clic**: seleziona un pacchetto di lingue (`Progetto`, `Global Top 5`, `Americhe`, `Europa`, `Asia orientale`, `SEA`, `Tutte 32`), quindi fai clic su:
   - **Traduci** per tradurre slide esistenti, Feature Graphic e schede SEO.
   - **Pacchetto SEO** (attivando facoltativamente **Con sfondo IA**) per redigere testi SEO nativi e generare sfondi IA adatti culturalmente a ciascuna lingua.
3. **Art director IA**: sceglie l'abbinamento migliore tra i **100 modelli integrati** di ShipApp, genera una palette esadecimale coerente e i layout per singola slide e li applica in **un solo passaggio annullabile** (`Cmd/Ctrl+Z`).
4. **Generatore immagini IA**: scegli `Sfondo slide`, `Sfondo banner` o `Icona app`, imposta **`Tutte le lingue`** oppure **`Solo <active_locale>`** (`localized_background_images[locale]`), inserisci un prompt visivo (evitando di inserire testo negli sfondi) e fai clic su **Genera e applica**. Usa **Rimuovi sfondo** per ripristinare.

Tutti i metadati SEO generati, le motivazioni di design e i riepiloghi di traduzione compaiono immediatamente nel pannello **Anteprima output IA**.

---

## 10. CLI headless e automazione CI/CD

Usa direttamente la CLI `shipapp` negli script o nelle pipeline CI/CD:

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

Directory Fastlane generate automaticamente con `--layout both` (o `fastlane`):
- **iOS (`deliver`)**: imposta `screenshots_path` su `<out>/fastlane/screenshots`.
- **Android (`supply`)**: imposta `metadata_path` su `<out>/fastlane/metadata/android`.

---

## 11. Pubblicazione automatica con il server MCP (`shipapp-mcp`)

ShipApp include un server headless **Model Context Protocol (MCP)** stdio scritto in puro Rust (`shipapp-mcp` o `shipapp mcp`) con **45 strumenti**, **4 risorse** e **4 prompt** per collegare direttamente gli assistenti IA (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) a **Google Play Console** e **Apple App Store Connect**.

### Verifica rapida
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Flusso di pubblicazione sicuro
1. Configura il file JSON del Service Account di Google Play (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) e la chiave `.p8` di Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Aggiungi `shipapp-mcp` alla configurazione del tuo client MCP (trovi gli snippet JSON esatti nel [Riferimento server MCP](../MCP.md)).
3. Esegui **sempre prima una prova a vuoto (dry-run)** (`dry_run=true`, predefinito): controlla titoli, parole chiave, descrizioni, dimensioni delle immagini e chiamate API pianificate.
4. Avvia il caricamento live solo quando sei pronto (`dry_run=false` oppure flag CLI `--live`). Per impostazione predefinita le modifiche su Google Play restano non confermate (`commit_google_play=false` / omettendo `--commit-play`) e gli invii a revisione su Apple restano in bozza (`confirm_submit=false`) finché non confermi esplicitamente.

---

### Documentazione correlata
- **[README](../i18n/README.it.md)** — Panoramica del progetto, tabella delle specifiche store 2026 e badge CI/CD.
- **[Riferimento integrazione IA](../AI.md)** — Tutti e 5 i provider IA, variabili d'ambiente, `ai_config.json` (`0600`) e flag della CLI.
- **[Riferimento server MCP](../MCP.md)** — Configurazione credenziali, configurazioni per IDE/agenti e riferimento completo dei 45 strumenti.
