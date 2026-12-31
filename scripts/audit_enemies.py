#!/usr/bin/env python3
"""Audit RE6 stage enemies, weapon classifications, native BH6.exe mount tables, and asset status.

Usage:
    python3 scripts/audit_enemies.py --stage s1200
    python3 scripts/audit_enemies.py --stage s1202
    python3 scripts/audit_enemies.py --mount-table
"""
import argparse
import glob
import math
import os
import re
import struct
import subprocess
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))
from peek import BINARY, off2va, va2off  # noqa: E402

EM1000_MOUNT_TABLE_VA = 0x017497B0
EM1000_MOUNT_STRIDE = 0x60


def scan_bh6_weapon_classes(data: bytes) -> dict[int, str]:
    """Map native 0x701xx weapon DTI IDs to uWp12xx class names from BH6.exe static initializers."""
    hits: dict[int, str] = {}
    for m in re.finditer(rb"uWp12\d\d\x00", data):
        name = m.group(0)[:-1].decode("ascii")
        va = off2va(m.start())
        if not va:
            continue
        pat = struct.pack("<I", va)
        idx = data.find(pat)
        while idx >= 0:
            chunk = data[max(0, idx - 40) : idx + 8]
            for k in range(len(chunk) - 5):
                if chunk[k] == 0x68 and chunk[k + 4] == 0x07 and chunk[k + 3] == 0x01:
                    dti = struct.unpack_from("<I", chunk, k + 1)[0]
                    hits[dti >> 8] = name
            idx = data.find(pat, idx + 4)
    return hits


def read_em1000_mount_table(data: bytes) -> dict[int, tuple[tuple[float, float, float], tuple[float, float, float]]]:
    """Read uEm1000's native weapon mount table at 0x017497b0 (+0x3a74, FUN_0094dd70)."""
    table = {}
    for i in range(64):
        off = va2off(EM1000_MOUNT_TABLE_VA + i * EM1000_MOUNT_STRIDE)
        hi, lo = struct.unpack_from("<ii", data, off)
        if hi == -1:
            break
        wid = (hi << 16) | (lo & 0xFFFF)
        px, py, pz = struct.unpack_from("<3f", data, off + 0x10)
        rx, ry, rz = struct.unpack_from("<3f", data, off + 0x20)
        table[wid] = ((px, py, pz), (rx, ry, rz))
    return table


def inspect_weapon_assets(wp_class: str) -> tuple[bool, bool, str | None]:
    """Check (arc_exists, mod_extracted, bank1_lmt_rel) for a weapon class like uWp1206."""
    arc = ROOT.parent / "nativePC" / "arc" / "DX9" / f"{wp_class}.arc"
    ext_dir = ROOT / "extracted_assets" / wp_class
    mod_ok = bool(list(ext_dir.rglob("*.mod"))) if ext_dir.exists() else False
    lmt = None
    if ext_dir.exists():
        lmts = sorted(p for p in ext_dir.rglob("em1000_*.lmt"))
        if lmts:
            lmt = str(lmts[0].relative_to(ROOT / "extracted_assets"))
    return arc.exists(), mod_ok, lmt


