#!/usr/bin/env python3
"""Read-only PyGhidra MCP sweep runner for BH6.exe (player-animation audits).

Every sweep is pure data in sweeps.py; this file holds the MCP client, the
action/callback table decoders and the step engine. Usage:

    python3 scripts/re6_sweep.py --list
    python3 scripts/re6_sweep.py 67            # one sweep (key from --list)
    python3 scripts/re6_sweep.py 64 66 67 --groups-only
    python3 scripts/re6_sweep.py all > /tmp/resweep.txt
    python3 scripts/re6_sweep.py --rows 9 21 --decompile FUN_00ab5a30 --disasm 0x00ab0fb0:20
    python3 scripts/re6_sweep.py --disasm 0x00ab15b0:120 --hex 0x00ab15b0:0x2f1
                                               # --disasm falls back to objdump on raw bytes when the
                                               # address has no code units; --hex prints pinnable bytes
                                               # ad-hoc exploration before writing a sweep entry

Exit status is non-zero if any expectation (callback group, anchor, needle,
byte pattern) fails or a listed function cannot be decompiled.
"""
import argparse
import json
import struct
import sys
from collections import Counter
from pathlib import Path
from urllib.error import URLError
from urllib.request import Request, urlopen

ACTION_TABLE_BASE = 0x0176AB90
CALLBACK_TABLE_BASE = 0x01769DB8
PARAMETER_TABLE_BASE = 0x0180BA88
ACTION_COUNT = 717
PLAYER_ACTION_COUNT = 705  # rows 0-704; enemy action metadata begins at 705


def configured_url():
    config = Path(__file__).resolve().parents[1] / ".pi" / "mcp.json"
    try:
        return json.loads(config.read_text(encoding="utf-8"))["mcpServers"]["pyghidra-mcp"]["url"]
    except (OSError, KeyError, ValueError):
        return "http://127.0.0.1:8000/mcp"


class MCPClient:
    """Minimal streamable-HTTP MCP client (stdlib only)."""

    def __init__(self, url, timeout=60, client_name="re6-sweep"):
        self.url, self.timeout, self.session, self.request_id = url, timeout, None, 0
        if not self._rpc("initialize", {
            "protocolVersion": "2025-03-26", "capabilities": {},
            "clientInfo": {"name": client_name, "version": "1.0"},
        }) or not self.session:
            raise RuntimeError("MCP initialize returned no session")
        self._rpc("notifications/initialized", {}, with_id=False)

    def _rpc(self, method, params, with_id=True):
        body = {"jsonrpc": "2.0", "method": method, "params": params}
        if with_id:
            self.request_id += 1
            body["id"] = self.request_id
        headers = {"Accept": "application/json, text/event-stream", "Content-Type": "application/json"}
        if self.session:
            headers.update({"MCP-Session-Id": self.session, "MCP-Protocol-Version": "2025-03-26"})
        with urlopen(Request(self.url, json.dumps(body).encode(), headers), timeout=self.timeout) as response:
            self.session = response.headers.get("Mcp-Session-Id", self.session)
            lines = response.read().decode("utf-8").splitlines()
        data = [line[6:].strip() for line in lines if line.startswith("data: ")]
        if not data:
            return None
        message = json.loads(data[-1])
        if "error" in message:
            raise RuntimeError(message["error"].get("message", str(message["error"])))
        return message.get("result")

    def call_tool(self, name, arguments):
        result = self._rpc("tools/call", {"name": name, "arguments": arguments})
        if result is None:
            raise RuntimeError("MCP returned no result for " + name)
        if result.get("isError"):
            raise RuntimeError(result.get("content", [{}])[0].get("text", "tool failed"))
        if "structuredContent" in result:
            return result["structuredContent"]
        text = result.get("content", [{}])[0].get("text", "")
        try:
            return json.loads(text)
        except ValueError:
            return text


