#!/usr/bin/env bash
# Regenerate the app icons from assets/app-icon/brucitepdf.svg and the Windows PDF file icon
# from assets/app-icon/brucitepdf-document.svg.
#
# Needs: resvg (or ImageMagick `magick`) and python3 (stdlib + optional iconutil on macOS).
# After running it, update sha256 values in ATTRIBUTION.toml, then `cargo xtask assets --write`.
#
#   packaging/icons.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIR="$ROOT/assets/app-icon"
SVG="$DIR/brucitepdf.svg"
ID="studio.norite.brucitepdf"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

render() {
  local src="$1" size="$2" out="$3"
  if command -v resvg >/dev/null; then
    resvg -w "$size" -h "$size" "$src" "$out" </dev/null
  elif command -v magick >/dev/null; then
    magick -background none -density 300 "$src" -resize "${size}x${size}" "$out"
  else
    echo "error: neither resvg nor magick found" >&2
    exit 1
  fi
}

# macOS Apple icon grid: 824 px body centred on a transparent 1024 canvas.
MAC="$TMP/macos.svg"
{
  echo '<svg xmlns="http://www.w3.org/2000/svg" xmlns:xlink="http://www.w3.org/1999/xlink" viewBox="0 0 1024 1024">'
  echo '<image x="100" y="100" width="824" height="824" xlink:href="'"$SVG"'"/>'
  echo '</svg>'
} >"$MAC"

render "$MAC" 1024 "$DIR/brucitepdf-1024.png"

for s in 16 24 32 48 64 128 256 512; do
  mkdir -p "$DIR/hicolor/${s}x${s}/apps"
  render "$SVG" "$s" "$DIR/hicolor/${s}x${s}/apps/$ID.png"
done
mkdir -p "$DIR/hicolor/scalable/apps"
cp "$SVG" "$DIR/hicolor/scalable/apps/$ID.svg"

for name in brucitepdf brucitepdf-document brucitepdf-nightly; do
  ICO_PNGS=()
  for s in 16 20 24 32 40 48 64 128 256; do
    render "$DIR/$name.svg" "$s" "$TMP/$name-$s.png"
    ICO_PNGS+=("$TMP/$name-$s.png")
  done
  python3 - "$DIR/$name.ico" "${ICO_PNGS[@]}" <<'PY'
import struct, sys
out, pngs = sys.argv[1], sys.argv[2:]
blobs = [open(p, "rb").read() for p in pngs]
head = struct.pack("<HHH", 0, 1, len(blobs))
entries, data, offset = b"", b"", 6 + 16 * len(blobs)
for b in blobs:
    w, h = struct.unpack(">II", b[16:24])
    entries += struct.pack("<BBBBHHII", w % 256, h % 256, 0, 0, 1, 32, len(b), offset)
    data += b
    offset += len(b)
open(out, "wb").write(head + entries + data)
PY
done

if command -v iconutil >/dev/null; then
  SET="$TMP/brucitepdf.iconset"
  mkdir -p "$SET"
  for s in 16 32 128 256 512; do
    render "$MAC" "$s" "$SET/icon_${s}x${s}.png"
    render "$MAC" $((s * 2)) "$SET/icon_${s}x${s}@2x.png"
  done
  iconutil -c icns -o "$DIR/brucitepdf.icns" "$SET"
else
  echo "warning: iconutil not found (macOS only); brucitepdf.icns not regenerated" >&2
fi
echo "icons written to $DIR"
