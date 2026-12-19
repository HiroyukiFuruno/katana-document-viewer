#!/usr/bin/env bash
set -euo pipefail
# Execute from the pinned KatanA source root, once per hosted environment.
out="${1:?fresh absolute result root required}"
[[ "$out" == /* && ! -e "$out" ]]
mkdir -p "$out"
test "$(uname -m)" = x86_64
test "$(git rev-parse HEAD)" = 3fe40f42956e18f6458d787671f4d05a6c09de24
test "$(sha256sum assets/fixtures/sample.md | cut -d" " -f1)" = 489360a81d60af20d67f8ea47e251732a194983431ea1ab261627490cc9009e1
python3 - "$out/request-linux.json" <<'PY'
import json, sys
from pathlib import Path

p = Path("scripts/screenshot/examples/sample-typography-canonical-capture.json")
request = json.loads(p.read_text())
for fixture in request["fixture"]["workspace_files"]:
    if "source" in fixture:
        assert Path(fixture["source"]).resolve(strict=True).is_file()
launch, = [s for s in request["steps"] if s["type"] == "launch"]
# Only window size differs; strict logical content dimensions, 2x evidence
# and clean interaction remain required, under observed Linux window chrome.
assert launch["logical_viewport"] == {"width": 1282.5, "height": 2387}
launch["logical_viewport"] = {"width": 1278, "height": 2418.5}
Path(sys.argv[1]).write_text(json.dumps(request, indent=2) + "\n")
PY
for attempt in first second; do
  capture="$out/$attempt"
  xvfb-run -a bash scripts/screenshot/run.sh --request "$out/request-linux.json" --output "$capture" 2>&1 | tee "$out/$attempt.log"
  python3 - "$capture" <<'PY'
import json, subprocess, sys
from pathlib import Path

root = Path(sys.argv[1])
doc = json.loads((root / "sample-typography-preview-geometry.json").read_text())
assert doc["configured_font_size"] == 14 and doc["pixels_per_point"] == 2
g = doc["preview_geometry"]
assert g["scroll_y"] == 0 and doc["require_clean_interaction_state"]
assert g["viewport"]["width"] == 1187 and g["viewport"]["height"] == 2225
c = g["physical_crop"]
assert c["width"] == 2374 and c["height"] == 4450
assert 0 <= c["x"] <= g["full_screenshot"]["width"] - c["width"]
assert 0 <= c["y"] <= g["full_screenshot"]["height"] - c["height"]
subprocess.run(
    ["convert", str(root / "sample-typography-full.png"), "-crop",
     f"{c['width']}x{c['height']}+{c['x']}+{c['y']}", "+repage",
     "-alpha", "off", "ppm:" + str(root / "body-crop.ppm")],
    check=True,
)
PY
done
sha256sum "$out"/{first,second}/body-crop.ppm > "$out/body-crops.sha256"
cmp "$out/first/body-crop.ppm" "$out/second/body-crop.ppm"
