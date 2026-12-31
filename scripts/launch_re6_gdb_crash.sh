#!/usr/bin/env bash
set -uo pipefail

if [[ "${1:-}" == "--help" ]]; then
  echo 'Launch native BH6.exe under Wine GDB and log the stop-time backtrace/registers.'
  echo 'Usage: scripts/launch_re6_gdb_crash.sh [log-file]'
  echo 'Default log: /tmp/re6-save-crash-gdb-<timestamp>.log (override with RE6_GDB_LOG).'
  exit 0
fi

if (( $# > 1 )); then
  echo 'Usage: scripts/launch_re6_gdb_crash.sh [log-file]' >&2
  exit 2
fi

root="${RE6_GAME_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"  # game install = parent of RE6-Project
exe="$root/BH6.exe"
[[ -f "$exe" ]] || { printf 'Missing native game executable: %s\n' "$exe" >&2; exit 1; }
command -v winedbg >/dev/null || { echo 'winedbg is required' >&2; exit 1; }
command -v winepath >/dev/null || { echo 'winepath is required' >&2; exit 1; }

log="${1:-${RE6_GDB_LOG:-/tmp/re6-save-crash-gdb-$(date +%Y%m%d-%H%M%S).log}}"
[[ "$log" == /* ]] || log="$PWD/$log"
mkdir -p "$(dirname "$log")" || exit 1
export WINEDEBUG="${RE6_WINEDEBUG:-+timestamp,+pid,+tid}"
win_exe="$(winepath -w "$exe")"
cd "$root" || exit 1

printf 'Launching native BH6.exe under Wine GDB. Reproduce the new-game save crash.\nLog: %s\n' "$log"

winedbg --gdb "$win_exe" 2>&1 <<'GDB' | tee "$log"
set pagination off
set confirm off
set disassembly-flavor intel
handle SIGSEGV stop print nopass
continue
printf "\n=== GDB stop snapshot ===\n"
info program
info registers
bt full
x/32wx $esp-0x20
x/32wx $ebp-0x20
GDB
status=${PIPESTATUS[0]}
printf '\nWine GDB exit status: %d\n' "$status" | tee -a "$log"
exit "$status"
