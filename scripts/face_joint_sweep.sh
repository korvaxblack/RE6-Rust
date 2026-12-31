#!/bin/bash
# Sweep face joints: for each LMT id, poke it 1.5 downward and report which pixels move.
# Answers "which joint owns the eyelid/lip/brow mesh region" without guessing rig semantics.
cd "$(dirname "${BASH_SOURCE[0]}")/.." || exit 1
BASE=/tmp/jbase.png
[ -s "$BASE" ] || { CAP_FRAME=245 CAM_FREE=-125,10,-33,155 ./scripts/re6cap.sh "$BASE" s1200 >/dev/null 2>&1; }
for id in "$@"; do
  FACE_POKE="$id:0,-1.5,0" CAP_FRAME=245 CAM_FREE=-125,10,-33,155 ./scripts/re6cap.sh "/tmp/j$id.png" s1200 >/dev/null 2>&1
  python3 - "$BASE" "/tmp/j$id.png" "$id" <<'PY'
import sys
from PIL import Image, ImageChops
a, b, i = sys.argv[1], sys.argv[2], sys.argv[3]
try:
    d = ImageChops.difference(Image.open(a).convert('RGB'), Image.open(b).convert('RGB')).convert('L')
except Exception as e:
    print(f"id {i}: FAILED {e}"); sys.exit()
m = d.point(lambda v: 255 if v > 8 else 0)
print(f"id {i:>3}: changed {sum(1 for v in m.get_flattened_data() if v):6d} px  bbox {m.getbbox()}")
PY
done
