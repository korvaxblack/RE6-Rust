#!/bin/bash
# usage: re6cap.sh [out.png] [stage]   (default: /tmp/re6cap.png s1200; env vars pass through). Headless only: Xvfb + lavapipe.
# Frame-exact: the viewer runs with a fixed 1/60 s step (FIXED_DT, implied by SHOT) and saves its own
# swapchain image at update CAP_FRAME (default 180), so on/off comparisons (e.g. GRIP_IK=0 vs 1)
# land on the identical animation frame. Wall-clock `sleep` + `import` captured whatever frame the
# software renderer happened to reach, which drifted by one or more frames between runs.
OUT=$(realpath -m "${1:-/tmp/re6cap.png}"); STAGE=${2:-s1200}; FRAME=${CAP_FRAME:-180}
cd "$(dirname "${BASH_SOURCE[0]}")/../re6_archive"
# `play` declares required-features = ["viewer"]; build it before launching so stale/missing
# binaries cannot hide a Cargo feature error.
cargo build --release --features viewer --example play || exit $?
export LIBGL_ALWAYS_SOFTWARE=1 VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/lvp_icd.json
rm -f "$OUT"
SHOT="$OUT" SHOT_FRAME="$FRAME" timeout 300 xvfb-run -a -s "-screen 0 1280x720x24" \
  "${PLAY_BIN:-./target/release/examples/play}" "$STAGE" > /tmp/re6cap.log 2>&1
pkill -9 -f "^${PLAY_BIN:-./target/release/examples/play} " 2>/dev/null
grep -E "loadout|panick|ERROR" /tmp/re6cap.log | head -5
for i in $(seq 1 20); do [ -s "$OUT" ] && break; sleep 0.5; done
[ -s "$OUT" ] && echo "captured $OUT at update $FRAME" || { echo "capture FAILED: $OUT"; exit 1; }
