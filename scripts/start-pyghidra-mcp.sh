#!/usr/bin/env bash
set -euo pipefail

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
GAME_ROOT="$(dirname "$REPO_ROOT")"   # working install: Resident Evil 6/
# Working-game project (BH6.exe already imported/analysed). The old Decomp/ghidra_project is the broken build.
GHIDRA_PROJECT="${GHIDRA_PROJECT:-$GAME_ROOT/ghidra project/RE6 Working.gpr}"
GHIDRA_INSTALL_DIR="${GHIDRA_INSTALL_DIR:-$HOME/Tools/ghidra_12.1.4_PUBLIC}"
JAVA_HOME="${JAVA_HOME:-/usr/lib/jvm/java-21-openjdk-amd64}"

[[ -f "$GHIDRA_PROJECT" ]] || { echo "Ghidra project not found: $GHIDRA_PROJECT" >&2; exit 1; }
[[ -x "$JAVA_HOME/bin/java" ]] || { echo "Java not found under JAVA_HOME=$JAVA_HOME" >&2; exit 1; }
[[ -d "$GHIDRA_INSTALL_DIR" ]] || { echo "Ghidra not found: $GHIDRA_INSTALL_DIR" >&2; exit 1; }
command -v uvx >/dev/null || { echo "uvx is required on PATH" >&2; exit 1; }

export GHIDRA_INSTALL_DIR JAVA_HOME
export PATH="$JAVA_HOME/bin:$PATH"

# Ghidra allows one opener per project: close any Ghidra GUI holding it (save first).
[[ ! -s "${GHIDRA_PROJECT%.gpr}.lock" ]] || echo "warning: project lock present; close other Ghidra sessions on it" >&2

# BH6.exe is already in the project, so no binary argument (passing one would re-import it).
# No --gui: the GUI transport needs Ghidra's protocol handler, which is not registered in this
# install (`MalformedURLException: Unknown protocol: ghidra` → "GUI MCP server failed to start").
# Headless is the supported path here and serves the same tools.
exec uvx pyghidra-mcp \
  --transport streamable-http \
  --host "${PYGHIDRA_MCP_HOST:-127.0.0.1}" \
  --port "${PYGHIDRA_MCP_PORT:-8000}" \
  --project-path "$(dirname "$GHIDRA_PROJECT")" \
  --project-name "$(basename "$GHIDRA_PROJECT" .gpr)"
