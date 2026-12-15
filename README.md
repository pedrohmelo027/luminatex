# LuminaTeX

🇧🇷 Português · [🇺🇸 English](README.en.md)

Editor de LaTeX para desktop, leve e feito em Rust, com o PDF compilado e exibido dentro do próprio app e os projetos sincronizados com o seu Google Drive.

## Recursos

- Editor com realce de sintaxe, números de linha e estrutura do documento (seções clicáveis)
- Compilação com [Tectonic](https://tectonic-typesetting.github.io) (XeLaTeX) e PDF renderizado no app ([hayro](https://crates.io/crates/hayro))
- Divisória arrastável entre código e PDF, zoom, contador de páginas
- Projetos locais e sincronização com o Google Drive (pasta `LuminaTeX`, permissão `drive.file`), PDF incluído
- Menu do projeto: renomear, excluir (Lixeira), duplicar, exportar em `.zip`

## Compilar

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
