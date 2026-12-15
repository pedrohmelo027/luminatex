# LuminaTeX

🇧🇷 Português · [🇺🇸 English](README.en.md)

Editor de LaTeX para desktop, leve e feito em Rust, com o PDF compilado e exibido dentro do próprio app e os projetos sincronizados com o seu Google Drive.

## Recursos

- Editor com realce de sintaxe, números de linha e estrutura do documento (seções clicáveis)
- Compilação com [Tectonic](https://tectonic-typesetting.github.io) (XeLaTeX) e PDF renderizado no app ([hayro](https://crates.io/crates/hayro))
- Divisória arrastável entre código e PDF, zoom, contador de páginas
- Projetos locais e sincronização com o Google Drive (pasta `LuminaTeX`, permissão `drive.file`), PDF incluído
- Menu do projeto: renomear, excluir (Lixeira), duplicar, exportar em `.zip`

## Como usar

### Instalação (Windows)

1. Baixe e execute o `LuminaTeX-Setup.exe`. Ele já inclui o Tectonic: não é preciso instalar mais nada.
2. Se aparecer "O Windows protegeu o computador", clique em **Mais informações → Executar assim mesmo** (o instalador não tem assinatura digital paga).
3. Abra o LuminaTeX pelo Menu Iniciar ou pelo atalho da Área de Trabalho.

### Primeiros passos

1. Na tela **Seus projetos**, clique em **+ Novo**, dê um nome e pressione Enter. O projeto já vem com um `main.tex` de exemplo.
2. Escreva no editor à esquerda e compile com **Ctrl+Enter** (ou o botão **Compilar** na barra do PDF). O PDF aparece à direita, dentro do app.
3. Salve com **Ctrl+S**. Para voltar à lista de projetos, clique no logo no canto superior esquerdo.

A primeira compilação precisa de internet: o Tectonic baixa os pacotes LaTeX usados e os guarda no computador para as próximas vezes.

### Atalhos

| Atalho | Ação |
|---|---|
| Ctrl+S | Salvar (e sincronizar, se ativado) |
| Ctrl+Enter | Compilar |
| Ctrl+Z / Ctrl+Y | Desfazer / refazer |
| Esc | Fechar menus e janelas |

### Tela do editor

- **Divisória código/PDF:** arraste o espaço entre os dois painéis para aumentar um ou outro; clique duas vezes para voltar ao meio a meio.
- **Barra lateral:** lista de arquivos (o **+** importa um arquivo, como imagens ou `.bib`) e **Estrutura**, com as seções do documento — clique em uma para ir até ela. O botão ◫ esconde a barra.
- **Barra do PDF:** ⌄ ao lado de **Compilar** liga a compilação em tempo real e mostra o log; **Ajustar à tela** muda o zoom; ⤓ salva o PDF onde você quiser; ⋯ abre no leitor de PDF, sincroniza ou abre a pasta do projeto.
- **Menu do projeto:** clique no nome do projeto (topo da barra lateral) para **Renomear**, **Excluir** (vai para a Lixeira), **Duplicar** ou **Exportar (zip)**.
- **Erros:** se a compilação falhar, aparece a pílula vermelha **Erros** — clique para ver o log com a linha do problema.

### Google Drive

1. Clique na sua conta (canto inferior esquerdo) ou no botão redondo ao lado do nome do projeto e escolha **Conectar conta Google**. Faça login no navegador e autorize.
2. Seus projetos ficam em **Meu Drive/LuminaTeX**, cada um em uma pasta, com o PDF em `build/`. O LuminaTeX só acessa os arquivos que ele mesmo cria.
3. Sincronize em **⋯ → Sincronizar com o Google Drive**, ou ligue **Sincronizar ao salvar** em Configurações → Google Drive para enviar a cada Ctrl+S e compilação.
4. Em outro computador: instale o LuminaTeX, conecte a mesma conta e abra a aba **No Google Drive** — clique em um projeto para baixá-lo.

### Dicas de LaTeX

O LuminaTeX compila com **XeLaTeX**:

- Caracteres especiais precisam de barra no texto: `\#`, `\%`, `\&`, `\$`, `\_` (ex.: `C\#`).
- Não use `\usepackage[T1]{fontenc}` — no XeLaTeX ele troca caracteres como `º`. Para fontes do sistema, use `\usepackage{fontspec}`.
- Comandos exclusivos do pdfLaTeX (como `\pdfgentounicode`) devem ficar dentro de `\ifPDFTeX ... \fi` (pacote `iftex`).

## Compilar o código

Requisitos: Rust (stable) e, para compilar documentos, o `tectonic` no PATH ou ao lado do executável.

```
cargo build --release
```

### Google Drive

Crie um cliente OAuth do tipo **App para computador** no Google Cloud Console (API do Google Drive ativada, escopo `drive.file`). Há duas formas de usar as credenciais:

- copiar `oauth.example.json` para `oauth.json` e preencher; elas são embutidas no executável na compilação (`oauth.json` não vai para o Git);
- ou colar o Client ID e o secret em **Configurações → Google Drive** no app.

## Instalador (Windows)

Com o [Inno Setup 6](https://jrsoftware.org/isinfo.php) instalado e o Tectonic em `%LOCALAPPDATA%\Programs\tectonic`:

```
ISCC.exe installer\luminatex.iss
```

Gera `installer\Output\LuminaTeX-Setup.exe`, que já inclui o Tectonic.

## Licenças de terceiros

Fontes Inter e JetBrains Mono (SIL OFL 1.1), Tectonic (MIT). Veja `assets/fonts` e `installer/TERCEIROS.txt`.

[Política de privacidade](https://pedrohmelo027.github.io/luminatex-site/privacidade.html)
