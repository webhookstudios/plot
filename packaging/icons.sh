#!/usr/bin/env bash
# Regenerate every app icon from assets/app-icon/plot.svg.
#
# Needs: resvg (cargo install resvg) and Python with Pillow (for the .ico and .icns). The outputs
# are committed, so builds and packaging never need these tools.
#
#   packaging/icons.sh
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIR="$ROOT/assets/app-icon"
SVG="$DIR/plot.svg"
ID="io.github.webhookstudios.Plot"

command -v resvg >/dev/null || { echo "error: resvg not found (cargo install resvg)" >&2; exit 1; }

resvg -w 1024 -h 1024 "$SVG" "$DIR/plot-1024.png" </dev/null
mkdir -p "$DIR/hicolor/scalable/apps"
cp "$SVG" "$DIR/hicolor/scalable/apps/$ID.svg"
python3 - "$DIR" "$ID" <<'PY'
import os, sys
from PIL import Image
d, app_id = sys.argv[1], sys.argv[2]
big = Image.open(f"{d}/plot-1024.png").convert("RGBA")
for s in (16, 24, 32, 48, 64, 128, 256, 512):
    os.makedirs(f"{d}/hicolor/{s}x{s}/apps", exist_ok=True)
    big.resize((s, s), Image.LANCZOS).save(f"{d}/hicolor/{s}x{s}/apps/{app_id}.png")
# macOS: the tile on Apple's grid, an 824/1024 body with a transparent margin.
mac = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
body = big.resize((824, 824), Image.LANCZOS)
mac.paste(body, (100, 100), body)
mac.resize((512, 512), Image.LANCZOS).save(f"{d}/plot-macos-512.png")
mac.save(f"{d}/plot.icns")
big.save(f"{d}/plot.ico", sizes=[(s, s) for s in (16, 24, 32, 48, 64, 128, 256)])
PY
