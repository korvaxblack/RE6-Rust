#!/usr/bin/env python3
"""Decode the weapon mount-table dump that the weapon-grip sweep writes into the trace.

    python3 scripts/mount_table.py traces/re6-trace-weapon-grip-*.jsonl            # all populated rows
    python3 scripts/mount_table.py traces/....jsonl --row 18                        # one row
    python3 scripts/mount_table.py traces/....jsonl --check                         # verify known values

Row layout (FUN_00ccab90): position +0x60 R-male, +0x70 L-male, +0x80 R-female, +0x90 L-female;
those same four as Euler degrees at +0xa0/+0xb0/+0xc0/+0xd0. Row = 0x180d0b0 + idx*400, idx = kind & 0xff.
"""
import json
import struct
import sys

BASE, STRIDE, ROWS = 0x180D0B0, 400, 0x30
COLS = ("R-male", "L-male", "R-fem", "L-fem")
# Values already confirmed by the 2026-10-26 Helena trace / docs/WEAPONS.md:194-195.
KNOWN = {(-19.7, -2.2, 8.25): "GL female", (-12.587, -1.72, 5.512): "handgun female",
         (-27.69, -1.73, 5.36): "Hydra female", (-13.968, -2.332, 6.857): "handgun male",
         (-30.85, -2.072, 5.91): "Hydra male"}


def load(path):
    for line in open(path):
        if '"dump"' not in line:
            continue
        rec = json.loads(line)
        if rec.get("kind") == "dump":
            return bytes.fromhex(rec["hex"]), rec
    sys.exit("no dump record in %s (was the sweep run with the `dump` step?)" % path)


def rows(data):
    for idx in range(ROWS):
        off = idx * STRIDE
        if off + 0xE0 > len(data):
            return
        pos = [struct.unpack_from("<3f", data, off + 0x60 + 0x10 * c) for c in range(4)]
        ang = [struct.unpack_from("<3f", data, off + 0xA0 + 0x10 * c) for c in range(4)]
        if any(any(v) for v in pos + ang):
            yield idx, pos, ang


def main():
    path = sys.argv[1]
    only = int(sys.argv[sys.argv.index("--row") + 1]) if "--row" in sys.argv else None
    data, rec = load(path)
    if rec["address"] != "0x%08x" % BASE:
        print("note: dump base %s, expected 0x%08x -- dumping the wrong address?" % (rec["address"], BASE))
    if "--check" in sys.argv:
        found = {KNOWN[tuple(round(v, 3) for v in p)] for _, pos, _ in rows(data) for p in pos
                 if tuple(round(v, 3) for v in p) in KNOWN}
        want = {"GL female", "handgun female", "Hydra female"}
        print("matched known mounts: %s" % (", ".join(sorted(found)) or "none"))
        assert want <= found, "missing %s -- table empty or dump taken too early" % sorted(want - found)
        return
    for idx, pos, ang in rows(data):
        if only is not None and idx != only:
            continue
        print("row %2d (0x%02x) @0x%08x" % (idx, idx, BASE + idx * STRIDE))
        for c, name in enumerate(COLS):
            hit = KNOWN.get(tuple(round(v, 3) for v in pos[c]))
            print("  +0x%02x %-7s pos (%8.3f,%8.3f,%8.3f)  ang (%7.2f,%7.2f,%7.2f)%s"
                  % (0x60 + 0x10 * c, name, pos[c][0], pos[c][1], pos[c][2],
                     ang[c][0], ang[c][1], ang[c][2], "  <- " + hit if hit else ""))


if __name__ == "__main__":
    main()
