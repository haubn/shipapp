# Guia do usuário do ShipApp

[English](../USER_GUIDE.md) · [简体中文](USER_GUIDE.zh-Hans.md) · [繁體中文](USER_GUIDE.zh-Hant.md) · [日本語](USER_GUIDE.ja.md) · [한국어](USER_GUIDE.ko.md) · [Español](USER_GUIDE.es.md) · **Português** · [Français](USER_GUIDE.fr.md) · [Deutsch](USER_GUIDE.de.md) · [Italiano](USER_GUIDE.it.md) · [Русский](USER_GUIDE.ru.md) · [العربية](USER_GUIDE.ar.md) · [हिन्दी](USER_GUIDE.hi.md) · [Tiếng Việt](USER_GUIDE.vi.md) · [Bahasa Indonesia](USER_GUIDE.id.md) · [ภาษาไทย](USER_GUIDE.th.md) · [Türkçe](USER_GUIDE.tr.md) · [Nederlands](USER_GUIDE.nl.md) · [Polski](USER_GUIDE.pl.md) · [Bahasa Melayu](USER_GUIDE.ms.md)

[README](../i18n/README.pt.md) · [Referência de integração de IA](../AI.md) · [Referência do servidor MCP](../MCP.md)

Bem-vindo ao **Guia do usuário do ShipApp**, ilustrado passo a passo. O ShipApp é um estúdio desktop multiplataforma em Rust construído com **GPUI 0.3 / GPUI Kit 1.2** (além de uma CLI headless e um **servidor MCP**) para criar, validar, traduzir e publicar ativos da **Apple App Store Connect** e do **Google Play Console** (especificações de 2026).

## Sumário

