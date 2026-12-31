#!/usr/bin/env bash
# Launch the interactive viewer with locomotion tracing and print the last sampled position on exit.
set -uo pipefail

scripts="$(cd -- "$(dirname -- "${BASH_SOURCE[0]}")" && pwd)"
repo="$(dirname -- "$scripts")"
stage="${1:-s1200}"
character="${CHAR_ID:-1}"
if (($#)); then shift; fi
log="${RE6_VIEWER_TRACE_LOG:-/tmp/re6-viewer-position-$(date +%Y%m%d-%H%M%S).log}"
mkdir -p "$(dirname -- "$log")"
: > "$log"
ln -sfn "$log" /tmp/re6-viewer-position-latest.log

cd "$repo/re6_archive"
printf 'Starting interactive viewer for %s as character %s. Trace log: %s\n' "$stage" "$character" "$log"
printf 'Move Helena beside the can, stop, then exit normally; the final sampled position will print here.\n'
set +e
CHAR_ID="$character" TRACE=1 cargo run --release --features viewer --example play -- "$stage" "$@" 2>&1 | tee -a "$log"
status=${PIPESTATUS[0]}
set -e

last_position="$(grep 'pos Vec3(' "$log" | tail -n 1 || true)"
if [[ -n "$last_position" ]]; then
  printf '\nLast sampled player position:\n%s\n' "$last_position" | tee -a "$log"
else
  printf '\nNo position sample found; inspect %s\n' "$log" | tee -a "$log"
fi
printf 'Full log: %s\n' "$log"
exit "$status"
