#!/usr/bin/env bash
# Launch BH6 under Wine GDB with the probes declared in the "trace" block of sweeps.py entries.
#   scripts/run_trace.sh --list          sweeps that have a trace block (+ what to do in game)
#   scripts/run_trace.sh                 run ALL sweeps that have a trace block
#   scripts/run_trace.sh KEY [KEY...]    run only those probes
# Log: /tmp/re6-trace-<keys>-<YYYYmmdd-HHMMSS>.jsonl + .gdb.log, symlinked as /tmp/re6-trace-latest.*,
#      and copied into <repo>/traces/ (.gdb.txt, since *.log is gitignored) when the game exits.
#      Gamepad input is logged alongside (scripts/pad_log.py -> .pad.jsonl) and merged with the
#      probes into a time-ordered .timeline.txt (scripts/trace_timeline.py).
# Env: RE6_GAME_ROOT (default installed game below; do not point at the broken Decomp copy), RE6_TRACE_LOG (override log path), RE6_TRACE_NO_COPY=1,
#      RE6_ZOMBIE_VAC=1 (pin every non-player actor to player pos + RE6_VAC_OFFSET cm, default "0,10000,0"),
#      RE6_PAD_DEVICE (default first /dev/input/by-id/*-event-joystick), RE6_NO_PAD=1 (no pad log).
# Check the probe addresses against Ghidra first: python3 scripts/re6_sweep.py --groups-only KEY
set -euo pipefail

scripts="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
list_traces() {
  python3 - "$scripts" <<'PY'
import sys; sys.path.insert(0, sys.argv[1])
from sweeps import SWEEPS
for key, spec in SWEEPS.items():
    if "trace" in spec:
        print("%-8s %d probes  %s\n         in game: %s" % (key, len(spec["trace"]["probes"]), spec["title"], spec["trace"]["prompt"]))
PY
}