def audit_stage(stage: str, wp_classes: dict[int, str], mounts: dict) -> None:
    probe = ROOT / "re6_archive" / "target" / "release" / "examples" / "probe_lotinfo"
    if not probe.exists():
        print(f"error: {probe} not built (run `cargo build --release --example probe_lotinfo`)", file=sys.stderr)
        sys.exit(1)

    lot_glob = str(ROOT / "extracted_assets" / f"{stage}Soft" / "soft" / "stage" / stage / f"{stage}_em*.lot")
    lots = sorted(glob.glob(lot_glob))
    if not lots:
        print(f"No *_em*.lot files found matching {lot_glob}")
        return

    class_counts: Counter[str] = Counter()
    class_wp_counts: Counter[tuple[str, int]] = Counter()
    per_lot: dict[str, Counter[tuple[str, int]]] = {}

    for p in lots:
        out = subprocess.check_output([str(probe), p], text=True)
        stem = os.path.basename(p)
        cur_cls = None
        has_wp = False
        for line in out.splitlines():
            m = re.match(r"== \d+ (\S+) (\S+)", line)
            if m:
                if cur_cls and not has_wp:
                    class_wp_counts[(cur_cls, 0)] += 1
                    per_lot.setdefault(stem, Counter())[(cur_cls, 0)] += 1
                cur_cls = m.group(2)
                class_counts[cur_cls] += 1
                has_wp = False
                continue
            m2 = re.search(r"mWeaponId:\s*(?:U32|Int)\((\d+)\)", line)
            if m2 and cur_cls:
                wid = int(m2.group(1))
                class_wp_counts[(cur_cls, wid)] += 1
                per_lot.setdefault(stem, Counter())[(cur_cls, wid)] += 1
                has_wp = True
        if cur_cls and not has_wp:
            class_wp_counts[(cur_cls, 0)] += 1
            per_lot.setdefault(stem, Counter())[(cur_cls, 0)] += 1

    print(f"=== Stage {stage} Enemy Audit ({len(lots)} .lot files) ===")
    print("\n1. Enemy Families:")
    for cls, cnt in class_counts.most_common():
        arc_ok = (ROOT.parent / "nativePC" / "arc" / "DX9" / f"{cls}.arc").exists()
        ext_ok = (ROOT / "extracted_assets" / cls).exists()
        print(f"   {cls:12s} spawns={cnt:3d}  arc={'YES' if arc_ok else 'NO '}  extracted={'YES' if ext_ok else 'NO '}")

    print("\n2. Weapon Loadouts & Native Mounts (0x017497b0):")
    for (cls, wid), cnt in sorted(class_wp_counts.items(), key=lambda x: -x[1]):
        if wid == 0:
            print(f"   {cls:10s} (no mWeaponId)          count={cnt:3d}")
            continue
        if wid == 0x70100:
            print(f"   {cls:10s} 0x{wid:05x} Unarmed          count={cnt:3d}  pos=(  0.0,  0.0,  0.0) rot=(0,0,0)")
            continue
        wp_cls = wp_classes.get(wid, "UNKNOWN")
        arc_ok, mod_ok, lmt = inspect_weapon_assets(wp_cls) if wp_cls != "UNKNOWN" else (False, False, None)
        mt = mounts.get(wid)
        mt_str = (
            f"pos=({mt[0][0]:5.1f},{mt[0][1]:5.1f},{mt[0][2]:5.1f}) "
            f"deg=({math.degrees(mt[1][0]):4.0f},{math.degrees(mt[1][1]):4.0f},{math.degrees(mt[1][2]):4.0f})"
            if mt
            else "NOT IN 0x017497b0"
        )
        print(
            f"   {cls:10s} 0x{wid:05x} {wp_cls:8s} count={cnt:3d}  "
            f"arc={'Y' if arc_ok else 'N'} mod={'Y' if mod_ok else 'N'}  "
            f"lmt={lmt or '-':44s}  {mt_str}"
        )


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--stage", default="s1200", help="Stage ID (e.g. s1200, s1201, s1202)")
    ap.add_argument("--mount-table", action="store_true", help="Dump full BH6.exe 0x017497b0 uEm1000 mount table")
    args = ap.parse_args()

    data = BINARY.read_bytes()
    wp_classes = scan_bh6_weapon_classes(data)
    mounts = read_em1000_mount_table(data)

    if args.mount_table:
        print(f"=== uEm1000 Native Weapon Mount Table @ 0x{EM1000_MOUNT_TABLE_VA:08x} ===")
        for wid, (pos, rot) in mounts.items():
            wp_cls = wp_classes.get(wid, "Unarmed" if wid in (0x70100, 0x70101) else "Other")
            print(
                f"  0x{wid:05x} ({wp_cls:8s})  "
                f"pos=({pos[0]:7.3f}, {pos[1]:7.3f}, {pos[2]:7.3f})  "
                f"rot_rad=({rot[0]:6.3f}, {rot[1]:6.3f}, {rot[2]:6.3f})  "
                f"rot_deg=({math.degrees(rot[0]):5.1f}, {math.degrees(rot[1]):5.1f}, {math.degrees(rot[2]):5.1f})"
            )
        print()

    audit_stage(args.stage, wp_classes, mounts)


if __name__ == "__main__":
    main()
