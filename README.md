# RustPDF

A fast, 100% offline, modern minimal desktop PDF viewer built with **Rust** and **Dioxus**.

## Features

- **Modern Minimal UI**: Clean Swiss-style single-row toolbar with crisp SVG icons
- **Light & Dark Themes**: Toggle between Light and Dark modes (persisted automatically)
- **Bilingual UI (EN / TH)**: English by default with instant Thai language switching (persisted automatically)
- **Continuous Scroll & Zoom**: Smooth vertical reading with `- / 100% / +` zoom controls (`50%–200%`)
- **Bookmarks**: Save and jump to bookmarked pages across sessions
- **Position Markers**: Place and jump to exact in-page position markers
- **Page Rotation**: Rotate individual pages or all pages 90° clockwise with saved state
- **Recent Files**: Quick access to up to 10 recently opened PDFs
- **100% Offline**: Zero network requests, zero telemetry, no external AI dependencies

## Tech Stack

- **Dioxus 0.5** (`dioxus-desktop`) — Reactive desktop UI framework
- **pdfium-render** — High-quality PDF rendering via PDFium
- **rfd** — Native OS file dialogs
- **Tokio** & **Futures** — Parallel page rendering

## Getting Started

### Prerequisites

- Rust & Cargo (`https://rustup.rs/`)
- PDFium shared library placed in `lib/`

### macOS (Apple Silicon / ARM64)

```bash
git clone https://github.com/equalignorecase/RustPDF.git
cd RustPDF

mkdir -p lib
curl -L -o pdfium-mac-arm64.tgz \
  "https://github.com/bblanchon/pdfium-binaries/releases/latest/download/pdfium-mac-arm64.tgz" && \
  tar -xzf pdfium-mac-arm64.tgz -C lib --strip-components=1 && \
  rm pdfium-mac-arm64.tgz

cargo run
```

For Intel Macs (`x64`), download `pdfium-mac-x64.tgz` instead.

### Open a PDF from CLI

```bash
cargo run -- /path/to/document.pdf
```

### Run Tests

```bash
cargo test
```

## Configuration & Storage

User settings (language, theme), bookmarks, markers, rotations, and recent files are stored locally under your OS config directory:

- **macOS**: `~/Library/Application Support/rustpdf/`
- **Linux**: `~/.config/rustpdf/`
- **Windows**: `%APPDATA%\rustpdf\`
