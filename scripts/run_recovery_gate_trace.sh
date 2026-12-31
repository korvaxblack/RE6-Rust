#!/usr/bin/env bash
# Compatibility wrapper: the recovery-gate/get-up probes now live in sweeps.py "25-26" "trace".
# Log: RE6_GATE_LOG (or RE6_TRACE_LOG), default per-run /tmp/re6-trace-25-26-<stamp>.jsonl (see run_trace.sh).
[[ -n "${RE6_GATE_LOG:-}" ]] && export RE6_TRACE_LOG="$RE6_GATE_LOG"
exec "$(dirname "${BASH_SOURCE[0]}")/run_trace.sh" 25-26 "$@"