class Sweep:
    """Per-run context: client, binary, lazily read tables, failure list."""

    def __init__(self, client, binary, timeout):
        self.client, self.binary, self.timeout = client, binary, timeout
        self.failures = []
        self._tables = {}

    def tool(self, name, **arguments):
        result = self.client.call_tool(name, dict(binary_name=self.binary, **arguments))
        if isinstance(result, dict) and result.get("error"):
            raise RuntimeError("%s: %s" % (name, result["error"]))
        return result

    def read(self, address, size):
        data = bytes.fromhex(self.tool("read_bytes", address="0x%08x" % address, size=size)["data"])
        if len(data) != size:
            raise RuntimeError("short read at 0x%08x: %d/%d bytes" % (address, len(data), size))
        return data

    def table(self, name):
        if name not in self._tables:
            base, size = {"actions": (ACTION_TABLE_BASE, ACTION_COUNT * 8),
                          "callbacks": (CALLBACK_TABLE_BASE, ACTION_COUNT * 4),
                          "params": (PARAMETER_TABLE_BASE, PLAYER_ACTION_COUNT * 8)}[name]
            self._tables[name] = self.read(base, size)
        return self._tables[name]

    def callback(self, row):
        return struct.unpack_from("<I", self.table("callbacks"), row * 4)[0]

    def action(self, row):
        """(class DTI pointer, flags, evaluator callback) for an action row."""
        return struct.unpack_from("<II", self.table("actions"), row * 8) + (self.callback(row),)

    def decompile(self, name):
        return self.tool("decompile_function", name_or_address=name, timeout_sec=self.timeout)["result"][0]

    def disasm(self, address, count, include_bytes=True):
        return self.tool("disassemble", address=address, count=count, include_bytes=include_bytes).get("listing", "")

    def xrefs(self, target):
        result = self.tool("list_xrefs", name_or_address=target).get("result", [])
        if result and result[0].get("error"):
            raise RuntimeError("xref lookup failed for %s: %s" % (target, result[0]["error"]))
        return result[0].get("cross_references", []) if result else []

    def fail(self, message):
        self.failures.append(message)
        print("FAIL:", message)


# ---- step kinds (first tuple element in a sweep's "steps") -----------------------------------

def step_note(s, text):
    print("\nNOTE:", text)


def step_rows(s, rows, anchors=None, params=False):
    """Print action rows; anchors = {row: expected evaluator}; params adds cPlParam flags/rate."""
    print("\n=== action rows (class-DTI flags evaluator%s) ===" % (" param-flags rate" if params else ""))
    for row in rows:
        class_ptr, flags, callback = s.action(row)
        extra = ""
        if params:
            extra = (" 0x%08x %g" % struct.unpack_from("<If", s.table("params"), row * 8)
                     if row < PLAYER_ACTION_COUNT else " out-of-range")
        print("%5d 0x%08x 0x%08x 0x%08x%s" % (row, class_ptr, flags, callback, extra))
        if anchors and row in anchors and callback != anchors[row]:
            s.fail("row %d evaluator 0x%08x != expected 0x%08x" % (row, callback, anchors[row]))


def step_groups(s, groups, show_rows=False):
    """groups = {callback: (label, [expected player rows])}; verifies the whole 705-row table."""
    print("\n=== callback groups (%d player slots @ 0x%08x) ===" % (PLAYER_ACTION_COUNT, CALLBACK_TABLE_BASE))
    for callback, (label, expected) in groups.items():
        actual = [row for row in range(PLAYER_ACTION_COUNT) if s.callback(row) == callback]
        print("0x%08x %s: %s" % (callback, label, actual))
        if actual != list(expected):
            s.fail("callback group changed for 0x%08x: %r" % (callback, actual))
        if show_rows:
            for row in actual:
                print("    row %3d class=0x%08x flags=0x%08x" % ((row,) + s.action(row)[:2]))


def step_decompile(s, targets):
    """targets = [(label, FUN_name or 0xaddress)]; prints signature + pseudocode."""
    for label, name in targets:
        print("\n=== %s (%s) ===" % (label, name))
        function = s.decompile(name)
        if function.get("error"):
            s.fail("decompile %s: %s" % (name, function["error"]))
            continue
        print("signature:", function.get("signature", ""))
        print(function.get("code", ""))


def step_needles(s, name, needles):
    """Assert literal substrings appear in a function's pseudocode (cheap regression anchor)."""
    code = s.decompile(name).get("code", "")
    for needle in needles:
        line = next((l.strip() for l in code.splitlines() if needle in l), None)
        print("needle %s %r: %s" % (name, needle, line or "MISSING"))
        if line is None:
            s.fail("needle %r not in %s" % (needle, name))


def step_search(s, queries, context=1):
    """Literal decompiler search; prints each hit line with +/- context lines."""
    for query in queries:
        found = s.tool("search_code", query=query, limit=100, offset=0,
                       search_mode="literal", include_full_code=True)
        results = found.get("results", [])
        print("\n=== literal search %r: total=%s returned=%d ===" % (query, found.get("literal_total"), len(results)))
        for match in results:
            lines = match.get("code", "").splitlines()
            print("-- %s --" % match.get("function_name", "<unnamed>"))
            for i, line in enumerate(lines):
                if query.lower() in line.lower():
                    print("\n".join(lines[max(0, i - context):i + context + 1]))


