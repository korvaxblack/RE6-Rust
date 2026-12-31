#!/usr/bin/env bash
set -uo pipefail

if [[ "${1:-}" == "--help" ]]; then
  echo 'Launch the native BH6.exe under Wine and save Wine diagnostics to a log.'
  echo 'Usage: scripts/launch_re6_with_crash_log.sh [log-file]'
  echo 'Default log: /tmp/re6-crash-<timestamp>.log (override with RE6_CRASH_LOG).'
  exit 0
fi

if (( $# > 1 )); then
  echo 'Usage: scripts/launch_re6_with_crash_log.sh [log-file]' >&2
  exit 2
fi

root="${RE6_GAME_ROOT:-$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)}"  # game install = parent of RE6-Project
exe="$root/BH6.exe"
wine_bin="${WINE:-wine}"
[[ -f "$exe" ]] || { printf 'Missing native game executable: %s\n' "$exe" >&2; exit 1; }
command -v "$wine_bin" >/dev/null || { printf 'Wine executable not found: %s\n' "$wine_bin" >&2; exit 1; }

log="${1:-${RE6_CRASH_LOG:-/tmp/re6-crash-$(date +%Y%m%d-%H%M%S).log}}"
[[ "$log" == /* ]] || log="$PWD/$log"
mkdir -p "$(dirname "$log")" || exit 1
export WINEDEBUG="${RE6_WINEDEBUG:-+timestamp,+pid,+tid,+seh}"

cd "$root" || exit 1
{
  printf 'Started: %s\nExecutable: %s\nWorking directory: %s\nWine: %s\nWINEPREFIX: %s\nWINEDEBUG: %s\n\n' \
    "$(date --iso-8601=seconds)" "$exe" "$root" "$wine_bin" "${WINEPREFIX:-default}" "$WINEDEBUG"
} | tee "$log"
printf 'Launching native Resident Evil 6 (BH6.exe); diagnostics: %s\n' "$log"

"$wine_bin" "$exe" 2>&1 | tee -a "$log"
status=${PIPESTATUS[0]}
printf '\nWine/game process exit status: %d\nEnded: %s\n' "$status" "$(date --iso-8601=seconds)" | tee -a "$log"
exit "$status"
