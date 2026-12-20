<div align="right">

**English | [Русский](README.ru.md)**

</div>

<div align="center">

# <a href="https://github.com/princessbublgum03-alt/doccore">doccore</a>

<p>
  <strong>One document engine. Four platforms. No server required.</strong>
</p>

<p>
  <a href="https://github.com/princessbublgum03-alt/doccore/actions/workflows/build-all.yml"><strong>Build status</strong></a>
  &nbsp;·&nbsp;
  <a href="https://princessbublgum03-alt.github.io/doccore/"><strong>Open Web App</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/princessbublgum03-alt/doccore/actions"><strong>Build artifacts</strong></a>
  &nbsp;·&nbsp;
  <a href="https://github.com/princessbublgum03-alt/doccore">Source code</a>
</p>

<p>
  <strong><span style="color:#7C6EE6">RUST</span></strong>
  &nbsp; / &nbsp;
  <strong><span style="color:#299D83">OFFLINE-FIRST</span></strong>
  &nbsp; / &nbsp;
  <strong><span style="color:#D18A42">LINUX · WINDOWS · ANDROID · WEB</span></strong>
</p>

<p>
  <img src="https://img.shields.io/badge/core-0.8.0-7C6EE6?style=flat-square" alt="Core 0.8.0">
  <img src="https://img.shields.io/badge/CLI-0.3.0-299D83?style=flat-square" alt="CLI 0.3.0">
  <img src="https://img.shields.io/badge/license-MIT-D18A42?style=flat-square" alt="MIT License">
  <img src="https://img.shields.io/badge/language-Rust-orange?style=flat-square" alt="Rust">
</p>

</div>

---

**doccore** is a cross-platform Rust document-processing engine with a CLI, Android native library, and browser-based WebAssembly build. It converts supported documents to Markdown, extracts tables, compares document revisions, searches text, and performs common PDF operations.

Processing is designed to run locally. The WebAssembly build executes in the browser without sending documents to an application server.

## Features

### Document processing

- **Document-to-Markdown conversion.** Uses the vendored `anydoc` parser and `pdf-inspector` for supported document formats.
- **PDF text extraction.** Fast extraction for text-based PDFs, with OCR support in native builds for scanned pages.
- **Multilingual OCR packs.** Modular recognition packs for Cyrillic/English, European Latin, CJK, and Arabic scripts.
- **Table extraction.** Parses Markdown tables and exports structured JSON or CSV.
- **Excel-friendly CSV.** UTF-8 BOM and semicolon delimiter help preserve Cyrillic text in Windows Excel.
- **Text search.** Case-insensitive search with line numbers and contextual snippets.
- **Document diff.** Compares converted documents and reports added, removed, and unchanged lines.

### PDF tools

- Inspect PDF metadata and page count.
- Remove document metadata.
- Merge multiple PDFs.
- Split a PDF into single-page files.
- Rotate, delete, extract, and reorder pages.

### Platform targets

| Target | Output | Purpose |
| --- | --- | --- |
| **Linux x86_64** | CLI binary | Document conversion and PDF utilities |
| **Windows x86_64** | CLI executable | Document conversion and PDF utilities |
| **Android ARM64 / ARMv7** | Native libraries (`libdoccore.so`) | Integration into Android applications |
| **WebAssembly** | WASM package and browser UI | Local document processing in a browser |

## Try it in your browser

**[Launch doccore Web App](https://princessbublgum03-alt.github.io/doccore/)**

The browser version runs locally with WebAssembly. Select a document in the page to convert it, extract tables, search its text, compare text, and use the supported PDF tools.

## Architecture

| Component | Role |
| --- | --- |
| **`doccore/`** | Shared Rust library: conversion, OCR integration, search, diff, table export, and PDF operations |
| **`doccore-cli/`** | Command-line interface for Linux and Windows |
| **`doccore-wasm/`** | wasm-bindgen interface for browser builds |
| **`web/`** | Browser application |
| **`vendor/anydoc`** | Pinned Git submodule for document parsing |
| **`vendor/pdf-inspector`** | Pinned Git submodule for PDF extraction and OCR integration |
| **`.github/workflows/build-all.yml`** | Multi-platform CI build |

## CLI

The executable is named `doccore`.

```bash
# Convert a supported document to Markdown
doccore convert report.pdf

# Extract tables to CSV (semicolon delimiter, UTF-8 BOM)
doccore to-csv report.pdf tables.csv

# Export extracted tables as JSON
doccore to-json report.pdf

# Compare two documents
doccore diff old.pdf new.pdf

# Search inside a document
doccore search report.pdf "invoice number"

# Inspect or remove PDF metadata
doccore inspect-meta report.pdf
doccore strip-meta input.pdf cleaned.pdf

# PDF page operations
doccore merge merged.pdf first.pdf second.pdf
doccore split report.pdf pages/
doccore rotate report.pdf 1 90 rotated.pdf
doccore reorder report.pdf 3,1,2 reordered.pdf

# List built-in presets and available OCR packs
doccore presets
doccore packs
```

Run `doccore` without arguments to print the complete command list.

## Build

### Requirements

- Rust **1.88 or newer** (the shared core declares `rust-version = "1.88"`)
- Git with submodule support
- Python 3 for the source compatibility patch step
- For WebAssembly: `wasm32-unknown-unknown` and `wasm-pack`
- For Android: Android NDK and the Rust Android targets

### Clone the repository

```bash
git clone --recurse-submodules https://github.com/princessbublgum03-alt/doccore.git
cd doccore
```

If you already cloned without submodules:

```bash
git submodule update --init --recursive
```

### Build the CLI

```bash
python patches/apply_patches.py
cargo build --release -p doccore-cli
```

The executable is written to `target/release/doccore` (or `doccore.exe` on Windows).

### Build WebAssembly

```bash
rustup target add wasm32-unknown-unknown
cargo install wasm-pack
python patches/apply_patches.py
mkdir -p dist/wasm
cp web/index.html dist/index.html
wasm-pack build doccore-wasm --target web --release --out-dir ../dist/wasm
```

### Build Android libraries

Install the Android NDK, add the Rust targets, and install cargo-ndk:

```bash
rustup target add aarch64-linux-android armv7-linux-androideabi
cargo install cargo-ndk
python patches/apply_patches.py
cargo ndk -t arm64-v8a -t armeabi-v7a -o jniLibs build --release -p doccore
```

The Android build produces native libraries under `jniLibs/`.

## Continuous integration

The workflow at `.github/workflows/build-all.yml` runs on pushes to `main` and can also be started manually. It builds:

- Linux x86_64 CLI
- Windows x86_64 CLI
- Android ARM64 and ARMv7 native libraries
- Browser application and WebAssembly package

Each successful job uploads its output as a GitHub Actions artifact. See [workflow runs](https://github.com/princessbublgum03-alt/doccore/actions).

## Compatibility notes

- OCR is enabled for native targets. The WebAssembly dependency configuration intentionally excludes the native OCR pipeline.
- OCR model packs may require downloading language data; availability and recognition quality depend on the selected model and document.
- PDF parsing and conversion results depend on the source file structure. Encrypted, malformed, or image-only documents may require additional handling.
- The project does not claim identical performance or output across every document and platform.

## License

This project is distributed under the **MIT License**. See [LICENSE](LICENSE) if present in the repository.

---

<div align="center">

<strong><span style="color:#7C6EE6">Process locally.</span> <span style="color:#299D83">Keep formats open.</span> <span style="color:#D18A42">Ship everywhere.</span></strong>

<sub>doccore · Rust · PDF · OCR · WebAssembly</sub>

</div>