def step_xrefs(s, targets, show=12, resolve_callers=False):
    """targets = [(label, name)]; resolve_callers decompiles each caller to name its function."""
    for label, target in targets:
        refs = s.xrefs(target)
        print("\n=== xrefs %s %s: %d refs, types=%s ===" % (label, target, len(refs),
                                                         dict(Counter(r.get("type", "?") for r in refs))))
        for ref in refs[:show]:
            print("  %s <- 0x%s (%s)" % (ref.get("to_address", target), ref.get("from_address", "?"), ref.get("type", "?")))
        if len(refs) > show:
            print("  ... %d more" % (len(refs) - show))
        if resolve_callers:
            seen = set()
            for ref in refs:
                if ref.get("type") == "DATA":  # table slots, not callers
                    continue
                address = "0x" + ref.get("from_address", "").removeprefix("0x")
                item = s.decompile(address)
                if item.get("error"):
                    print("  NO FUNCTION BOUNDARY at %s: %s" % (address, item["error"]))
                elif item.get("name") not in seen:
                    seen.add(item.get("name"))
                    print("  CALLER at %s: %s %s" % (address, item.get("name", ""), item.get("signature", "")))


def step_disasm(s, targets):
    """targets = [(label, 0xaddress, instruction count)]; for code without a function boundary."""
    for label, address, count in targets:
        listing = s.disasm(address, count)
        first = listing.split(None, 1)[0] if listing.strip() else ""
        if not first or int(first, 16) != int(address, 16):
            # MCP skips undefined code and silently lists the next defined function instead.
            print("\nNOTE: MCP listing starts at %s, not %s (no code units); using objdump on raw bytes"
                  % (first or "nothing", address))
            listing = objdump(s.read(int(address, 16), count * 8), int(address, 16), count)
        print("\n=== raw %s (%s) ===" % (label, address))
        print(listing)
        if not listing:
            s.fail("empty disassembly at %s" % address)


def objdump(data, address, count):
    """Offline x86-32 disassembly of raw bytes (binutils objdump), first `count` instructions."""
    import subprocess
    import tempfile
    with tempfile.NamedTemporaryFile(suffix=".bin") as f:
        f.write(data)
        f.flush()
        out = subprocess.run(["objdump", "-D", "-b", "binary", "-mi386", "-Mintel",
                              "--adjust-vma=0x%x" % address, f.name],
                             capture_output=True, text=True, check=True).stdout
    lines = [l for l in out.splitlines() if l[:2] == "  " and ":\t" in l]
    return "\n".join(lines[:count])


def step_hex(s, label, address, size):
    """Print raw bytes as 96-char hex lines, ready to paste into a sweeps.py (\"bytes\", ...) step."""
    h = s.read(address, size).hex()
    print("\n=== hex %s @ 0x%08x (%d bytes) ===" % (label, address, size))
    print("\n".join('"%s"' % h[i:i + 96] for i in range(0, len(h), 96)))


def step_bytes(s, label, address, expected):
    actual = s.read(address, len(expected))
    print("\n=== bytes %s @ 0x%08x: %s ===" % (label, address, actual.hex(" ")))
    if actual != expected:
        s.fail("%s: expected %s" % (label, expected.hex(" ")))


def step_struct(s, label, address, fmt, per_row=None):
    """Read and unpack a static table; per_row chunks the values for printing."""
    values = struct.unpack(fmt, s.read(address, struct.calcsize(fmt)))
    if per_row:
        values = [values[i:i + per_row] for i in range(0, len(values), per_row)]
    print("\n=== %s @ 0x%08x (%s) ===" % (label, address, fmt))
    print(values)


def step_call(s, function, *args):
    """Escape hatch: function(sweep, *args) for one-off decoders (keep them in sweeps.py)."""
    function(s, *args)


