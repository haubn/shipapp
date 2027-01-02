<p align="center">
  <img src="../../assets/icon/shipapp-icon-256.png" alt="ShipApp Logo" width="108" />
</p>

# ShipApp — Estúdio para App Store e Google Play em GPUI

[![CI](https://github.com/haubn/shipapp/actions/workflows/ci.yml/badge.svg)](https://github.com/haubn/shipapp/actions/workflows/ci.yml)

[English](../../README.md) · [简体中文](README.zh-Hans.md) · [繁體中文](README.zh-Hant.md) · [日本語](README.ja.md) · [한국어](README.ko.md) · [Español](README.es.md) · **Português** · [Français](README.fr.md) · [Deutsch](README.de.md) · [Italiano](README.it.md) · [Русский](README.ru.md) · [العربية](README.ar.md) · [हिन्दी](README.hi.md) · [Tiếng Việt](README.vi.md) · [Bahasa Indonesia](README.id.md) · [ภาษาไทย](README.th.md) · [Türkçe](README.tr.md) · [Nederlands](README.nl.md) · [Polski](README.pl.md) · [Bahasa Melayu](README.ms.md)

📖 **[Guia do usuário — Documentação ilustrada passo a passo](../guides/USER_GUIDE.pt.md)**

O **ShipApp** é um estúdio desktop multiplataforma em Rust construído com **GPUI 0.3 / GPUI Kit 1.2** (além de uma CLI headless e um **servidor MCP**) que gera, valida e publica pacotes completos de ativos para **Apple App Store Connect** e **Google Play Console** (dimensões de 2026).

<p align="center">
  <img src="../images/pt/studio-screenshots.png" alt="ShipApp — Estúdio de Capturas de Tela em GPUI" width="100%" />
</p>

## Interface do Estúdio

| Galeria com 100+ Modelos e Designs Personalizados (Arrastar e Soltar) | Prévia da Loja (App Store / Google Play) |
| :---: | :---: |
| ![Galeria com 100+ Modelos](../images/pt/studio-templates.png) | ![Prévia da Loja](../images/pt/studio-storefront.png) |

| Estúdio de Gráfico de Recursos (`1024 × 500`) | Pacote de Ícones do App e Mockups Reais |
| :---: | :---: |
| ![Estúdio de Gráfico de Recursos](../images/pt/studio-feature-graphic.png) | ![Pacote de Ícones do App](../images/pt/studio-icon-pack.png) |

### Exportação, Prontidão para Lançamento e 32 Idiomas de Loja
<p align="center">
  <img src="../images/pt/studio-export.png" alt="Exportação, Prontidão para Lançamento e 32 Idiomas de Loja" width="100%" />
</p>

## Ativos de Exemplo Exportados Diretamente pelo ShipApp

### Capturas de Tela da App Store — iPhone 6.3" (`1206 × 2622 px`)
<p align="center">
  <img src="../images/pt/output-screenshots.png" alt="Exemplos de capturas de tela para iPhone 6.3 da App Store exportadas pelo ShipApp" width="100%" />
</p>

### Gráfico de Recursos do Google Play (`1024 × 500 px`, guias de zona segura ocultadas automaticamente)
<p align="center">
  <img src="../images/pt/output-feature-graphic.png" alt="Gráfico de Recursos do Google Play 1024x500 exportado pelo ShipApp" width="80%" />
</p>

## Principais Recursos

1. **Estúdio de Capturas de Tela, 100+ Modelos e Tela de Arrastar e Soltar**
   - Gerencie de 1 a 10 slides: adicione, duplique, **reordene arrastando e soltando** e exclua; a barra lateral esquerda alterna entre `Slides | Predefinições (100+)`.
   - A barra de modo central alterna entre `Editor | App Store | Play | 100+ Predefinições` com HUD flutuante de zoom (`Ajustar / +/-`) e alternador para arrastar a moldura.
   - **100 modelos integrados** em **10 categorias** (`Fintech`, `Social`, `Produtividade`, `IA e Tecnologia`, `E-Commerce`, `Saúde`, `Jogos`, `Educação`, `Viagens e Gastronomia`, `Minimalista e Luxo`) com busca, filtros escuro/claro e **8 padrões de fundo** (`Nenhum`, `Pontos`, `Listras`, `Anéis`, `Orbes`, `Onda`, `Dividido`, `Grade Luminosa`).
   - **Modelos Personalizados**: salve qualquer slide como um modelo reutilizável ou duplique qualquer predefinição (persistido em `.shipapp.json` e `~/.config/shipapp/custom_templates.json`).
   - **Arrastar e Soltar no estilo Canva**: arraste modelos para a tela ou cartões de slide; arraste **9 elementos de sobreposição** (`BadgePill`, `MetricCard`, `TextCallout`, `Shape`, `ImageSticker`) da aba **`Camadas`** (`Layers`) diretamente para coordenadas exatas; mova blocos de texto, molduras de dispositivo e sobreposições com **guias magnéticas de alinhamento central** e exclusão rápida.
   - **8 layouts esquemáticos** (`Texto em cima`, `Texto embaixo`, `Centralizado`, `Inclinado à esquerda`, `Inclinado à direita`, `Dividido à esquerda`, `Dividido à direita`, `Hero Peek`) com modos iPhone Dynamic Island, Android com câmera perfurada (punch-hole), iPad/Tablet e **Sem Moldura** (`Frameless`).
   - Fundos sólidos, em gradiente linear e Mesh Glow com `ColorSelect` e importação de imagens **PNG / JPG / WebP** por arrastar e soltar.
2. **Estúdio de Gráfico de Recursos do Google Play (`1024 × 500`)**
   - 3 cartões visuais de layout de banner, sincronização de cores em um clique a partir do Slide 1, `Textarea` multilinha, `ColorSelect` e importação direta de capturas de tela por arrastar e soltar.
   - As guias de zona segura são **exclusivas para prévia** e ocultadas automaticamente durante a exportação.
3. **Gerador de Pacote de Ícones do App**
   - Arraste e solte ou selecione arquivos de arte de origem em PNG / JPG / WebP / **SVG** (`resvg`).
   - Prévia instantânea em 5 máscaras (`iOS Squircle`, `App Store Raw`, `Google Play`, `Android Round`, `Adaptive FG`), **mockups da Tela Inicial do iOS e da Google Play Store** e faixa de legibilidade em tamanhos pequenos.
   - Exporta:
     - `icons/app_store/AppStore_1024x1024.png` (PNG RGB de 24 bits, sem canal alfa)
     - `icons/google_play/PlayStore_512x512.png` (PNG RGBA de 32 bits, `<= 1024 KB`)
     - `icons/ios/AppIcon.appiconset/` com `Contents.json` do Xcode (18 tamanhos)
     - `icons/android/res/mipmap-{mdpi,hdpi,xhdpi,xxhdpi,xxxhdpi}/` (`ic_launcher.png`, `ic_launcher_round.png`, `ic_launcher_foreground.png`)
4. **Multilíngue: 32 Idiomas Populares de Loja e Renderização Multi-Script / RTL**
   - Suporta **32 idiomas populares do App Store Connect e Google Play Console** (`en-US` padrão, `en-GB`, `en-AU`, `zh-Hans`, `zh-Hant`, `ja`, `ko`, `es-ES`, `es-MX`, `pt-BR`, `pt-PT`, `fr-FR`, `fr-CA`, `de-DE`, `it`, `ru`, `ar`, `he`, `hi`, `vi`, `id`, `th`, `ms`, `tr`, `nl-NL`, `pl`, `uk`, `sv`, `da`, `el`, `cs`, `ro`) além de tags BCP-47 personalizadas.
   - **5 pacotes regionais em um clique**: `Global Top 5`, `Américas`, `Sudeste Asiático`, `Europa`, `Leste Asiático`.
   - Textos iniciais por idioma, **mapeamento de códigos Fastlane iOS/Play**, matriz de cobertura de slides e substituição de capturas de tela por idioma.
   - Seleção automática de fontes do sistema para **CJK**, **tailandês**, **devanágari**, **grego**, **cirílico** e **vietnamita**, além de alinhamento automático **RTL** para **árabe** (`ar`) e **hebraico** (`he`).
5. **Validador Automatizado de Conformidade e Prontidão para Lançamento**
   - Faixa de Prontidão para Lançamento com filtros `Todos / Erro / Aviso / Aprovado` e verificações de cabeçalho binário pós-exportação (dimensões, canais alfa RGB8/RGBA8, limites de tamanho em bytes e caminhos das imagens de origem).
   - Grava `validation_report.json` junto aos ativos exportados.
6. **Exportação Padrão / Fastlane (`deliver` e `supply`) / Ambos + ZIP**
   - Barra de progresso de exportação em tempo real dentro da aba Exportar.
   - Padrão: `app_store/<locale>/<target>/01_slide.png`, `google_play/<locale>/...`, `icons/...`
   - Fastlane: `fastlane/screenshots/<apple_locale>/APP_IPHONE_63_01.png` e `fastlane/metadata/android/<play_locale>/images/{phoneScreenshots,featureGraphic,icon}.png`
   - Arquivo compactado opcional `<app>_store_assets.zip`.
7. **UX do Estúdio Desktop: 20 Idiomas de Interface (Inglês por Padrão), Desfazer/Refazer, Atalhos, Barra de Status e Temas**
   - **20 idiomas na interface do Estúdio** (padrão **Inglês**) por meio de um popover de 3 colunas no cabeçalho com atualização imediata de placeholders e persistência: `English`, `简体中文`, `繁體中文`, `日本語`, `한국어`, `Español`, `Português`, `Français`, `Deutsch`, `Italiano`, `Русский`, `العربية`, `हिन्दी`, `Tiếng Việt`, `Bahasa Indonesia`, `ภาษาไทย`, `Türkçe`, `Nederlands`, `Polski`, `Bahasa Melayu`.
   - **Desfazer / Refazer** limitado com agrupamento de digitação (`Ctrl/Cmd+Z`, `Ctrl/Cmd+Shift+Z` / `Ctrl/Cmd+Y`).
   - Atalhos: `Cmd/Ctrl+S` (Salvar), `Cmd/Ctrl+Shift+S` (Salvar como), `Cmd/Ctrl+O` (Abrir), `Cmd/Ctrl+E` (Exportar), `Cmd/Ctrl+N` (Novo slide), `Cmd/Ctrl+D` (Duplicar slide), `Cmd/Ctrl+1..4` (Abas), `Cmd/Ctrl+=/- /0` (Zoom).
   - Barra de status inferior exibindo arquivo do projeto / alterações não salvas, idioma, especificação de destino, profundidade do histórico de desfazer e selo de conformidade.
   - Alternância instantânea entre **tema escuro e claro**.
8. **Servidor MCP para Google Play Console e Apple App Store Connect (`shipapp-mcp`)**
   - Servidor **Model Context Protocol (MCP)** stdio headless em Rust puro (`rustls`, `ring` RS256, `p256` ES256 — zero dependências de OpenSSL ou GUI) empacotado tanto como `shipapp-mcp` quanto como `shipapp mcp`.
   - Expõe **36 ferramentas**, **3 recursos** e **3 prompts** cobrindo a Google Play Android Publisher API v3 (edições, fichas da loja, envio de capturas de tela/ícones/Gráfico de Recursos, faixas de lançamento, pacotes AAB, avaliações), a Apple App Store Connect API v1 (apps, versões, localizações, envio de capturas de tela em 3 etapas com verificação MD5, builds, grupos beta do TestFlight, avaliações, envios para revisão) e pontes de validação/exportação/sincronização do ShipApp.
   - Padrões seguros: edições não confirmadas (`commit=false`), sincronização de ativos em modo de simulação (`dry_run=true`), rascunhos de envio para a App Review (`confirm_submit=false`), zero registro de segredos em logs e zero encaminhamento de token Bearer para URLs pré-assinadas de upload da Apple. Consulte **[docs/MCP.md](../MCP.md)** para a configuração completa e configurações de clientes.

## Especificações de Ativos de Loja (2026)

| Plataforma | Destino | Dimensões | Formato de Exportação |
| :--- | :--- | :--- | :--- |
| Apple App Store | iPhone 6.3" Dynamic Island *(obrigatório)* | `1206 × 2622` | PNG / JPEG RGB de 24 bits (sem canal alfa) |
| Apple App Store | iPhone 6.9" Pro Max | `1320 × 2868` | PNG / JPEG RGB de 24 bits (sem canal alfa) |
| Apple App Store | iPhone 6.5" Face ID | `1284 × 2778` | PNG / JPEG RGB de 24 bits (sem canal alfa) |
| Apple App Store | iPad 13" Pro/Air | `2064 × 2752` | PNG / JPEG RGB de 24 bits (sem canal alfa) |
| Apple App Store | iPad 11" | `1668 × 2388` | PNG / JPEG RGB de 24 bits (sem canal alfa) |
| Google Play | Smartphone Retrato *(obrigatório: 2–8 imagens)* | `1080 × 1920` | PNG / JPEG RGB de 24 bits (`<= 8 MB`) |
| Google Play | Smartphone Paisagem | `1920 × 1080` | PNG / JPEG RGB de 24 bits (`<= 8 MB`) |
| Google Play | Tablet 7" / 10" | `1200 × 1920` / `1600 × 2560` | PNG / JPEG RGB de 24 bits (`<= 8 MB`) |
| Google Play | Gráfico de Recursos (`Feature Graphic`) | `1024 × 500` | PNG / JPEG RGB de 24 bits (sem canal alfa) |
| Ícones de Loja | App Store / Google Play | `1024 × 1024` / `512 × 512` | RGB8 (sem canal alfa) / RGBA8 (`<= 1024 KB`) |

## Requisitos do Sistema

- Toolchain **Rust** (edition 2024, testado com `rustc 1.100`).
- **Linux (Ubuntu/Debian)**:
  ```bash
  sudo apt-get install -y pkg-config libxkbcommon-dev libxkbcommon-x11-dev \
    libwayland-dev libvulkan-dev libxcb-xkb-dev libxcb-shape0-dev \
    libxcb-xfixes0-dev libxcb-render0-dev libxcb-randr0-dev \
    libxcb-present-dev libxcb-shm0-dev libfontconfig1-dev libfreetype-dev
  ```
- **macOS**: Xcode Command Line Tools (`xcode-select --install`).
- **Windows**: Visual Studio C++ Build Tools (Desenvolvimento para desktop com C++).

## Uso

### Iniciar o Estúdio Desktop GPUI
```bash
cargo run
```

### CLI Headless para CI/CD
```bash
# Gera um projeto de demonstração (en-US em inglês por padrão, com tradução de exemplo em VI)
cargo run -- init-demo ./demo.shipapp.json

# Valida de acordo com as regras de 2026 da App Store e Google Play (suporta todos os 20 códigos de idioma da interface)
cargo run -- validate ./demo.shipapp.json --lang en

# Exporta o pacote completo de ativos (Padrão + Fastlane + ZIP)
cargo run -- export ./demo.shipapp.json --out ./dist/store_assets --layout both --format png --zip
```

Integração com Fastlane:
- **iOS (`deliver`)**: defina `screenshots_path` como `<out>/fastlane/screenshots`.
- **Android (`supply`)**: defina `metadata_path` como `<out>/fastlane/metadata/android`.

### Início Rápido do Servidor MCP (`shipapp-mcp`)
```bash
# Compila o binário MCP headless (sem dependências de GUI)
cargo build -p shipapp-mcp --release

# Valida credenciais do Google Play e App Store Connect com segurança (nenhum segredo é exibido)
./target/release/shipapp-mcp --check-auth

# Executa o servidor MCP via stdio (autônomo ou pelo binário principal)
./target/release/shipapp-mcp
# ou: cargo run -- mcp
```

As instruções completas de configuração, variáveis de ambiente, configurações para Antigravity/Claude/Cursor/VS Code e a referência das 36 ferramentas estão em **[docs/MCP.md](../MCP.md)**.

## Testes

```bash
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
```

## GitHub Actions (CI e Release)

Dois fluxos de trabalho automatizados compilam para **macOS (ARM64 e Intel)**, **Windows (x64 & ARM64)** e **Linux (x64)** em **4 runners em paralelo**:

- **[.github/workflows/ci.yml](../../.github/workflows/ci.yml)**: Executado em pushes para `main`, Pull Requests e `workflow_dispatch`.
  - `lint-and-test`: executa `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test -p shipapp-core --release --locked`, `cargo test -p shipapp-mcp --locked` e `cargo test -p shipapp-app --locked`.
  - `build`: compila binários de release tanto para `shipapp` quanto para `shipapp-mcp` em `macos-15-intel` (ARM64 + x86_64 com `lipo -archs`), `windows-latest` e `ubuntu-latest`, executa testes rápidos de CLI + `--check-auth` e envia arquivos compactados com somas de verificação `.sha256`.
  - Suporta a entrada `macos_runner` em `workflow_dispatch` (`macos-15-intel`, `macos-26-intel`, `macos-15`, `macos-26`, `macos-latest`, `self-hosted`).
- **[.github/workflows/release.yml](../../.github/workflows/release.yml)**: Executado em tags `v*` (ou `workflow_dispatch`), empacota arquivos de `shipapp` + `shipapp-mcp` com `SHA256SUMS.txt` e publica uma **GitHub Release**:
  ```bash
  git tag v0.1.0
  git push origin v0.1.0
  ```

## Arquitetura do Workspace

- `crates/shipapp-core`: Modelo de projeto (`.shipapp.json`), especificações de loja de 2026, i18n de interface em 20 idiomas (inglês por padrão), 32 idiomas de loja, 100+ modelos, renderizador CPU (`tiny-skia` + `cosmic-text` + `resvg`), validador de conformidade e exportador em lote/ZIP.
- `crates/shipapp-mcp`: Servidor MCP stdio headless (`shipapp-mcp`) para Google Play Android Publisher API v3, Apple App Store Connect API v1 e pontes de sincronização de ativos do ShipApp (Rust puro com `rustls` + `ring` + `p256`).
- `crates/shipapp-app`: Estúdio desktop GPUI (`gpui-kit`) + CLI (`clap`, incluindo `shipapp mcp`).
