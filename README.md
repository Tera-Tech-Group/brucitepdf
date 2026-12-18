<p align="center">
  <a href="https://norite.studio/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="docs/brand/norite-lockup-dark.svg">
      <img alt="Norite" src="docs/brand/norite-lockup-light.svg" width="220">
    </picture>
  </a>
</p>

<p align="center">
  <img src="assets/app-icon/brucitepdf.svg" width="128" height="128" alt="BrucitePDF icon: a folded page over a stacked sheet on mineral green">
</p>

<h1 align="center">BrucitePDF</h1>

<p align="center">
  <b>A fast, local, private PDF editor — part of the Norite Suite.</b><br>
  Read, annotate, fill and sign forms, organize, combine, split, edit, redact, protect and export PDFs in a native Rust application.<br>
  macOS · Windows · Linux · FreeBSD · Web
</p>

<p align="center">
  <img alt="Written in Rust" src="https://img.shields.io/badge/written%20in-Rust-3F7550?style=flat-square">
  <img alt="Platforms: macOS, Windows, Linux, FreeBSD, web" src="https://img.shields.io/badge/runs%20on-macOS%20%C2%B7%20Windows%20%C2%B7%20Linux%20%C2%B7%20FreeBSD%20%C2%B7%20web-2A2A2D?style=flat-square">
  <img alt="No account, no telemetry" src="https://img.shields.io/badge/no%20account-no%20telemetry-3F7550?style=flat-square">
</p>

<p align="center">
  <a href="https://norite.studio/brucitepdf"><b>BrucitePDF</b></a> ·
  <a href="https://norite.studio/docs/brucitepdf">Documentation</a> ·
  <a href="https://norite.studio/">Norite Suite</a>
</p>

---

## Highlights

- **Faithful rendering**: World scripts, vertical CJK, colour emoji, gradients, soft masks, transparency, and optional content layers.
- **Non-destructive editing**: Incremental saves preserve original bytes where possible; atomic writes, deep undo, and crash recovery keep documents safe.
- **Complete PDF workflows**: Read, search, comment, fill and sign forms, organize/combine/split pages, edit text and images, run OCR, redact, preflight, and export.
- **Local & private**: Runs completely offline with no telemetry, no account, and no cloud processing.
- **Scriptable CLI & opt-in MCP**: `brucitepdf-cli` exposes batch commands, automation tools, and an opt-in Model Context Protocol server (`brucitepdf-cli mcp`).

## Building from source

```sh
# Desktop app (produces target/release/brucitepdf)
cargo build --release -p pdfcraft

# Headless CLI & opt-in MCP server (produces target/release/brucitepdf-cli)
cargo build --release -p pdfcraft-cli

# Run desktop app
cargo run -p pdfcraft --bin brucitepdf -- path/to/file.pdf

# Run CLI
cargo run -p pdfcraft-cli --bin brucitepdf-cli -- --help
```

## CLI quick reference

```sh
brucitepdf-cli info <file.pdf>
brucitepdf-cli render <file.pdf> --page 1 --dpi 150 --out page.png
brucitepdf-cli text <file.pdf>
brucitepdf-cli combine a.pdf b.pdf --out combined.pdf
brucitepdf-cli split input.pdf --every 5 --out-dir ./parts
brucitepdf-cli audit input.pdf
brucitepdf-cli tools
brucitepdf-cli mcp --automation-read-root ./in --automation-write-root ./out
```

## The Norite Suite

BrucitePDF is one of seven mineral-named tools in the **Norite** suite:

| Product | Role |
|---|---|
| **BrucitePDF** | PDF editor |
| **WulfeniteCAD** | 2D CAD |
| **BorniteUI** | Interface design |
| **LimonitePaint** | Raster image editor |
| **BrookitePhoto** | Photo library & RAW |
| **Cryolite3D** | Parametric 3D CAD |
| **StibniteVector** | Vector illustration |

## Licensing & attribution

BrucitePDF is licensed under the MIT License or the Apache License, Version 2.0. The licence texts, the copyright notice, and the per-file list of third-party material are [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), [NOTICE](NOTICE), and [ATTRIBUTION.md](ATTRIBUTION.md).

The Norite and BrucitePDF names, wordmarks, marks, and app icons in `docs/brand/` and `assets/app-icon/` are trademarks of Norite and are not open source (see [docs/brand/LICENSE-brand.txt](docs/brand/LICENSE-brand.txt)).
