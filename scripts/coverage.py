#!/usr/bin/env python3
"""Player-animation coverage report: 705 player action rows grouped by evaluator callback.

Offline (no Ghidra needed). Sources:
  ACTION_TABLE.md table      row -> class name, evaluator (the dumped native callback table)
  sweeps.py                  S = callback pinned/decompiled by a re6_sweep sweep, T = in a trace probe
  *.md (except table rows)   D = evaluator address mentioned in the RE notes
  re6_archive src/examples   V = viewer references the action id (ActionId(N), requested_id(N), N | M)

    python3 scripts/coverage.py                      # rewrite PLAYER_ANIMATION_COVERAGE.md
    python3 scripts/coverage.py --stdout             # print instead
    python3 scripts/coverage.py --verify             # also check evaluators vs live Ghidra table

Groups are sorted as a work queue: least-covered first, then most rows.
"""
import argparse
import re
import sys
from collections import defaultdict
from datetime import date
from pathlib import Path

SCRIPTS = Path(__file__).resolve().parent
ROOT = SCRIPTS.parent
DOCS = ROOT / "docs"
OUT = DOCS / "PLAYER_ANIMATION_COVERAGE.md"
VIEWER = [ROOT / "re6_archive" / "src" / "combat.rs", ROOT / "re6_archive" / "examples" / "play.rs"]
PLAYER_ROWS = 705
ROW = re.compile(r"^\| (\d+) \| ([^|]*)\| ([^|]*)\| (0x[0-9a-f]+) \|", re.M)
sys.path.insert(0, str(SCRIPTS))


def action_table():
    text = (DOCS / "ACTION_TABLE.md").read_text(encoding="utf-8")
    rows = {int(m[1]): (m[2].strip(), int(m[4], 16)) for m in ROW.finditer(text)}
    missing = [r for r in range(PLAYER_ROWS) if r not in rows]
    if missing:
        sys.exit("ACTION_TABLE.md lacks rows %s" % missing[:10])
    return rows, ROW.sub("", text)


def sweep_refs():
    """Every int / FUN_ name anywhere in a sweep's data -> {address: [keys]}, plus trace addresses."""
    from sweeps import SWEEPS
    pinned, traced = defaultdict(set), defaultdict(set)

    def walk(value, key, out):
        if isinstance(value, bool):
            return
        if isinstance(value, int) and value > 0x400000:
            out[value].add(key)
        elif isinstance(value, str):
            for m in re.finditer(r"(?:FUN_|0x)([0-9a-fA-F]{8})", value):
                out[int(m[1], 16)].add(key)
        elif isinstance(value, dict):
            for k, v in value.items():
                walk(k, key, out)
                walk(v, key, out)
        elif isinstance(value, (list, tuple, set)):
            for v in value:
                walk(v, key, out)

    for key, spec in SWEEPS.items():
        walk(spec["steps"], key, pinned)
        walk(spec.get("trace", {}), key, traced)
    return pinned, traced


def doc_mentions(extra_text):
    texts = [extra_text] + [p.read_text(encoding="utf-8", errors="replace")
                            for p in DOCS.glob("*.md") if p.name not in ("ACTION_TABLE.md", OUT.name)]
    found = defaultdict(int)
    for text in texts:
        for m in re.finditer(r"(?:FUN_|0x)(00[0-9a-f]{6}|[0-9a-f]{6})\b", text, re.I):
            found[int(m[1], 16)] += 1
    return found


def viewer_actions():
    ids = set()
    for path in VIEWER:
        text = path.read_text(encoding="utf-8")
        ids.update(int(n) for n in re.findall(r"(?:ActionId|requested_id)\((\d+)\)", text))
        for m in re.finditer(r"matches!\([^,]+\.0,\s*([\d\s|.=]+)\)", text):
            for part in m[1].split("|"):
                bounds = [int(x) for x in re.findall(r"\d+", part)]
                ids.update(range(bounds[0], bounds[-1] + 1) if "..=" in part else bounds)
    return {i for i in ids if i < PLAYER_ROWS}


def verify(rows):
    from re6_sweep import MCPClient, Sweep, configured_url
    s = Sweep(MCPClient(configured_url()), "/BH6.exe", 60)
    bad = [(r, rows[r][1], s.callback(r)) for r in range(PLAYER_ROWS) if s.callback(r) != rows[r][1]]
    for r, doc, live in bad:
        print("row %d: ACTION_TABLE.md 0x%06x != Ghidra 0x%08x" % (r, doc, live), file=sys.stderr)
    return not bad