1. [Primeiros passos e instalação](#1-primeiros-passos-e-instalação)
2. [Visão geral da área de trabalho e atalhos de teclado](#2-visão-geral-da-área-de-trabalho-e-atalhos-de-teclado)
3. [Criação de capturas de tela para App Store e Google Play](#3-criação-de-capturas-de-tela-para-app-store-e-google-play)
4. [100+ modelos, designs personalizados e sobreposições com arrastar e soltar](#4-100-modelos-designs-personalizados-e-sobreposições-com-arrastar-e-soltar)
5. [Prévia da loja — App Store e Google Play](#5-prévia-da-loja--app-store-e-google-play)
6. [Estúdio de Gráfico de Recursos do Google Play (`1024 × 500`)](#6-estúdio-de-gráfico-de-recursos-do-google-play-1024--500)
7. [Gerador de pacote de ícones do app](#7-gerador-de-pacote-de-ícones-do-app)
8. [Localização (32 idiomas de loja), verificações de conformidade e exportação](#8-localização-32-idiomas-de-loja-verificações-de-conformidade-e-exportação)
9. [Estúdio IA — Copy ASO/SEO, tradução, design e fundos com IA](#9-estúdio-ia--copy-asoseo-tradução-design-e-fundos-com-ia)
10. [CLI headless e automação CI/CD](#10-cli-headless-e-automação-cicd)
11. [Publicação automática com o servidor MCP (`shipapp-mcp`)](#11-publicação-automática-com-o-servidor-mcp-shipapp-mcp)

---

## 1. Primeiros passos e instalação

### Opção A: Baixar versões pré-compiladas
Baixe o pacote da sua plataforma em **GitHub Releases** (cada arquivo inclui tanto o estúdio/CLI `shipapp` quanto o servidor headless `shipapp-mcp`, além de `SHA256SUMS.txt`):
- **macOS (Apple Silicon e Intel)**: `shipapp-<version>-macos-arm64.tar.gz` ou `shipapp-<version>-macos-x64.tar.gz` (contém `ShipApp.app` e `shipapp-mcp`).
- **Windows (x64 & ARM64)**: `shipapp-<version>-windows-x64.zip` (`shipapp.exe` e `shipapp-mcp.exe`).
- **Linux (x64)**: `shipapp-<version>-linux-x64.tar.gz` (`shipapp` e `shipapp-mcp`).

### Opção B: Compilar a partir do código-fonte
Requisitos: toolchain Rust (edição 2024, testado com `rustc 1.100`).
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

### Primeira execução e arquivos de projeto
1. **Alterar o idioma da interface do estúdio** (20 idiomas, **inglês** por padrão): clique no selo de idioma (`EN`) no canto superior direito da barra de cabeçalho para abrir o seletor de 3 colunas. Sua escolha é mantida automaticamente entre reinicializações.
2. **Alternar tema escuro / claro**: clique no ícone de sol/lua no canto superior direito da barra de cabeçalho.
3. **Criar, abrir ou salvar um projeto `.shipapp.json`**:
   - Use os ícones **Novo / Abrir / Salvar** na barra de cabeçalho ou pressione `Cmd/Ctrl+O` (Abrir), `Cmd/Ctrl+S` (Salvar) e `Cmd/Ctrl+Shift+S` (Salvar como).
   - Você também pode iniciar um projeto de exemplo localizado diretamente pela CLI:
     ```bash
     shipapp init-demo ./my-app.shipapp.json --locale en-US
     ```

---

## 2. Visão geral da área de trabalho e atalhos de teclado

<p align="center">
  <img src="../images/pt/studio-screenshots.png" alt="Visão geral da área de trabalho do ShipApp Studio" width="100%" />
</p>

A área de trabalho do ShipApp é organizada em cinco regiões bem definidas:
1. **Barra de cabeçalho superior**: título do app, botões **Desfazer / Refazer**, abas principais (**Capturas**, **Banner**, **Ícone**, **Exportar**, **Estúdio IA**), seletor do **idioma de conteúdo** ativo (`en-US`), botões **Novo / Abrir / Salvar**, seletor de **idioma da interface** (`EN`), alternador de **tema** e botão rápido **Exportar**.
2. **Painel esquerdo**: alterna entre `Slides (1–10)` (adicionar, duplicar, reordenar arrastando e soltando, excluir) e a paleta rápida `Modelos (100+)`.
3. **Palco central**: tela ao vivo com seletor de modo (`Editor | App Store | Play | 100+ modelos`), chips de dispositivo de destino (`6.3"`, `6.9"`, `iPad`, `Play`, `Tab`) e uma barra flutuante inferior para navegação entre slides, **zoom (`Ajustar / +/-`)**, alças de arraste e **Escolher imagem…**.
4. **Inspetor direito**: controles contextuais organizados em abas (`Texto | Design | Camadas | Aparelho` em Capturas; `Texto | Design` em Gráfico de Recursos).
5. **Barra de status inferior**: exibe o arquivo de projeto atual e o marcador de alterações não salvas, o idioma ativo, o slide selecionado, as dimensões de destino, a profundidade de desfazer e o resumo de conformidade em tempo real (`Aprovado / Aviso / Erro`).

### Atalhos de teclado

| Ação | macOS | Windows / Linux |
| :--- | :--- | :--- |
| Desfazer / Refazer | `Cmd+Z` / `Cmd+Shift+Z` (`Cmd+Y`) | `Ctrl+Z` / `Ctrl+Shift+Z` (`Ctrl+Y`) |
| Salvar / Salvar como | `Cmd+S` / `Cmd+Shift+S` | `Ctrl+S` / `Ctrl+Shift+S` |
| Abrir projeto | `Cmd+O` | `Ctrl+O` |
| Exportar pacote de ativos | `Cmd+E` | `Ctrl+E` |
| Adicionar / duplicar slide | `Cmd+N` / `Cmd+D` | `Ctrl+N` / `Ctrl+D` |
| Trocar abas do estúdio (1–5) | `Cmd+1` .. `Cmd+5` | `Ctrl+1` .. `Ctrl+5` |
| Aumentar / diminuir / redefinir zoom | `Cmd+=` / `Cmd+-` / `Cmd+0` | `Ctrl+=` / `Ctrl+-` / `Ctrl+0` |

*(A digitação de texto é agrupada automaticamente no histórico de Desfazer/Refazer para que `Cmd/Ctrl+Z` reverta edições lógicas com naturalidade.)*

---

## 3. Criação de capturas de tela para App Store e Google Play

1. **Gerenciar slides (1–10)**
   - Clique em **+ Adicionar slide** (ou pressione `Cmd/Ctrl+N`) para criar um slide.
   - Arraste qualquer cartão de slide no painel esquerdo para reordená-lo; use os botões do cartão para duplicar ou excluir.
   - A Apple App Store aceita de **1 a 10** capturas por tamanho de tela; o Google Play recomenda de **2 a 8** capturas por tipo de dispositivo.
2. **Importar capturas de tela do app**
   - Arraste e solte uma captura **PNG / JPG / WebP** diretamente na tela central ou clique em **Escolher imagem…** na barra inferior.
   - Na aba **`Texto`** à direita, use **Captura base** para a imagem padrão compartilhada ou **Substituição por idioma** para fornecer uma captura localizada diferente para o idioma ativo.
3. **Editar textos localizados e tipografia**
   - Escolha o idioma de loja ativo no menu suspenso do globo no cabeçalho (ex.: `en-US`, `vi`, `ja`).
   - Edite **Selo**, **Título** (pressione `Enter` para quebras de linha manuais) e **Subtítulo**.
   - Escolha a tipografia **`Auto (Multilíngue)`** (recomendado) para que o ShipApp selecione automaticamente fontes nativas do sistema para CJK, tailandês, devanágari, grego, cirílico, árabe e hebraico. Ajuste o **Tamanho do título** com o controle deslizante.
4. **Personalizar fundos (aba `Design`)**
   - Alterne entre **Sólido**, **Gradiente linear** (com controle de ângulo) e **Brilho em malha** usando os seletores `ColorSelect`.
   - Aplique qualquer um dos **8 padrões de fundo**: `Nenhum`, `Pontos`, `Listras`, `Anéis`, `Orbes`, `Onda`, `Divisão` e `Grade luminosa`.
   - Clique em **Aplicar a todos** para copiar o estilo para todos os slides sem sobrescrever os textos localizados.
5. **Escolher layout e moldura do dispositivo (aba `Aparelho`)**
   - Escolha entre **8 layouts**: `Texto acima`, `Texto abaixo`, `Centralizado`, `Inclinado à esquerda`, `Inclinado à direita`, `Divisão à esquerda`, `Divisão à direita` e `Destaque Hero`.
   - Alterne entre molduras de dispositivo (**iPhone Dynamic Island**, **Android Punch-Hole**, **iPad/Tablet** ou **Sem moldura**) e ajuste escala, sombra e deslocamentos X/Y com precisão.
   - Você também pode ativar as **alças de arraste** na barra inferior e mover blocos de texto ou molduras diretamente na tela com guias magnéticas de centralização.

---

## 4. 100+ modelos, designs personalizados e sobreposições com arrastar e soltar

<p align="center">
  <img src="../images/pt/studio-templates.png" alt="Galeria com 100+ modelos e designs personalizados do ShipApp" width="100%" />
</p>

1. **Explorar e filtrar 100 modelos integrados**
   - Clique em **`100+ modelos`** na barra de modo central (ou na aba **`Modelos (100+)`** no painel esquerdo).
   - Filtre por **10 categorias**: `Fintech`, `Social`, `Produtividade`, `IA e Tecnologia`, `E-commerce`, `Saúde`, `Jogos`, `Educação`, `Viagens e Gastronomia` e `Minimalista e Luxo`.
   - Combine palavras-chave de busca com os filtros de tom **Todos / Escuro / Claro** para encontrar estilos rapidamente.
2. **Aplicar ou arrastar modelos para os slides**
   - Clique em **Aplicar** para estilizar o slide atual, ou em **Todos** para aplicar o tema a todos os slides mantendo seus textos intactos.
   - Arraste qualquer cartão de modelo diretamente sobre um cartão de slide no painel esquerdo ou sobre a tela do editor.
3. **Criar e salvar modelos personalizados**
   - Digite um nome na barra de modelos e clique em **Salvar modelo** para armazenar o design do slide atual como um modelo reutilizável (salvo em `.shipapp.json` e em `~/.config/shipapp/custom_templates.json`).
   - Clique no ícone de personalizar/duplicar em qualquer modelo integrado para copiá-lo para **Personalizados** e ajustá-lo ainda mais.
4. **Elementos de sobreposição com arrastar e soltar (aba `Camadas`)**
   - Abra a aba **`Camadas`** no inspetor direito para adicionar ou arrastar qualquer um dos **9 elementos de sobreposição** diretamente para coordenadas exatas da tela: `BadgePill`, `MetricCard`, `TextCallout`, `Shape` e `ImageSticker` (PNG/JPG/WebP/SVG).
   - Ajuste texto, cores, largura, opacidade e rotação da sobreposição; arraste os elementos na tela com guias magnéticas de centralização ou clique em excluir para remover.

---

## 5. Prévia da loja — App Store e Google Play

<p align="center">
  <img src="../images/pt/studio-storefront.png" alt="Prévia simulada das lojas App Store e Google Play" width="100%" />
</p>

1. Clique em **`App Store`** ou **`Play`** na barra de modo central para simular como todo o seu carrossel de capturas aparece em uma página real da loja.
2. Verifique o ritmo visual entre slides adjacentes: alternância de cores de fundo, equilíbrio no tamanho dos títulos e legibilidade em miniatura.
3. Clique em qualquer captura na galeria simulada da loja para voltar imediatamente à edição desse slide.
4. Altere o idioma de loja ativo no menu suspenso superior para inspecionar galerias traduzidas e layouts **RTL** (`ar`, `he`) lado a lado.

---

## 6. Estúdio de Gráfico de Recursos do Google Play (`1024 × 500`)

<p align="center">
  <img src="../images/pt/studio-feature-graphic.png" alt="Estúdio de Gráfico de Recursos do Google Play com guia de área segura" width="100%" />
</p>

1. Abra a aba **`Banner`** (`Cmd/Ctrl+2`).
2. Selecione um dos **3 layouts de banner** (`Texto à esquerda • Celular à direita`, `Centralizado minimalista`, `Celular à esquerda • Texto à direita`).
3. Edite o **Selo**, o **Título** e o **Slogan** localizados para o idioma de loja ativo.
4. Ative ou desative **Mostrar ícone do app** e **Mostrar prévia do celular**. Por padrão, a prévia usa o Slide 1; solte ou escolha uma captura personalizada se desejar.
5. Mude para a aba **`Design`** para personalizar cores e padrões, ou clique em **Sincronizar cores do Slide 1** na parte inferior para combinar automaticamente com suas capturas.
6. A **guia de área segura** tracejada ajuda a manter títulos e ícones longe das regiões de recorte do Google Play — ela é **apenas para prévia** e **nunca** é gravada nos arquivos exportados.

<p align="center">
  <img src="../images/pt/output-feature-graphic.png" alt="Gráfico de Recursos do Google Play exportado em 1024x500" width="80%" />
</p>

---

## 7. Gerador de pacote de ícones do app

<p align="center">
  <img src="../images/pt/studio-icon-pack.png" alt="Gerador de pacote de ícones do app e mockups de loja" width="100%" />
</p>

1. Abra a aba **`Ícone`** (`Cmd/Ctrl+3`).
2. Solte ou escolha um ícone quadrado de origem (**PNG / JPG / WebP / SVG** via `resvg`), ou mantenha o emblema monograma integrado personalizado com o **Nome do app** e suas cores.
3. Inspecione seu ícone em **5 máscaras**: `iOS Squircle`, `App Store original`, `Google Play`, `Android redondo` e `Adaptive FG` (área segura de 66%).
4. Confira a aparência real nos mockups de **Tela inicial do iOS** e **Página do Google Play**, além da faixa de **verificação de legibilidade em tamanhos pequenos** (`96px`, `64px`, `48px`, `32px`).
5. Ative ou desative as opções de exportação à direita:
   - **Achatar canal alfa para App Store**: exporta `icons/app_store/AppStore_1024x1024.png` como PNG RGB opaco de 24 bits (evita rejeição na App Store Connect).
   - **Exportar `AppIcon.appiconset` do Xcode**: gera 18 ícones iOS nos tamanhos exigidos mais `Contents.json`.
   - **Exportar `res/mipmap-*` do Android**: gera `ic_launcher.png`, `ic_launcher_round.png` e `ic_launcher_foreground.png` de `mdpi` → `xxxhdpi`.
   - Também exporta `icons/google_play/PlayStore_512x512.png` (PNG RGBA de 32 bits, `<= 1024 KB`).

---

## 8. Localização (32 idiomas de loja), verificações de conformidade e exportação

<p align="center">
  <img src="../images/pt/studio-export.png" alt="Alvos de exportação, 32 idiomas de loja e verificação de conformidade" width="100%" />
</p>

1. Abra a aba **`Exportar`** (`Cmd/Ctrl+4`).
2. **Escolher alvos de exportação (especificações de 2026)**:
   - **Apple App Store Connect**: iPhone `6.3"` (`1206×2622`, padrão obrigatório), `6.9"` (`1320×2868`), `6.5"` (`1284×2778`), iPad `13"` (`2064×2752`), iPad `11"` (`1668×2388`).
   - **Google Play Console**: Celular retrato (`1080×1920`, obrigatório), Celular paisagem (`1920×1080`), Tablet `7"` (`1200×1920`), Tablet `10"` (`1600×2560`).
   - Clique em **Recomendado** para ativar os padrões de 2026 em um clique.
3. **Adicionar e gerenciar até 32 idiomas de loja**:
   - Clique em qualquer um dos **5 pacotes regionais de um clique**: `Global Top 5`, `Américas`, `Sudeste Asiático`, `Europa`, `Leste Asiático`.
   - Ou clique em chips individuais entre os **32 idiomas populares da App Store e Google Play** (incluindo `ar` e `he` com alinhamento **RTL** automático, além de `zh-Hans`, `zh-Hant`, `ja`, `ko`, `hi`, `th`, `vi`, `ru`, `el` e idiomas da Europa e Américas).
   - Cada linha exibe a cobertura de títulos dos slides (ex.: `4/4`) e os códigos Fastlane mapeados para Apple e Google.
4. **Revisar a verificação de conformidade da loja**:
   - Confira o banner **Prontidão para lançamento** (`Aprovado / Aviso / Erro`) e filtre entre `Todos`, `Problemas` e `Aprovado`.
   - O ShipApp verifica quantidade de slides, alvos obrigatórios, canais RGB opacos de 24 bits (zero rejeição por transparência), limites de tamanho do Google Play, dimensões do Gráfico de Recursos e caminhos de origem ausentes.
   - Clique em **Verificar** a qualquer momento após fazer alterações.
5. **Exportar pacote completo**:
   - Clique em **Exportar pacote completo** (ou pressione `Cmd/Ctrl+E`) e acompanhe a barra de progresso ao vivo.
   - O ShipApp grava tanto o formato **`Standard`** (`app_store/`, `google_play/`, `icons/`), quanto **`Fastlane`** (`fastlane/screenshots/<apple_locale>/`, `fastlane/metadata/android/<play_locale>/images/` e arquivos de texto SEO quando `store_listings` existem), **`validation_report.json`** e um **`<app>_store_assets.zip`** opcional.
   - Clique em **Abrir pasta** para inspecionar os arquivos exportados.

<p align="center">
  <img src="../images/pt/output-screenshots.png" alt="Capturas de exemplo da App Store iPhone 6.3 exportadas pelo ShipApp" width="100%" />
</p>

---

## 9. Estúdio IA — Copy ASO/SEO, tradução, design e fundos com IA

<p align="center">
  <img src="../images/pt/studio-ai.png" alt="Área de trabalho do Estúdio IA do ShipApp" width="100%" />
</p>

Abra a aba **`Estúdio IA`** (`Cmd/Ctrl+5`) para conectar seu provedor de IA preferido e automatizar redação, localização, escolha de design e fundos artísticos. *(Para todas as variáveis de ambiente e detalhes dos modelos, consulte a [Referência de integração de IA](../AI.md).)*

### Passo 1: Configurar um provedor (armazenamento local seguro)
- **Painel esquerdo → Configurações do provedor de IA**: escolha `OpenAI`, `Gemini`, `Claude`, `Ollama` (local, sem chave API) ou `Personalizado` (qualquer endpoint compatível com OpenAI, como OpenRouter, Groq ou vLLM).
- Informe sua **Chave API**, **URL base** e **Modelo**.
- Para provedores apenas de texto (`Claude`, `Ollama`), defina **Substituição do provedor de imagens** como `OpenAI` ou `Gemini` caso também deseje gerar imagens com IA.
- Clique em **Salvar ajustes** — as credenciais ficam armazenadas exclusivamente em `~/.config/shipapp/ai_config.json` com permissões **`0600`** no Unix. **Chaves API nunca são gravadas no `.shipapp.json`.**
- Clique em **Testar conexão** para confirmar o selo verde `READY`.

### Passo 2: Preencha o resumo do app e o tom da marca
- Descreva os principais recursos, público-alvo e diferenciais do app em **O que o seu app faz?**.
- Escolha um chip de **tom da marca**: `Profissional`, `Descontraído`, `Minimalista` ou `Ousado`.

### Passo 3: Execute qualquer um dos 4 fluxos de IA
1. **Redator ASO**: reescreve selos, títulos e subtítulos de todos os slides e do Gráfico de Recursos no idioma ativo, e salva os metadados SEO da ficha (`store_listings[locale]`, exibindo em tempo real os limites `Play /30 • Short /80 • iOS KW /100`).
2. **Tradução e Pacote SEO em 1 clique**: escolha um pacote de idiomas (`Projeto`, `Global Top 5`, `Américas`, `Europa`, `Leste Asiático`, `SEA`, `Todos os 32`) e clique em:
   - **Traduzir** para traduzir os slides existentes, o Gráfico de Recursos e as fichas SEO.
   - **Pacote SEO** (opcionalmente ative **Com fundo IA**) para gerar textos SEO nativos e fundos de IA culturalmente adaptados por idioma.
3. **Diretor de design IA**: escolhe a melhor opção entre os **100 modelos integrados** do ShipApp, gera uma paleta hexadecimal coesa com layouts por slide e aplica tudo em **um único passo que pode ser desfeito** (`Cmd/Ctrl+Z`).
4. **Gerador de imagens IA**: selecione `Fundo de slide`, `Fundo de banner` ou `Ícone do app`, escolha **`Todos os idiomas`** ou **`Somente <active_locale>`** (`localized_background_images[locale]`), insira um prompt visual (evite incluir texto nos fundos) e clique em **Gerar e aplicar**. Use **Limpar fundo** para reverter.

Todos os metadados SEO gerados, justificativas de design e resumos de tradução aparecem imediatamente no painel **Prévia da saída de IA**.

---

## 10. CLI headless e automação CI/CD

Use a CLI `shipapp` diretamente em scripts ou pipelines de CI/CD:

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

Diretórios Fastlane gerados automaticamente com `--layout both` (ou `fastlane`):
- **iOS (`deliver`)**: defina `screenshots_path` como `<out>/fastlane/screenshots`.
- **Android (`supply`)**: defina `metadata_path` como `<out>/fastlane/metadata/android`.

---

## 11. Publicação automática com o servidor MCP (`shipapp-mcp`)

O ShipApp inclui um servidor **Model Context Protocol (MCP)** stdio headless em Rust puro (`shipapp-mcp` ou `shipapp mcp`) com **45 ferramentas**, **4 recursos** e **4 prompts**, conectando assistentes de IA (Antigravity, Cursor, Claude Desktop, Claude Code, VS Code) diretamente ao **Google Play Console** e à **Apple App Store Connect**.

### Verificação rápida
```bash
# Safely validate Google Play & App Store Connect credentials (zero secrets printed)
shipapp-mcp --check-auth

# Start MCP stdio server
shipapp-mcp
# or: shipapp mcp
```

### Fluxo de publicação seguro
1. Configure o JSON da conta de serviço do Google Play (`GOOGLE_PLAY_SERVICE_ACCOUNT_PATH`) e a chave `.p8` da Apple App Store Connect (`APPLE_ASC_ISSUER_ID`, `APPLE_ASC_KEY_ID`, `APPLE_ASC_PRIVATE_KEY_PATH`).
2. Adicione `shipapp-mcp` à configuração do seu cliente MCP (veja os trechos JSON exatos na [Referência do servidor MCP](../MCP.md)).
3. Sempre execute primeiro em modo de **simulação** (`dry_run=true`, padrão): revise títulos, palavras-chave, descrições, dimensões das imagens e chamadas de API planejadas.
4. Execute o envio real somente quando estiver pronto (`dry_run=false` ou `--live` na CLI). As edições do Google Play permanecem sem commit por padrão (`commit_google_play=false` / omitir `--commit-play`), e os envios para revisão da Apple App Review permanecem em rascunho (`confirm_submit=false`) até que você confirme explicitamente.

---

### Documentação relacionada
- **[README](../i18n/README.pt.md)** — Visão geral do projeto, tabela de especificações de loja de 2026 e badges de CI/CD.
- **[Referência de integração de IA](../AI.md)** — Todos os 5 provedores de IA, variáveis de ambiente, `ai_config.json` (`0600`) e flags de CLI.
- **[Referência do servidor MCP](../MCP.md)** — Configuração de credenciais, configs de IDE/agentes e referência completa das 45 ferramentas.
