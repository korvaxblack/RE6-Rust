#!/usr/bin/env python3
"""Fast BH6.exe peek tool: raw PE scans (no Ghidra needed) + PyGhidra MCP decompile/disasm.

    python3 scripts/peek.py str <substr>        search ASCII strings -> VA
    python3 scripts/peek.py ptr <va>            find 32-bit pointer values -> ref VAs
    python3 scripts/peek.py bytes <hex>         raw byte pattern -> VAs
    python3 scripts/peek.py read <va> [n]       hex+ascii dump from the raw exe
    python3 scripts/peek.py off <va> / va <off> PE RVA <-> file offset
    python3 scripts/peek.py xref <va>           MCP xrefs (falls back to raw pointer scan)
    python3 scripts/peek.py decompile <fn>      MCP decompile (fn name or 0x...)
    python3 scripts/peek.py disasm <va> [n]     MCP disassemble

Raw commands are instant and need no server; MCP commands use the running
pyghidra-mcp at scripts/start-pyghidra-mcp.sh (read_bytes max 8192, search_code hangs).
"""
import os
import struct
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BINARY = Path(os.environ.get("BH6_EXE", ROOT.parent / "BH6.exe"))
MCP_BINARY = os.environ.get("BH6_MCP_BIN", "/BH6.exe")


def sections():
    data = BINARY.read_bytes()
    pe = struct.unpack_from("<I", data, 0x3C)[0]
    nsec = struct.unpack_from("<H", data, pe + 6)[0]
    opt_size = struct.unpack_from("<H", data, pe + 20)[0]
    opt = pe + 24
    image_base = struct.unpack_from("<I", data, opt + 28)[0]
    out = []
    for i in range(nsec):
        s = opt + opt_size + i * 40
        name = data[s:s + 8].rstrip(b"\0").decode("ascii", "replace")
        vsize, va, rawsize, raw = struct.unpack_from("<IIII", data, s + 8)
        out.append((name, image_base + va, vsize, rawsize, raw))
    return data, image_base, out


def va2off(va):
    _, _, secs = sections()
    for _, sva, vsize, rawsize, raw in secs:
        if sva <= va < sva + max(vsize, rawsize):
            return va - sva + raw
    raise SystemExit("VA 0x%08x not in any section" % va)


def off2va(off):
    _, _, secs = sections()
    for _, sva, vsize, rawsize, raw in secs:
        if raw <= off < raw + rawsize:
            return sva + off - raw
    return None


def printable(chunk):
    return all(32 <= b < 127 or b in (9, 10, 13) for b in chunk)


def cmd_str(substr, max_hits=60):
    data, _, secs = sections()
    needle = substr.encode()
    hits = 0
    for _, sva, _, rawsize, raw in secs:
        blob = data[raw:raw + rawsize]
        start = 0
        while True:
            i = blob.find(needle, start)
            if i < 0:
                break
            lo, hi = i, i + len(needle)
            while lo > 0 and printable(blob[lo - 1:lo]) and blob[lo - 1] >= 32:
                lo -= 1
            while hi < len(blob) and printable(blob[hi:hi + 1]) and blob[hi] >= 32:
                hi += 1
            if hi - lo >= 4:
                text = blob[lo:hi].decode("ascii", "replace")
                if len(text) < 200:
                    print("0x%08x  %s" % (sva + lo, text))
                    hits += 1
                    if hits >= max_hits:
                        return
            start = max(i + 1, hi)


def cmd_ptr(va, word=4, max_hits=40):
    data, _, _ = sections()
    pat = struct.pack("<I", va)
    hits = 0
    start = 0
    while hits < max_hits:
        i = data.find(pat, start)
        if i < 0:
            break
        ref = off2va(i)
        if ref is not None:
            print("0x%08x" % ref)
            hits += 1
        start = i + 1
    if hits >= max_hits:
        print("... capped at %d" % max_hits)


def cmd_bytes(hexpat, max_hits=40):
    data, _, _ = sections()
    pat = bytes.fromhex(hexpat.replace(" ", ""))
    start, hits = 0, 0
    while hits < max_hits:
        i = data.find(pat, start)
        if i < 0:
            break
        ref = off2va(i)
        if ref is not None:
            print("0x%08x" % ref)
            hits += 1
        start = i + 1


def cmd_read(va, n=64):
    data, _, _ = sections()
    off = va2off(va)
    chunk = data[off:off + n]
    for r in range(0, len(chunk), 16):
        row = chunk[r:r + 16]
        hx = " ".join("%02x" % b for b in row)
        asc = "".join(chr(b) if 32 <= b < 127 else "." for b in row)
        print("0x%08x  %-47s  %s" % (va + r, hx, asc))


def mcp_sweep():
    sys.path.insert(0, str(Path(__file__).resolve().parent))
    from re6_sweep import MCPClient, Sweep, configured_url
    return Sweep(MCPClient(configured_url()), MCP_BINARY, 60)


def cmd_xref(va):
    try:
        refs = mcp_sweep().xrefs("0x%x" % va)
        for r in refs:
            print(r)
        if refs:
            return
    except Exception as e:
        print("MCP xrefs unavailable (%s); raw pointer scan:" % e, file=sys.stderr)
    cmd_ptr(va)


def cmd_decompile(fn):
    res = mcp_sweep().decompile(fn)
    print(res.get("code", res) if isinstance(res, dict) else res)


def cmd_disasm(va, count=40):
    print(mcp_sweep().disasm("0x%x" % va, count))


def main(argv):
    if len(argv) < 3:
        print(__doc__)
        return 1
    cmd, a = argv[1], argv[2]
    if cmd == "str":
        cmd_str(a)
    elif cmd == "ptr":
        cmd_ptr(int(a, 0))
    elif cmd == "bytes":
        cmd_bytes(a)
    elif cmd == "read":
        cmd_read(int(a, 0), int(argv[3], 0) if len(argv) > 3 else 64)
    elif cmd == "off":
        print("0x%08x" % va2off(int(a, 0)))
    elif cmd == "va":
        va = off2va(int(a, 0))
        print("0x%08x" % va if va is not None else "not mapped")
    elif cmd == "xref":
        cmd_xref(int(a, 0))
    elif cmd == "decompile":
        cmd_decompile(a)
    elif cmd == "disasm":
        cmd_disasm(int(a, 0), int(argv[3]) if len(argv) > 3 else 40)
    else:
        print(__doc__)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