def check_trace(s, trace):
    """Validate a sweep's GDB probes against the binary: each returns-site must follow a direct
    CALL rel32 to fn, each 'at' pc must disassemble."""
    print("\n=== trace probes (run_trace.sh) ===")
    for probe in trace["probes"]:
        if probe["kind"] == "returns":
            for site, label in probe["sites"].items():
                raw = s.read(site - 5, 5)
                target = (site + struct.unpack_from("<i", raw, 1)[0]) & 0xFFFFFFFF
                ok = raw[0] == 0xE8 and target == probe["fn"]
                print("%s return 0x%08x (%s): %s" % (probe["label"], site, label, "ok" if ok else raw.hex()))
                if not ok:
                    s.fail("trace site 0x%08x is not CALL 0x%08x" % (site, probe["fn"]))
        else:
            listing = s.disasm("0x%08x" % probe["pc"], 1)
            print("%s @ 0x%08x: %s" % (probe["label"], probe["pc"], listing.strip() or "EMPTY"))
            if not listing.strip():
                s.fail("trace pc 0x%08x does not disassemble" % probe["pc"])


STEPS = {name[5:]: fn for name, fn in globals().items() if name.startswith("step_")}
CHEAP = {"note", "rows", "groups", "needles", "bytes", "struct"}


def run(s, key, spec, cheap_only):
    print("\n" + "#" * 100 + "\n# sweep %s: %s\n" % (key, spec["title"]) + "#" * 100)
    for step in spec["steps"]:
        kind, args = step[0], step[1:]
        if cheap_only and kind not in CHEAP:
            continue
        STEPS[kind](s, *args)
    if "trace" in spec:
        check_trace(s, spec["trace"])


def main():
    from sweeps import SWEEPS
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("sweeps", nargs="*", help="sweep keys, or 'all'")
    parser.add_argument("--list", action="store_true", help="list sweep keys and exit")
    parser.add_argument("--groups-only", action="store_true",
                        help="only cheap checks (rows/groups/needles/bytes/tables), no decompiles")
    parser.add_argument("--rows", nargs="+", type=int, metavar="ROW", help="ad hoc: print action rows")
    parser.add_argument("--decompile", nargs="+", metavar="FN", help="ad hoc: FUN_x or 0xaddress")
    parser.add_argument("--disasm", nargs="+", metavar="ADDR[:N]", help="ad hoc: raw listing (default 40)")
    parser.add_argument("--hex", nargs="+", metavar="ADDR:SIZE",
                        help="ad hoc: raw bytes as hex lines for a sweeps.py bytes step")
    parser.add_argument("--xrefs", nargs="+", metavar="FN", help="ad hoc: references to FN/address")
    parser.add_argument("--url", default=configured_url())
    parser.add_argument("--binary", default="/BH6.exe", help="MCP project binary name")
    parser.add_argument("--timeout", type=int, default=60, help="per-request timeout (s)")
    args = parser.parse_args()
    adhoc = []
    if args.rows:
        adhoc.append(("rows", args.rows))
    if args.decompile:
        adhoc.append(("decompile", [(name, name) for name in args.decompile]))
    if args.disasm:
        adhoc.append(("disasm", [(a, a.split(":")[0], int(a.split(":")[1]) if ":" in a else 40)
                                 for a in args.disasm]))
    if args.hex:
        for a in args.hex:
            address, size = a.split(":")
            adhoc.append(("hex", a, int(address, 16), int(size, 0)))
    if args.xrefs:
        adhoc.append(("xrefs", [(name, name) for name in args.xrefs], 50, True))
    if adhoc:
        SWEEPS = dict(SWEEPS, adhoc={"title": "ad hoc exploration (not a sweep)", "steps": adhoc})
        args.sweeps = args.sweeps + ["adhoc"]
    if args.list or not args.sweeps:
        for key, spec in SWEEPS.items():
            print("%-8s %s" % (key, spec["title"]))
        return 0
    keys = list(SWEEPS) if args.sweeps == ["all"] else args.sweeps
    unknown = [k for k in keys if k not in SWEEPS]
    if unknown:
        parser.error("unknown sweep(s): %s (see --list)" % ", ".join(unknown))

    client = MCPClient(args.url, args.timeout)
    programs = client.call_tool("list_project_binaries", {})["programs"]
    if not any(p["name"] == args.binary for p in programs):
        raise RuntimeError("binary not found in project: " + args.binary)
    s = Sweep(client, args.binary, args.timeout)
    print("Read-only BH6 sweep via", args.url, args.binary)
    for key in keys:
        run(s, key, SWEEPS[key], args.groups_only)
    if s.failures:
        print("\n%d FAILURE(S):\n  " % len(s.failures) + "\n  ".join(s.failures), file=sys.stderr)
        return 1
    print("\nPASS (%s)" % ", ".join(keys))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (URLError, TimeoutError, RuntimeError, KeyError, IndexError, ValueError, struct.error) as error:
        print("ERROR:", error, file=sys.stderr)
        sys.exit(1)
