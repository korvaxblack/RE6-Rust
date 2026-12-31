#!/usr/bin/env bash
# Fully automated trace: private Xvfb + run_trace.sh (winedbg/trace_gdb) + xdotool menu driver.
#   scripts/run_auto_trace.sh SCENARIO KEY [KEY...]
#   scripts/run_auto_trace.sh --list
# SCENARIO is a key in scripts/auto_scenarios.py or a .json file (see re6_auto.py).
# Env: RE6_AUTO_DISPLAY (existing X display; default starts a private Xvfb :98),
#      RE6_AUTO_WINDOW, RE6_NO_PAD (default 1), RE6_TRACE_NO_COPY.
# Outputs: trace log /tmp/re6-auto-<scenario>-<stamp>.jsonl, run log .run.log, shots dir, traces/ copy.
set -euo pipefail

scripts="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [[ "${1:-}" == "--list" || "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
  sed -n '2,10p' "${BASH_SOURCE[0]}"
  python3 - "$scripts" <<'PY'
import sys; sys.path.insert(0, sys.argv[1])
from auto_scenarios import SCENARIOS
for k, v in SCENARIOS.items():
    print("%-20s steps=%d input=%d" % (k, len(v.get("steps", [])), len(v.get("input", []))))
PY
  exit 0
fi
if [[ $# -lt 2 ]]; then
  echo "usage: scripts/run_auto_trace.sh SCENARIO KEY [KEY...]" >&2
  exit 2
fi
scenario="$1"; shift
stamp="$(date +%Y%m%d-%H%M%S)"
work="/tmp/re6-auto-${scenario}-${stamp}"
log="${work}.jsonl"
runlog="${work}.run.log"
input_json="${work}.input.json"

# Extract the optional frame-scripted input block from the scenario.
python3 - "$scripts" "$scenario" "$input_json" <<'PY'
import json, os, sys
scripts, scenario, out = sys.argv[1:4]
sys.path.insert(0, scripts)
if os.path.exists(scenario):
    spec = json.load(open(scenario))
else:
    from auto_scenarios import SCENARIOS
    if scenario not in SCENARIOS:
        sys.exit("unknown scenario %r" % scenario)
    spec = SCENARIOS[scenario]
if spec.get("input"):
    json.dump(spec["input"], open(out, "w"))
else:
    if os.path.exists(out):
        os.remove(out)
PY

# Private Xvfb so we never disturb the real desktop (unless RE6_AUTO_DISPLAY is given).
xvfb_pid=""
if [[ -n "${RE6_AUTO_DISPLAY:-}" ]]; then
  display="$RE6_AUTO_DISPLAY"
else
  display=""
  for n in $(seq 98 120); do
    if [[ ! -e "/tmp/.X11-unix/X$n" ]]; then display=":$n"; break; fi
  done
  [[ -n "$display" ]] || { echo "no free Xvfb display" >&2; exit 1; }
  Xvfb "$display" -screen 0 1280x720x24 -nolisten tcp >"${work}.xvfb.log" 2>&1 &
  xvfb_pid=$!
  for _ in $(seq 1 50); do [[ -e "/tmp/.X11-unix/X${display#:}" ]] && break; sleep 0.1; done
fi

cleanup() {
  if [[ -n "${trace_pid:-}" ]] && kill -0 "$trace_pid" 2>/dev/null; then
    kill -- "-$trace_pid" 2>/dev/null || kill "$trace_pid" 2>/dev/null || true
  fi
  [[ -n "$xvfb_pid" ]] && kill "$xvfb_pid" 2>/dev/null || true
}
trap cleanup EXIT

export DISPLAY="$display"
export RE6_AUTO=1
export RE6_AUTO_INPUT="$input_json"
[[ -f "$input_json" ]] || unset RE6_AUTO_INPUT
export RE6_SCRIPTS="$scripts"
export RE6_NO_PAD="${RE6_NO_PAD:-1}"
export RE6_AUTO_QUIT="${RE6_AUTO_QUIT:-1}"
# Optional: RE6_ZOMBIE_VAC=1 parks non-player actors at player pos + RE6_VAC_OFFSET
# (default "0,10000,0"); validated with camera-speed/input scripts 2026-12-23.

echo "=== auto trace: scenario=$scenario sweeps=$* display=$display ==="
echo "log: $log"
setsid env RE6_TRACE_LOG="$log" "$scripts/run_trace.sh" "$@" >"$runlog" 2>&1 &
trace_pid=$!

set +e
python3 "$scripts/re6_auto.py" --display "$display" --log "$log" --scenario "$scenario"
driver_status=$?
set -e
if [[ $driver_status -ne 0 ]]; then
  echo "--- driver failed; run log tail: $runlog ---" >&2
  tail -30 "$runlog" >&2 || true
  exit "$driver_status"
fi

# The scenario normally exits the game through the menus; give run_trace a moment to finish.
for _ in $(seq 1 120); do
  kill -0 "$trace_pid" 2>/dev/null || break
  sleep 1
done
if kill -0 "$trace_pid" 2>/dev/null; then
  echo "game still running after scenario; stopping trace process group" >&2
  kill -- "-$trace_pid" 2>/dev/null || kill "$trace_pid" 2>/dev/null || true
fi
wait "$trace_pid" 2>/dev/null; trace_status=$?
trace_pid=""
echo "=== done: driver=$driver_status run_trace=$trace_status ==="
echo "log: $log"
echo "run log: $runlog"
echo "shots: ${log%.jsonl}.shots"
exit "$trace_status"
