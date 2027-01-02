<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Studio App Store & Google Play sur GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · [Português](README.pt.md) · **Français** · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Guide d’utilisation — Documentation illustrée étape par étape](../guides/USER_GUIDE.fr.md)**

**ShipApp** est un studio de bureau Rust multiplateforme construit avec **GPUI 0.3 / GPUI Kit 1.2** (accompagné d'une CLI headless et d'un **serveur MCP**) qui génère, valide et publie des packs d'assets complets pour **Apple App Store Connect** et **Google Play Console** (dimensions 2026).

<p align="center">
  <img src="../images/fr/studio-screenshots.png" alt="ShipApp — Studio de captures d'écran sur GPUI" width="100%" />
</p>

## Interface du studio

| Galerie de 100+ modèles & designs personnalisés (glisser-déposer) | Aperçu de la fiche store (App Store / Google Play) |
| :---: | :---: |
| ![Galerie de 100+ modèles](../images/fr/studio-templates.png) | ![Aperçu de la fiche store](../images/fr/studio-storefront.png) |

| Studio de graphique de présentation (`1024 × 500`) | Pack d'icônes d'application & maquettes réalistes |
| :---: | :---: |
| ![Studio de graphique de présentation](../images/fr/studio-feature-graphic.png) | ![Pack d'icônes d'application](../images/fr/studio-icon-pack.png) |

### Export, préparation au lancement & 32 langues de store
<p align="center">
  <img src="../images/fr/studio-export.png" alt="Export, préparation au lancement & 32 langues de store" width="100%" />
</p>

## Exemples d'assets exportés directement depuis ShipApp

### Captures d'écran App Store — iPhone 6,3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/fr/output-screenshots.png" alt="Exemples de captures d'écran App Store iPhone 6,3 pouces exportées par ShipApp" width="100%" />
</p>

### Graphique de présentation Google Play (`1024 × 500 px`, repères de zone de sécurité masqués automatiquement)
<p align="center">
  <img src="../images/fr/output-feature-graphic.png" alt="Graphique de présentation Google Play 1024×500 exporté par ShipApp" width="80%" />
</p>

## Fonctionnalités principales

1. **Studio de captures d'écran, 100+ modèles & canevas glisser-déposer**
   - Gérez de 1 à 10 diapositives : ajouter, dupliquer, **réorganiser par glisser-déposer** et supprimer ; la barre latérale gauche bascule entre `Diapositives | Modèles (100+)`.
   - La barre de mode centrale bascule entre `Éditeur | App Store | Play | 100+ Modèles` avec un HUD de zoom flottant (`Ajuster / +/-`) et une option pour activer le déplacement des cadres.
   - **100 modèles intégrés** répartis en **10 catégories** (`Fintech`, `Social`, `Productivité`, `IA & Tech`, `E-commerce`, `Santé`, `Jeux`, `Éducation`, `Voyage & Gastronomie`, `Minimalisme & Luxe`) avec recherche, filtres sombre/clair et **8 motifs d'arrière-plan** (`Aucun`, `Points`, `Rayures`, `Anneaux`, `Orbes`, `Vague`, `Séparation`, `Grille lumineuse`).
   - **Modèles personnalisés** : enregistrez n'importe quelle diapositive comme modèle réutilisable ou dupliquez un modèle existant (enregistrés dans `.shipapp.json` et `~/.config/shipapp/custom_templates.json`).
   - **Glisser-déposer façon Canva** : déposez des modèles sur le canevas ou sur les cartes de diapositives ; glissez **9 éléments de superposition** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) depuis l'onglet **`Calques`** directement aux coordonnées exactes ; déplacez les blocs de texte, les cadres d'appareils et les superpositions grâce aux **guides d'alignement magnétique au centre** et à la suppression rapide.
   - **8 mises en page schématiques** (`Texte en haut`, `Texte en bas`, `Centré`, `Inclinaison gauche`, `Inclinaison droite`, `Séparation gauche`, `Séparation droite`, `Aperçu héros`) avec les modes iPhone Dynamic Island, Android poinçon, iPad/tablette et **Sans cadre**.
   - Arrière-plans uni, dégradé linéaire et lueur maillée (*Mesh Glow*) avec `ColorSelect` et import d'images **PNG / JPG / WebP** par glisser-déposer.
2. **Studio de graphique de présentation Google Play (`1024 × 500`)**
   - 3 cartes visuelles de mise en page de bannière, synchronisation des couleurs en un clic depuis la diapositive 1, `Textarea` multiligne, `ColorSelect` et import direct de captures d'écran par glisser-déposer.
   - Les repères de zone de sécurité sont affichés **en aperçu uniquement** et automatiquement masqués lors de l'export.
