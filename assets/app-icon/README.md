# BrucitePDF app icon

<img src="brucitepdf.svg" alt="BrucitePDF app icon: a folded page over a stacked sheet on mineral green" width="128">

From the Norite brand guide (v3): flat solid BrucitePDF mineral green badge (`#3F7550`) with a Bone (`#F2EEE6`) glyph drawn at stroke weight 44 on a 1024 × 1024 rounded-square artboard (`rx=232`).

| Colour | Hex | Used for |
|---|---|---|
| BrucitePDF badge | `#3F7550` | flat solid badge fill |
| Bone | `#F2EEE6` | glyph strokes |
| Slate (Nightly) | `#2A2A2D` | Nightly badge fill |
| Brucite light tint (Nightly) | `#9FC7A8` | Nightly glyph strokes |

**Tile:** `viewBox="0 0 1024 1024"`, rounded square with `rx=232`. Windows and Linux icons use the full-bleed tile. macOS icons place it on Apple's grid (an 824 px body centred on a transparent 1024 px canvas).

## Files

| File | What it is |
|---|---|
| `brucitepdf.svg` | master vector from the Norite brand kit |
| `brucitepdf-1024.png` | 1024 px on Apple's grid; runtime Dock icon on macOS |
| `brucitepdf.icns` | macOS icon (16–1024 px) |
| `brucitepdf.ico` | Windows icon (16–256 px), embedded in `brucitepdf.exe` by `apps/pdfcraft/build.rs` |
| `brucitepdf-document.svg` | Windows PDF file icon master (Lucide document outline + BrucitePDF green badge) |
| `brucitepdf-document.ico` | Windows PDF file icon (16–256 px), embedded as resource 2 in `brucitepdf.exe` |
| `brucitepdf-nightly.*` | Nightly channel variant (Slate `#2A2A2D` badge, `#9FC7A8` glyph) |
| `hicolor/<n>x<n>/apps/studio.norite.brucitepdf.png` | Linux hicolor theme, 16–512 px; 256 px is the runtime icon on Windows and Linux |
| `hicolor/scalable/apps/studio.norite.brucitepdf.svg` | Linux scalable icon (copy of the master) |

## Regenerate

```sh
packaging/icons.sh        # needs resvg or magick, plus python3
cargo xtask assets --write
```
