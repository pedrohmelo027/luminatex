# LuminaTeX

[🇧🇷 Português](README.md) · 🇺🇸 English

A lightweight desktop LaTeX editor written in Rust, with the PDF compiled and shown inside the app and your projects synced to your own Google Drive.

## Features

- Editor with syntax highlighting, line numbers and a clickable document outline
- Compilation with [Tectonic](https://tectonic-typesetting.github.io) (XeLaTeX) and in-app PDF rendering ([hayro](https://crates.io/crates/hayro))
- Draggable divider between code and PDF, zoom, page counter
- Local projects and Google Drive sync (`LuminaTeX` folder, `drive.file` scope), compiled PDF included
- Project menu: rename, delete (to the Recycle Bin), duplicate, export as `.zip`

## How to use

### Installation (Windows)

1. Download and run `LuminaTeX-Setup.exe`. It already bundles Tectonic, so nothing else needs to be installed.
2. If Windows shows "Windows protected your PC", click **More info → Run anyway** (the installer is not code-signed).
3. Open LuminaTeX from the Start menu or the desktop shortcut.

### Getting started

1. On the **Seus projetos** (Your projects) screen, click **+ Novo** (New), type a name and press Enter. The project starts with a sample `main.tex`.
2. Write in the editor on the left and compile with **Ctrl+Enter** (or the **Compilar** button in the PDF toolbar). The PDF shows up on the right, inside the app.
3. Save with **Ctrl+S**. To go back to the project list, click the logo in the top-left corner.

The first compilation needs an internet connection: Tectonic downloads the LaTeX packages you use and caches them for next time.

### Shortcuts

| Shortcut | Action |
|---|---|
| Ctrl+S | Save (and sync, if enabled) |
| Ctrl+Enter | Compile |
| Ctrl+Z / Ctrl+Y | Undo / redo |
| Esc | Close menus and dialogs |

### Editor screen

- **Code/PDF divider:** drag the gap between the two panes to make either one bigger; double-click it to reset to half and half.
- **Sidebar:** file list (**+** imports a file, such as images or a `.bib`) and **Estrutura** (Outline), with the document's sections — click one to jump to it. The ◫ button hides the sidebar.
- **PDF toolbar:** the ⌄ next to **Compilar** toggles live compilation and shows the log; **Ajustar à tela** (Fit) changes the zoom; ⤓ saves the PDF wherever you want; ⋯ opens it in your PDF reader, syncs, or opens the project folder.
- **Project menu:** click the project name (top of the sidebar) to **Rename**, **Delete** (goes to the Recycle Bin), **Duplicate** or **Export (zip)**.
- **Errors:** if compilation fails, a red **Erros** pill appears — click it to see the log with the offending line.

### Google Drive

1. Click your account (bottom-left corner) or the round button next to the project name and choose **Conectar conta Google** (Connect Google account). Sign in in your browser and authorize.
2. Your projects live in **My Drive/LuminaTeX**, one folder each, with the PDF in `build/`. LuminaTeX can only access the files it creates itself.
3. Sync with **⋯ → Sincronizar com o Google Drive**, or turn on **Sincronizar ao salvar** (Sync on save) in Settings → Google Drive to upload on every Ctrl+S and compilation.
4. On another computer: install LuminaTeX, connect the same account and open the **No Google Drive** tab — click a project to download it.

### LaTeX tips

LuminaTeX compiles with **XeLaTeX**:

- Special characters need a backslash in text: `\#`, `\%`, `\&`, `\$`, `\_` (e.g. `C\#`).
- Don't use `\usepackage[T1]{fontenc}` — under XeLaTeX it garbles characters like `º`. For system fonts, use `\usepackage{fontspec}`.
- pdfLaTeX-only commands (such as `\pdfgentounicode`) should go inside `\ifPDFTeX ... \fi` (`iftex` package).

## Building from source

Requirements: Rust (stable) and, to compile documents, `tectonic` on the PATH or next to the executable.

```
cargo build --release
```

### Google Drive

Create an OAuth client of type **Desktop app** in the Google Cloud Console (Google Drive API enabled, `drive.file` scope). You can provide the credentials in two ways:

- copy `oauth.example.json` to `oauth.json` and fill it in; they are embedded into the executable at build time (`oauth.json` is git-ignored);
- or paste the Client ID and secret in **Settings → Google Drive** inside the app.

## Installer (Windows)

With [Inno Setup 6](https://jrsoftware.org/isinfo.php) installed and Tectonic at `%LOCALAPPDATA%\Programs\tectonic`:

```
ISCC.exe installer\luminatex.iss
```

This produces `installer\Output\LuminaTeX-Setup.exe`, which already bundles Tectonic.

## Third-party licenses

Inter and JetBrains Mono fonts (SIL OFL 1.1), Tectonic (MIT). See `assets/fonts` and `installer/TERCEIROS.txt`.

[Privacy policy](https://pedrohmelo027.github.io/luminatex-site/privacidade.html) (Portuguese)