3. **Générateur de pack d'icônes d'application**
   - Glissez-déposez ou parcourez une image source PNG / JPG / WebP / **SVG** (`resvg`).
   - Aperçu instantané sur 5 masques (`Squircle iOS`, `App Store brut`, `Google Play`, `Android rond`, `Adaptatif (avant-plan)`), **maquettes de l'écran d'accueil iOS et du Google Play Store**, ainsi qu'une bande de lisibilité en petite taille.
   - Fichiers exportés :
     - `icons/app_store/AppStore_1024x1024.png` (PNG RGB 24 bits, sans canal alpha)
     - `icons/google_play/PlayStore_512x512.png` (PNG RGBA 32 bits, `<= 1024 Ko`)
     - `icons/ios/AppIcon.appiconset/` avec `Contents.json` pour Xcode (18 tailles)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Multilingue : 32 langues de store populaires & rendu multi-scripts / RTL**
   - Prend en charge **32 langues populaires d'App Store Connect & Google Play Console** (`en-US` par défaut, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) ainsi que des balises BCP-47 personnalisées.
   - **5 packs régionaux en un clic** : `Top 5 mondial`, `Amériques`, `Asie du Sud-Est`, `Europe`, `Asie de l'Est`.
   - Textes de départ par langue, **correspondance des codes Fastlane iOS/Play**, matrice de couverture des diapositives et remplacements de captures d'écran par langue.
   - Sélection automatique des polices système pour **CJK**, **thaï**, **devanagari**, **grec**, **cyrillique** et **vietnamien**, ainsi que l'alignement **RTL** automatique pour l'**arabe** (`ar`) et l'**hébreu** (`he`).
5. **Validateur de conformité automatisé & préparation au lancement**
   - Bannière de préparation au lancement avec filtres `Tout / Erreur / Avertissement / Validé` et vérifications post-export des en-têtes binaires (dimensions, canaux alpha RGB8/RGBA8, limites de taille en octets, chemins des images sources).
   - Génère `validation_report.json` aux côtés des assets exportés.
6. **Export Standard / Fastlane (`deliver` & `supply`) / Les deux + ZIP**
   - Barre de progression de l'export en temps réel dans l'onglet Export.
   - Standard : `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane : `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` et `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Archive `<app>_store_assets.zip` optionnelle.
7. **UX du studio de bureau : 20 langues d'interface (anglais par défaut), Annuler/Rétablir, raccourcis, barre d'état & thèmes**
   - **20 langues d'interface du studio** (**anglais** par défaut) via un menu contextuel à 3 colonnes dans l'en-tête avec mise à jour en direct des textes indicatifs et persistance : `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - Historique borné **Annuler / Rétablir** avec regroupement de la saisie (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Raccourcis : `Cmd/Ctrl+S` (Enregistrer), `Cmd/Ctrl+Shift+S` (Enregistrer sous), `Cmd/Ctrl+O` (Ouvrir), `Cmd/Ctrl+E` (Exporter), `Cmd/Ctrl+N` (Nouvelle diapositive), `Cmd/Ctrl+D` (Dupliquer la diapositive), `Cmd/Ctrl+1..4` (Onglets), `Cmd/Ctrl+=/- /0` (Zoom).
   - Barre d'état inférieure affichant le fichier projet / l'état non enregistré, la langue, la spécification cible, la profondeur d'annulation et le badge de conformité.
   - Changement instantané de **thème sombre / clair**.
8. **Serveur MCP pour Google Play Console & Apple App Store Connect (`shipapp-mcp`)**
   - Serveur stdio headless **Model Context Protocol (MCP)** écrit en pur Rust (`rustls`, `ring` RS256, `p256` ES256 — aucune dépendance OpenSSL ni GUI), distribué sous les deux formes `shipapp-mcp` et `shipapp mcp`.
   - Expose **36 outils**, **3 ressources** et **3 prompts** couvrant l'API Google Play Android Publisher v3 (modifications, fiches, téléversement de captures d'écran / icônes / graphique de présentation, canaux de publication, bundles AAB, avis), l'API Apple App Store Connect v1 (applications, versions, localisations, téléversement de captures d'écran en 3 étapes avec vérification MD5, builds, groupes bêta TestFlight, avis, soumissions en révision), ainsi que les passerelles de validation/export/synchronisation de ShipApp.
   - Valeurs par défaut sûres : modifications non validées (`commit=false`), synchronisation des assets en simulation (`dry_run=true`), soumissions App Review en brouillon (`confirm_submit=false`), aucune journalisation de secrets et aucun transfert de jeton Bearer vers les URL de téléversement Apple pré-signées. Consultez **[docs/MCP.md](../MCP.md)** pour la configuration complète et les exemples de clients.

## Spécifications des assets de store 2026

| Plateforme | Cible | Dimensions | Format d'export |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6,3" Dynamic Island *(requis)* | `1206 × 2622` | PNG / JPEG RGB 24 bits (sans alpha) |
| Apple App Store | iPhone 6,9" Pro Max | `1320 × 2868` | PNG / JPEG RGB 24 bits (sans alpha) |
| Apple App Store | iPhone 6,5" Face ID | `1284 × 2778` | PNG / JPEG RGB 24 bits (sans alpha) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG / JPEG RGB 24 bits (sans alpha) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG / JPEG RGB 24 bits (sans alpha) |
| Google Play | Téléphone portrait *(2 à 8 images requises)* | `1080 × 1920` | PNG / JPEG RGB 24 bits (`<= 8 Mo`) |
| Google Play | Téléphone paysage | `1920 × 1080` | PNG / JPEG RGB 24 bits (`<= 8 Mo`) |
| Google Play | Tablette 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG / JPEG RGB 24 bits (`<= 8 Mo`) |
| Google Play | Graphique de présentation | `1024 × 500` | PNG / JPEG RGB 24 bits (sans alpha) |
| Icônes de store | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (sans alpha) / RGBA8 (`<= 1024 Ko`) |

## Prérequis système

- Chaîne d'outils **Rust** (édition 2024, testée avec `rustc 1.100`).
- **Linux (Ubuntu/Debian)** :
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS** : Xcode Command Line Tools (`xcode-select --install`).
- **Windows** : Visual Studio C++ Build Tools (Développement Desktop en C++).

## Utilisation

### Lancer le studio de bureau GPUI
```bash
cargo run
```

### CLI headless pour CI/CD
```bash
# Générer un projet de démonstration (anglais en-US par défaut, avec exemple de traduction VI)
cargo run -- init-demo ./demo.shipapp.json