def report(rows, prose):
    pinned, traced = sweep_refs()
    docs = doc_mentions(prose)
    viewer = viewer_actions()
    groups = defaultdict(list)
    for r in range(PLAYER_ROWS):
        groups[rows[r][1]].append(r)
    # An "at" probe inside an evaluator body counts for that evaluator (nearest start <= pc).
    starts = sorted(cb for cb in groups if cb)
    for pc in list(traced):
        owner = max((cb for cb in starts if cb <= pc < cb + 0x400), default=None)
        if owner and owner != pc:
            traced[owner] |= traced[pc]

    def marks(cb, members):
        v = sum(r in viewer for r in members)
        return {"S": ",".join(sorted(pinned.get(cb, ()))), "T": ",".join(sorted(traced.get(cb, ()))),
                "D": docs.get(cb, 0), "V": v, "n": len(members)}

    table = []
    for cb, members in groups.items():
        m = marks(cb, members)
        score = bool(m["S"]) + bool(m["T"]) + bool(m["D"]) + (m["V"] == m["n"]) + (m["V"] > 0)
        table.append((score, -m["n"], cb, members, m))
    table.sort()

    def rows_text(members):
        spans, start = [], members[0]
        for a, b in zip(members, members[1:] + [None]):
            if b != a + 1:
                spans.append(str(start) if start == a else "%d-%d" % (start, a))
                start = b
        return ", ".join(spans)

    def names(members):
        uniq = sorted({rows[r][0].replace("pl_act_", "") for r in members})
        return ", ".join(uniq[:4]) + (" …+%d" % (len(uniq) - 4) if len(uniq) > 4 else "")

    n_rows = lambda pred: sum(len(t[3]) for t in table if pred(t[4]))
    out = [
        "# Player animation coverage",
        "",
        "Generated by `python3 scripts/coverage.py` on %s — do not hand-edit; rerun after adding a sweep," % date.today(),
        "trace, doc note or viewer action. %d player action rows (0–%d), %d distinct evaluator callbacks." % (
            PLAYER_ROWS, PLAYER_ROWS - 1, len(groups)),
        "",
        "Columns: **S** = re6_sweep keys that pin/decompile the evaluator (`scripts/sweeps.py`); "
        "**T** = sweeps with an in-game GDB probe on it (`scripts/run_trace.sh KEY`); "
        "**D** = mentions of the evaluator address in the RE markdowns (prose, not the ACTION_TABLE dump); "
        "**V** = rows referenced by the viewer (`re6_archive` combat.rs/play.rs) / rows in group.",
        "",
        "Marks are heuristic pointers, not proof of correctness: D counts any mention, V counts any id use.",
        "",
        "## Summary",
        "",
        "| measure | rows | groups |",
        "|---|---|---|",
        "| evaluator pinned by a sweep (S) | %d | %d |" % (n_rows(lambda m: m["S"]), sum(bool(t[4]["S"]) for t in table)),
        "| in-game trace probe (T) | %d | %d |" % (n_rows(lambda m: m["T"]), sum(bool(t[4]["T"]) for t in table)),
        "| evaluator documented (D) | %d | %d |" % (n_rows(lambda m: m["D"]), sum(bool(t[4]["D"]) for t in table)),
        "| rows used by viewer (V) | %d | — |" % len(viewer),
        "| no S, D or V at all | %d | %d |" % (
            n_rows(lambda m: not (m["S"] or m["D"] or m["V"])),
            sum(not (t[4]["S"] or t[4]["D"] or t[4]["V"]) for t in table)),
        "",
        "## Work queue (least covered first)",
        "",
        "Pick from the top: add a `sweeps.py` entry for the evaluator (`re6_sweep.py --groups-only` to pin the "
        "group), document it, then add a `trace` block if the behaviour needs in-game confirmation.",
        "",
        "| evaluator | rows | n | actions | S | T | D | V |",
        "|---|---|---|---|---|---|---|---|",
    ]
    for _, _, cb, members, m in table:
        out.append("| `0x%08x` | %s | %d | %s | %s | %s | %s | %d/%d |" % (
            cb, rows_text(members), m["n"], names(members), m["S"] or "", m["T"] or "",
            m["D"] or "", m["V"], m["n"]))
    return "\n".join(out) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--stdout", action="store_true")
    parser.add_argument("--verify", action="store_true", help="compare evaluators with live Ghidra (MCP)")
    args = parser.parse_args()
    rows, prose = action_table()
    if args.verify and not verify(rows):
        return 1
    text = report(rows, prose)
    if args.stdout:
        print(text)
    else:
        OUT.write_text(text, encoding="utf-8")
        print("wrote", OUT)
    return 0


if __name__ == "__main__":
    sys.exit(main())