if [[ $# -gt 0 && ( "$1" == "--list" || "$1" == "--help" || "$1" == "-h" ) ]]; then
  sed -n '2,12p' "${BASH_SOURCE[0]}"
  list_traces
  exit 0
fi
if [[ $# -eq 0 ]]; then
  # No key: trace EVERY sweep that has a trace block (never a single hidden default).
  mapfile -t all_keys < <(python3 - "$scripts" <<'PY'
import sys; sys.path.insert(0, sys.argv[1])
from sweeps import SWEEPS
print("\n".join(k for k, v in SWEEPS.items() if "trace" in v))
PY
)
  set -- "${all_keys[@]}"
  printf 'No sweep key given -> tracing ALL trace sweeps: %s\n' "$*"
fi

python3 - "$scripts" "$@" <<'PY' || exit 1
import sys; sys.path.insert(0, sys.argv[1])
from sweeps import SWEEPS
bad = [k for k in sys.argv[2:] if "trace" not in SWEEPS.get(k, {})]
if bad:
    sys.exit("no trace block for: %s (see --list)" % " ".join(bad))
for k in sys.argv[2:]:
    print("[%s] in game: %s" % (k, SWEEPS[k]["trace"]["prompt"]))
PY

# Native game install only. The same-named Decomp project folder is a broken copy; never trace it.
game_root="${RE6_GAME_ROOT:-/media/montel/Extreme SSD/Games/Resident Evil 6}"
[[ -d "$game_root" ]] || { printf 'Missing game directory: %s\n' "$game_root" >&2; exit 1; }
game_root="$(cd "$game_root" && pwd -P)"
if [[ "$game_root" == "/media/montel/Extreme SSD/Games/Decomp/Resident Evil 6" ]]; then
  echo 'Refusing broken Decomp game copy; use /media/montel/Extreme SSD/Games/Resident Evil 6' >&2
  exit 1
fi
exe="$game_root/BH6.exe"
[[ -f "$exe" ]] || { printf 'Missing game executable: %s\n' "$exe" >&2; exit 1; }
command -v winedbg >/dev/null || { echo 'winedbg is required' >&2; exit 1; }
command -v winepath >/dev/null || { echo 'winepath is required' >&2; exit 1; }

stamp="$(date +%Y%m%d-%H%M%S)"
keys_tag="$(IFS=_; echo "$*")"
log="${RE6_TRACE_LOG:-/tmp/re6-trace-${keys_tag}-${stamp}.jsonl}"
[[ "$log" == /* ]] || log="$PWD/$log"
mkdir -p "$(dirname "$log")"
: > "$log"
gdb_log="${log%.jsonl}.gdb.log"
pad_log="${log%.jsonl}.pad.jsonl"
timeline="${log%.jsonl}.timeline.txt"
if [[ -z "${RE6_TRACE_LOG:-}" ]]; then
  ln -sfn "$log" /tmp/re6-trace-latest.jsonl
  ln -sfn "$gdb_log" /tmp/re6-trace-latest.gdb.log
  ln -sfn "$pad_log" /tmp/re6-trace-latest.pad.jsonl
  ln -sfn "$timeline" /tmp/re6-trace-latest.timeline.txt
fi
repo_traces="$(dirname "$scripts")/traces"
export RE6_TRACE_LOG="$log" RE6_SCRIPTS="$scripts" RE6_TRACE_KEYS="$*"
# Default to the Heroic RE6 prefix (when present) and map Hyperkin Competitor (2e24:1124) for
# Wine's SDL/XInput bus so BH6.exe sees the controller without manual env setup.
if [[ -z "${WINEPREFIX:-}" && -d "/home/montel/Games/Heroic/Prefixes/Resident Evil 6" ]]; then
  export WINEPREFIX="/home/montel/Games/Heroic/Prefixes/Resident Evil 6"
fi
if [[ -z "${SDL_GAMECONTROLLERCONFIG:-}" ]]; then
  export SDL_GAMECONTROLLERCONFIG="03000000242e00002411000010010000,Hyperkin Competitor,a:b0,b:b1,x:b2,y:b3,back:b6,guide:b8,start:b7,leftstick:b9,rightstick:b10,leftshoulder:b4,rightshoulder:b5,dpup:h0.1,dpdown:h0.4,dpleft:h0.8,dpright:h0.2,leftx:a0,lefty:a1,rightx:a3,righty:a4,lefttrigger:a2,righttrigger:a5,platform:Linux,"
fi
win_exe="$(winepath -w "$exe")"
cd "$game_root"

printf '=== Tracing sweeps: %s ===\nLog: %s\nGDB console: %s\n' "$*" "$log" "$gdb_log"
printf 'Check the console shows "[trace] N probes from sweeps [%s]".\nExit normally through the in-game menu (do not force-kill).\n' "$*"
pad_pid=""
if [[ -z "${RE6_NO_PAD:-}" ]]; then
  python3 "$scripts/pad_log.py" "$pad_log" &
  pad_pid=$!
  sleep 0.3
  if kill -0 "$pad_pid" 2>/dev/null; then
    printf 'Pad log: %s (%s)\n' "$pad_log" "$(python3 -c 'import json,sys; print(json.loads(open(sys.argv[1]).readline()).get("device"))' "$pad_log" 2>/dev/null)"
  else
    echo "warning: pad logging failed - see $pad_log (trace continues without it)" >&2; pad_pid=""
  fi
  trap '[[ -n "$pad_pid" ]] && kill "$pad_pid" 2>/dev/null' EXIT
fi
set +e
winedbg --gdb "$win_exe" 2>&1 <<GDB | tee "$gdb_log"
set pagination off
set confirm off
set breakpoint pending on
python
exec(open(r"$scripts/trace_gdb.py").read(), globals())
run()
end
GDB
status=$?
set -e
if [[ -n "$pad_pid" ]]; then kill "$pad_pid" 2>/dev/null; wait "$pad_pid" 2>/dev/null || true; fi
python3 "$scripts/trace_timeline.py" "$log" "$pad_log" > "$timeline" 2>&1 || true
printf 'Timeline (pad + probes): %s\n' "$timeline"

if [[ -z "${RE6_TRACE_NO_COPY:-}" ]]; then
  mkdir -p "$repo_traces"
  base="$(basename "${log%.jsonl}")"
  cp "$log" "$repo_traces/$base.jsonl"
  [[ -f "$gdb_log" ]] && cp "$gdb_log" "$repo_traces/$base.gdb.txt"
  for f in "$pad_log" "$timeline"; do [[ -f "$f" ]] && cp "$f" "$repo_traces/"; done
  printf 'Copied trace to %s/%s.{jsonl,gdb.txt,pad.jsonl,timeline.txt}\n' "$repo_traces" "$base"
fi
grep -q '"kind":"trace_ended"' "$log" || echo "warning: no trace_ended record in $log (debugger detached?) - read $gdb_log" >&2
exit "$status"
