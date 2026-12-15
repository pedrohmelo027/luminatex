# LuminaTeX

[🇧🇷 Português](README.md) · 🇺🇸 English

A lightweight desktop LaTeX editor written in Rust, with the PDF compiled and shown inside the app and your projects synced to your own Google Drive.

## Features

- Editor with syntax highlighting, line numbers and a clickable document outline
- Compilation with [Tectonic](https://tectonic-typesetting.github.io) (XeLaTeX) and in-app PDF rendering ([hayro](https://crates.io/crates/hayro))
- Draggable divider between code and PDF, zoom, page counter
- Local projects and Google Drive sync (`LuminaTeX` folder, `drive.file` scope), compiled PDF included
- Project menu: rename, delete (to the Recycle Bin), duplicate, export as `.zip`

## Building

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
