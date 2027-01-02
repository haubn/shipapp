# Guide d'utilisation de ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · [Português](USER_GUIDE.pt.md) · **Français** · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.fr.md) · [Référence d'intégration IA](../AI.md) · [Référence du serveur MCP](../MCP.md)

Bienvenue dans le **Guide d'utilisation de ShipApp**, illustré étape par étape. ShipApp est un studio de bureau Rust multiplateforme conçu avec **GPUI 0.3 / GPUI Kit 1.2** (accompagné d'une CLI headless et d'un **serveur MCP**) pour créer, valider, traduire et publier vos assets pour **Apple App Store Connect** et **Google Play Console** (spécifications 2026).

## Sommaire

1. [Démarrage rapide & installation](#1-démarrage-rapide--installation)
2. [Présentation de l'espace de travail & raccourcis clavier](#2-présentation-de-lespace-de-travail--raccourcis-clavier)
3. [Conception des captures d'écran App Store & Google Play](#3-conception-des-captures-décran-app-store--google-play)
4. [100+ modèles, designs personnalisés & calques par glisser-déposer](#4-100-modèles-designs-personnalisés--calques-par-glisser-déposer)
5. [Aperçu de la fiche store — App Store & Google Play](#5-aperçu-de-la-fiche-store--app-store--google-play)
6. [Studio de graphique de présentation Google Play (`1024 × 500`)](#6-studio-de-graphique-de-présentation-google-play-1024--500)
7. [Générateur de pack d'icônes d'application](#7-générateur-de-pack-dicônes-dapplication)
8. [Localisation (32 langues de store), conformité & export](#8-localisation-32-langues-de-store-conformité--export)
9. [Studio IA — Textes ASO/SEO, traduction, design & arrière-plans IA](#9-studio-ia--textes-asoseo-traduction-design--arrière-plans-ia)
10. [CLI headless & automatisation CI/CD](#10-cli-headless--automatisation-cicd)
11. [Publication automatique avec le serveur MCP (`shipapp-mcp`)](#11-publication-automatique-avec-le-serveur-mcp-shipapp-mcp)

---

## 1. Démarrage rapide & installation

### Option A : Télécharger les versions précompilées
Téléchargez l'archive correspondant à votre plateforme depuis **GitHub Releases** (chaque archive contient le studio/CLI `shipapp`, le serveur headless `shipapp-mcp` et `SHA256SUMS.txt`) :
- **macOS (Apple Silicon & Intel)** : `shipapp-<version>-macos-arm64.tar.gz` ou `shipapp-<version>-macos-x64.tar.gz` (contient `ShipApp.app` et `shipapp-mcp`).
- **Windows (x64 & ARM64)** : `shipapp-<version>-windows-x64.zip` (`shipapp.exe` et `shipapp-mcp.exe`).
- **Linux (x64)** : `shipapp-<version>-linux-x64.tar.gz` (`shipapp` et `shipapp-mcp`).

### Option B : Compiler depuis les sources
Prérequis : chaîne d'outils Rust (édition 2024, testée avec `rustc 1.100`).
- **Linux (Ubuntu/Debian)** :
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS** : `xcode-select --install`
- **Windows** : Visual Studio C++ Build Tools (*Desktop development with C++*).

```bash
# Launch the GPUI desktop studio
cargo run

# Build optimized release binaries (studio + MCP server)
cargo build --release -p shipapp-app -p shipapp-mcp
```

### Premier lancement & fichiers de projet
1. **Changer la langue de l'interface du studio** (20 langues, **anglais** par défaut) : cliquez sur le badge de langue (`EN`) en haut à droite de la barre d'en-tête pour ouvrir le sélecteur en 3 colonnes. Votre choix est conservé automatiquement d'un redémarrage à l'autre.
2. **Basculer entre thème sombre et thème clair** : cliquez sur l'icône soleil/lune en haut à droite de la barre d'en-tête.
3. **Créer, ouvrir ou enregistrer un projet `.shipapp.json`** :
   - Utilisez les icônes **Nouveau / Ouvrir / Enregistrer** dans la barre d'en-tête ou utilisez `Cmd/Ctrl+O` (Ouvrir), `Cmd/Ctrl+S` (Enregistrer) et `Cmd/Ctrl+Shift+S` (Enregistrer sous).
   - Vous pouvez aussi initialiser un projet de démonstration localisé directement depuis la CLI :
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Présentation de l'espace de travail & raccourcis clavier

<p align="center">
  <img src="../images/fr/studio-screenshots.png" alt="Présentation de l'espace de travail ShipApp Studio" width="100%" />
</p>

L'espace de travail ShipApp s'articule autour de cinq zones distinctes :
1. **Barre d'en-tête supérieure** : titre de l'application, boutons **Annuler / Rétablir**, onglets principaux (**Captures**, **Bannière**, **Icône**, **Exporter**, **Studio IA**), menu de la **langue de contenu** active (`en-US`), boutons **Nouveau / Ouvrir / Enregistrer**, sélecteur de **langue d'interface** (`EN`), bascule de **thème** et bouton rapide **Exporter**.
2. **Panneau gauche** : bascule entre `Diapositives (1–10)` (ajouter, dupliquer, réorganiser par glisser-déposer, supprimer) et la palette rapide `Modèles (100+)`.
3. **Scène centrale** : canevas interactif avec sélecteur de mode (`Éditeur | App Store | Play | 100+ modèles`), puces de format d'appareil (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) et barre flottante inférieure pour la navigation entre diapositives, le **zoom (`Ajuster / +/-`)**, l'activation des poignées de déplacement et le bouton **Choisir image…**.
4. **Inspecteur droit** : réglages contextuels organisés par onglets (`Contenu | Design | Calques | Appareil` pour les captures ; `Contenu | Design` pour la bannière de présentation).
5. **Barre d'état inférieure** : affiche le fichier de projet courant et l'indicateur de modifications non enregistrées, la langue active, la diapositive sélectionnée, les dimensions cibles, l'historique d'annulation et le résumé de conformité en direct (`Conforme / Avertissement / Erreur`).

### Raccourcis clavier

| Action | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Annuler / Rétablir | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Enregistrer / Enregistrer sous | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Ouvrir un projet | `Cmd+O` | `Ctrl+O` |
| Exporter le pack d'assets | `Cmd+E` | `Ctrl+E` |
| Ajouter / dupliquer une diapositive | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Changer d'onglet du studio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Zoom avant / arrière / réinitialiser | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(La saisie de texte est automatiquement regroupée dans Annuler/Rétablir afin que `Cmd/Ctrl+Z` revienne en arrière par modification logique.)*

---

## 3. Conception des captures d'écran App Store & Google Play

1. **Gérer les diapositives (1–10)**
   - Cliquez sur **+ Ajouter une diapositive** (ou appuyez sur `Cmd/Ctrl+N`) pour créer une diapositive.
   - Faites glisser une carte de diapositive dans le panneau gauche pour la réorganiser ; utilisez ses boutons pour la dupliquer ou la supprimer.
   - L'Apple App Store accepte **1 à 10** captures par taille d'écran ; Google Play recommande **2 à 8** captures par type d'appareil.
2. **Importer les captures de l'application**
   - Glissez-déposez une capture **PNG / JPG / WebP** directement sur le canevas central, ou cliquez sur **Choisir image…** dans la barre inférieure.
   - Dans l'onglet **`Contenu`** à droite, utilisez **Capture de base** pour l'image partagée par défaut, ou **Remplacement par langue** pour fournir une capture localisée spécifique à la langue active.
3. **Éditer les textes localisés & la typographie**
   - Sélectionnez la langue de store active dans le menu déroulant en forme de globe dans l'en-tête (par ex. `en-US`, `vi`, `ja`).
   - Modifiez le **Badge**, le **Titre** (appuyez sur `Enter` pour insérer un saut de ligne manuel) et le **Sous-titre**.
   - Choisissez la typographie **`Auto (Multilingue)`** (recommandé) afin que ShipApp sélectionne automatiquement les polices système natives pour le CJK, le thaï, le dévanagari, le grec, le cyrillique, l'arabe et l'hébreu. Ajustez la **Taille du titre** à l'aide du curseur.
4. **Personnaliser l'arrière-plan (onglet `Design`)**
   - Basculez entre **Uni**, **Dégradé linéaire** (avec curseur d'angle) et **Lueur mesh** grâce aux sélecteurs `ColorSelect`.
   - Appliquez l'un des **8 motifs d'arrière-plan** : `Aucun`, `Points`, `Rayures`, `Anneaux`, `Orbes`, `Vague`, `Séparation` et `Grille lumineuse`.
   - Cliquez sur **Tout appliquer** pour recopier le style sur toutes les diapositives sans écraser les textes localisés.
5. **Choisir la mise en page & le cadre d'appareil (onglet `Appareil`)**
   - Sélectionnez l'une des **8 mises en page** : `Texte en haut`, `Texte en bas`, `Centré`, `Incliné gauche`, `Incliné droite`, `Split gauche`, `Split droite` et `Aperçu Hero`.
   - Changez le cadre d'appareil (**iPhone Dynamic Island**, **Android à poinçon**, **iPad/Tablette** ou **Sans cadre**) puis ajustez l'échelle, l'ombre et les décalages X/Y.
   - Vous pouvez également activer les **poignées de déplacement** dans la barre inférieure pour déplacer les blocs de texte ou les appareils directement sur le canevas avec des guides magnétiques de centrage.

---

## 4. 100+ modèles, designs personnalisés & calques par glisser-déposer

<p align="center">
  <img src="../images/fr/studio-templates.png" alt="Galerie de 100+ modèles & designs personnalisés ShipApp" width="100%" />
</p>

1. **Parcourir & filtrer 100 modèles intégrés**
   - Cliquez sur **`100+ modèles`** dans la barre de mode centrale (ou ouvrez l'onglet **`Modèles (100+)`** dans le panneau gauche).
   - Filtrez par **10 catégories** : `Fintech`, `Social`, `Productivité`, `IA & Tech`, `E-commerce`, `Santé`, `Jeux`, `Éducation`, `Voyage & Cuisine` et `Minimaliste & Luxe`.
   - Combinez la recherche par mots-clés avec les filtres de tonalité **Tous / Sombre / Clair** pour trouver rapidement le style idéal.
2. **Appliquer ou glisser des modèles sur vos diapositives**
   - Cliquez sur **Appliquer** pour habiller la diapositive active, ou sur **Tout** pour appliquer le thème à l'ensemble du jeu tout en conservant vos textes.
   - Faites glisser n'importe quelle carte de modèle directement sur une carte du panneau gauche ou sur le canevas de l'éditeur.
3. **Créer & enregistrer des modèles personnalisés**
   - Saisissez un nom dans la barre des modèles puis cliquez sur **Sauver modèle** pour conserver le design courant comme modèle réutilisable (enregistré à la fois dans `.shipapp.json` et dans `~/.config/shipapp/custom_templates.json`).
   - Cliquez sur l'icône de personnalisation/duplication d'un modèle intégré pour le copier dans les modèles **Personnalisés** et l'affiner librement.
4. **Éléments superposés par glisser-déposer (onglet `Calques`)**
   - Ouvrez l'onglet **`Calques`** dans l'inspecteur droit pour ajouter ou glisser l'un des **9 éléments superposés** aux coordonnées exactes du canevas : `BadgePill`, `MetricCard`, `TextCallout`, `Shape` et `ImageSticker` (PNG/JPG/WebP/SVG).
   - Ajustez le texte, les couleurs, la largeur, l'opacité et la rotation ; positionnez les éléments sur le canevas grâce aux guides magnétiques ou cliquez sur supprimer pour les retirer.

---

## 5. Aperçu de la fiche store — App Store & Google Play

<p align="center">
  <img src="../images/fr/studio-storefront.png" alt="Aperçu simulé des fiches App Store & Google Play" width="100%" />
</p>

1. Cliquez sur **`App Store`** ou **`Play`** dans la barre de mode centrale pour simuler l'affichage réel de tout votre carrousel sur une fiche de store.
2. Vérifiez le rythme visuel entre diapositives voisines : alternance des couleurs de fond, équilibre des longueurs de titres et lisibilité en miniature.
3. Cliquez sur n'importe quelle capture dans la galerie simulée pour revenir immédiatement à l'édition de la diapositive correspondante.
4. Changez la langue de store active dans le menu déroulant supérieur pour comparer les galeries traduites et les mises en page **RTL** (`ar`, `he`) côte à côte.

---

## 6. Studio de graphique de présentation Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/fr/studio-feature-graphic.png" alt="Studio de graphique de présentation Google Play avec zone de sécurité" width="100%" />
</p>

1. Ouvrez l'onglet **`Bannière`** (`Cmd/Ctrl+2`).
2. Choisissez l'une des **3 mises en page de bannière** (`Texte gauche • Téléphone droite`, `Centré minimaliste`, `Téléphone gauche • Texte droite`).
3. Modifiez le **Badge**, le **Titre** et l'**Accroche** localisés pour la langue de store active.
4. Activez ou désactivez **Afficher l'icône de l'app** et **Afficher l'aperçu téléphone**. Par défaut, l'aperçu téléphone utilise la diapositive 1 ; vous pouvez y déposer ou choisir une capture dédiée.
5. Passez à l'onglet **`Design`** pour ajuster les couleurs et les motifs, ou cliquez sur **Synchroniser les couleurs depuis la diapositive 1** en bas pour harmoniser automatiquement vos visuels.
6. Le **guide de zone de sécurité** en pointillés vous aide à garder titres et icônes hors des zones de rognage de Google Play : il s'agit d'un repère **d'aperçu uniquement**, qui n'est **jamais** inclus dans les fichiers exportés.

<p align="center">
  <img src="../images/fr/output-feature-graphic.png" alt="Graphique de présentation Google Play exporté en 1024x500" width="80%" />
</p>

---

## 7. Générateur de pack d'icônes d'application

<p align="center">
  <img src="../images/fr/studio-icon-pack.png" alt="Générateur de pack d'icônes d'application et maquettes de store" width="100%" />
</p>

1. Ouvrez l'onglet **`Icône`** (`Cmd/Ctrl+3`).
2. Déposez ou parcourez une icône source carrée (**PNG / JPG / WebP / SVG** via `resvg`), ou conservez l'emblème monogramme intégré personnalisé avec le **nom de votre app** et vos couleurs.
3. Inspectez votre icône avec **5 masques** : `Squircle iOS`, `App Store brut`, `Google Play`, `Android rond` et `Adaptive FG` (zone de sécurité de 66 %).
4. Contrôlez le rendu en contexte réel sur les maquettes **Écran d'accueil iOS** et **Fiche Google Play**, ainsi que sur la bande de **lisibilité en petite taille** (`96px`, `64px`, `48px`, `32px`).
5. Activez les options d'export à droite :
   - **Aplatir le canal alpha pour l'App Store** : exporte `icons/app_store/AppStore_1024x1024.png` en PNG RVB opaque 24 bits (évite tout rejet App Store Connect).
   - **Exporter `AppIcon.appiconset` pour Xcode** : génère 18 icônes iOS redimensionnées accompagnées de `Contents.json`.
   - **Exporter `res/mipmap-*` pour Android** : génère `ic_launcher.png`, `ic_launcher_round.png` et `ic_launcher_foreground.png` de `mdpi` → `xxxhdpi`.
   - Exporte également `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32 bits, `<= 1024 KB`).

---

## 8. Localisation (32 langues de store), conformité & export

<p align="center">
  <img src="../images/fr/studio-export.png" alt="Cibles d'export, 32 langues de store et vérification de conformité" width="100%" />
</p>

1. Ouvrez l'onglet **`Exporter`** (`Cmd/Ctrl+4`).
2. **Choisir les cibles d'export (spécifications 2026)** :
   - **Apple App Store Connect** : iPhone `6.3"` (`1206×2622`, défaut obligatoire), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console** : Téléphone portrait (`1080×1920`, obligatoire), Téléphone paysage (`1920×1080`), Tablette `7"` (`1200×1920`), Tablette `10"` (`1600×2560`).
   - Cliquez sur **Recommandé** pour activer les formats standard 2026 en un clic.
3. **Ajouter & gérer jusqu'à 32 langues de store** :
   - Cliquez sur l'un des **5 packs régionaux en un clic** : `Top 5 mondial`, `Amériques`, `Asie du Sud-Est`, `Europe`, `Asie de l'Est`.
   - Ou sélectionnez des langues individuellement parmi les **32 langues populaires d'App Store et Google Play** (incluant `ar` et `he` avec alignement **RTL** automatique, ainsi que `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` et les langues européennes/américaines).
   - Chaque ligne affiche la couverture des titres de diapositives (par ex. `4/4`) ainsi que les codes Fastlane Apple/Google correspondants.
4. **Vérifier la conformité store** :
   - Consultez le bandeau **Préparation au lancement** (`Conforme / Avertissement / Erreur`) et filtrez entre `Tout`, `Problèmes` et `Conforme`.
   - ShipApp contrôle le nombre de diapositives, les cibles obligatoires, les canaux RVB opaques 24 bits (zéro rejet lié à la transparence), les limites de poids Google Play, les dimensions de la bannière et les chemins sources manquants.
   - Cliquez sur **Revérifier** à tout moment après vos modifications.
5. **Exporter tout le pack** :
   - Cliquez sur **Exporter tout le pack** (ou appuyez sur `Cmd/Ctrl+E`) et suivez la barre de progression en direct.
   - ShipApp génère à la fois l'arborescence **`Standard`** (`app_store/`, `google_play/`, `icons/`), **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` et les fichiers texte SEO si `store_listings` est renseigné), **`validation_report.json`** et une archive optionnelle **`<app>_store_assets.zip`**.
   - Cliquez sur **Ouvrir dossier** pour inspecter les fichiers exportés.

<p align="center">
  <img src="../images/fr/output-screenshots.png" alt="Exemples de captures App Store iPhone 6.3 exportées par ShipApp" width="100%" />
</p>

---

## 9. Studio IA — Textes ASO/SEO, traduction, design & arrière-plans IA

<p align="center">
  <img src="../images/fr/studio-ai.png" alt="Espace de travail du Studio IA ShipApp" width="100%" />
</p>

Ouvrez l'onglet **`Studio IA`** (`Cmd/Ctrl+5`) pour connecter votre fournisseur d'IA préféré et automatiser la rédaction, la localisation, la direction artistique et la génération d'arrière-plans. *(Pour l'ensemble des variables d'environnement et modèles pris en charge, consultez la [Référence d'intégration IA](../AI.md).)*

### Étape 1 : Configurer un fournisseur (stockage local sécurisé)
- **Panneau gauche → Paramètres du fournisseur IA** : choisissez `OpenAI`, `Gemini`, `Claude`, `Ollama` (local, sans clé API) ou `Personnalisé` (tout point de terminaison compatible OpenAI comme OpenRouter, Groq ou vLLM).
- Saisissez votre **clé API**, votre **URL de base** et votre **modèle**.
- Pour les fournisseurs texte uniquement (`Claude`, `Ollama`), réglez **Fournisseur d'images de substitution** sur `OpenAI` ou `Gemini` si vous souhaitez aussi générer des images par IA.
- Cliquez sur **Enregistrer** — les identifiants sont stockés exclusivement dans `~/.config/shipapp/ai_config.json` avec les permissions **`0600`** sous Unix. **Les clés API ne sont jamais écrites dans `.shipapp.json`.**
- Cliquez sur **Tester la connexion** pour vérifier le badge vert `READY`.

### Étape 2 : Renseigner le brief de votre app & le ton de marque
- Décrivez les fonctionnalités clés, le public cible et les atouts différenciants de votre application dans **Que fait votre application ?**.
- Choisissez un **ton de marque** : `Professionnel`, `Ludique`, `Minimaliste` ou `Audacieux`.

### Étape 3 : Lancer l'un des 4 workflows IA
1. **Rédacteur ASO** : réécrit les badges, titres et sous-titres de toutes les diapositives ainsi que la bannière de présentation dans la langue active, et enregistre les métadonnées SEO de la fiche (`store_listings[locale]`, avec suivi en direct des limites `Play /30 • Short /80 • iOS KW /100`).
2. **Traduction & pack SEO en 1 clic** : sélectionnez un pack de langues (`Projet`, `Top 5 mondial`, `Amériques`, `Europe`, `Asie de l'Est`, `SEA`, `Les 32`), puis cliquez sur :
   - **Traduire** pour traduire les diapositives existantes, la bannière et les fiches SEO.
   - **Pack SEO complet** (option **Avec fond IA** disponible) pour rédiger des textes SEO natifs et générer des arrière-plans IA culturellement adaptés à chaque langue.
3. **Directeur artistique IA** : choisit la meilleure correspondance parmi les **100 modèles intégrés** de ShipApp, compose une palette hexadécimale cohérente ainsi que les mises en page par diapositive, et applique le tout en **une seule action annulable** (`Cmd/Ctrl+Z`).
4. **Générateur d'images IA** : choisissez `Fond diapo`, `Fond bannière` ou `Icône d'app`, sélectionnez **`Toutes les langues`** ou **`Seulement <active_locale>`** (`localized_background_images[locale]`), entrez un prompt visuel (évitez d'inclure du texte dans les arrière-plans) et cliquez sur **Générer & appliquer**. Utilisez **Effacer fond** pour revenir en arrière.

L'ensemble des métadonnées SEO générées, des justifications design et des résumés de traduction s'affiche immédiatement dans le panneau **Aperçu des résultats IA**.

---

## 10. CLI headless & automatisation CI/CD

Utilisez directement la CLI `shipapp` dans vos scripts ou pipelines CI/CD :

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

Dossiers Fastlane générés automatiquement avec `--layout both` (ou `fastlane`) :
- **iOS (`deliver`)** : définissez `screenshots_path` sur `<out>/fastlane/screenshots`.
- **Android (`supply`)** : définissez `metadata_path` sur `<out>/fastlane/metadata/android`.

---

## 11. Publication automatique avec le serveur MCP (`shipapp-mcp`)

ShipApp intègre un serveur **Model Context Protocol (MCP)** stdio headless en pur Rust (`shipapp-mcp` ou `shipapp mcp`) offrant **45 outils**, **4 ressources** et **4 prompts**, afin de connecter les assistants IA (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) directement à **Google Play Console** et **Apple App Store Connect**.

### Vérification rapide
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Workflow de publication sécurisé
1. Configurez votre fichier JSON de compte de service Google Play (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) et votre clé `.p8` Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Ajoutez `shipapp-mcp` à la configuration de votre client MCP (voir les extraits JSON exacts dans la [Référence du serveur MCP](../MCP.md)).
3. Lancez toujours une **simulation à blanc d'abord** (`dry_run=true`, par défaut) : vérifiez les titres, mots-clés, descriptions, dimensions d'images et appels API prévus.
4. N'exécutez l'envoi réel que lorsque tout est prêt (`dry_run=false` ou `--live` en CLI). Les modifications Google Play restent non validées par défaut (`commit_google_play=false` / sans `--commit-play`), et les soumissions Apple App Review restent en brouillon (`confirm_submit=false`) jusqu'à votre confirmation explicite.

---

### Documentation connexe
- **[README](../i18n/README.fr.md)** — Présentation du projet, tableau des spécifications store 2026 et badges CI/CD.
- **[Référence d'intégration IA](../AI.md)** — Les 5 fournisseurs IA, variables d'environnement, `ai_config.json` (`0600`) et options CLI.
- **[Référence du serveur MCP](../MCP.md)** — Configuration des identifiants, paramètres IDE/agents et référence complète des 45 outils.