# Valider selon les règles App Store & Google Play 2026 (prend en charge les 20 codes de langue de l'interface)
cargo run -- validate ./demo.shipapp.json --lang en

# Exporter le pack complet d'assets (Standard + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Intégration Fastlane :
- **iOS (`deliver`)** : définissez `screenshots_path` sur `<out>/fastlane/screenshots`.
- **Android (`supply`)** : définissez `metadata_path` sur `<out>/fastlane/metadata/android`.

### Démarrage rapide du serveur MCP (`shipapp-mcp`)
```bash
# Compiler le binaire MCP headless (sans dépendances GUI)
cargo build -p shipapp-mcp --release

# Vérifier les identifiants Google Play & App Store Connect en toute sécurité (aucun secret affiché)
./target/release/shipapp-mcp --check-auth

# Lancer le serveur MCP stdio (autonome ou via le binaire principal)
./target/release/shipapp-mcp
# ou : cargo run -- mcp
```

Les instructions complètes de configuration, les variables d'environnement, les configurations Antigravity/Claude/Cursor/VS Code et la référence des 36 outils se trouvent dans **[docs/MCP.md](../MCP.md)**.

## Tests

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI & Release)

Deux workflows automatisés compilent pour **macOS (ARM64 & Intel)**, **Windows (x64 & ARM64)** et **Linux (x64)** sur **4 runners en parallèle** :

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)** : s'exécute lors des pushs sur `main`, des Pull Requests et des déclenchements `workflow_dispatch`.
  - `lint-and-test` : exécute `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` et `cargo test -p shipapp-app --locked`.
  - `build` : compile les binaires release pour `shipapp` et `shipapp-mcp` sur `macos-15-intel` (ARM64 + x86_64 avec `lipo -archs`), `windows-latest` et `ubuntu-latest`, exécute des tests rapides CLI + `--check-auth` et téléverse les archives avec leurs sommes de contrôle `.sha256`.
  - Prend en charge l'entrée `workflow_dispatch` `macos_runner` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)** : s'exécute sur les tags `v*` (ou `workflow_dispatch`), empaquette les archives `shipapp` + `shipapp-mcp` avec `SHA256SUMS.txt` et publie une **GitHub Release** :
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Architecture du workspace

- `crates/shipapp-core` : modèle de projet (`.shipapp.json`), spécifications de store 2026, i18n de l'interface en 20 langues (anglais par défaut), 32 langues de store, 100+ modèles, moteur de rendu CPU (`tiny-skia` + `cosmic-text` + `resvg`), validateur de conformité et exportateur par lots / ZIP.
- `crates/shipapp-mcp` : serveur MCP stdio headless (`shipapp-mcp`) pour l'API Google Play Android Publisher v3, l'API Apple App Store Connect v1 et les passerelles de synchronisation d'assets ShipApp (pur Rust `rustls` + `ring` + `p256`).
- `crates/shipapp-app` : studio de bureau GPUI (`gpui-kit`) + CLI (`clap`, incluant `shipapp mcp`).
