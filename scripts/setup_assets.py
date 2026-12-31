#!/usr/bin/env python3
"""One-command asset setup for RE6-Rust (uses your own legally owned Resident Evil 6 PC install).

Unpacks the exact MT Framework `.arc` archives needed to run the playable Bevy viewer (`play.rs`)
and asset-backed unit tests into `extracted_assets/` (gitignored), using the repo's stdlib-only
`tools/python/unpack_arc.py` and `tools/python/re6_type_map.cfg`.

Examples:
    # Default: repo sits inside your Resident Evil 6 install folder (`../nativePC/arc/DX9`)
    python3 scripts/setup_assets.py

    # Point at an RE6 Steam install located elsewhere
    python3 scripts/setup_assets.py --game-dir "/path/to/Resident Evil 6"

    # Unpack all supported stages (s1200, s1201, s1202, s0101)
    python3 scripts/setup_assets.py --profile full

    # Verify all required archives exist without unpacking
    python3 scripts/setup_assets.py --dry-run
"""

from __future__ import annotations

import argparse
import os
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(REPO_ROOT / "tools" / "python"))
import unpack_arc  # noqa: E402

# Archive groups matching the current playable state (keep updated as new stages/enemies/characters land).
CORE_ARCS = [
    "Core", "Custom", "Game", "Game_eng", "Merce", "MerceUI", "Merce_eng",
    "Msg_eng", "PlayerBase", "Stp", "coreEff",
    "Gadget00", "Gadget01", "Gadget02", "Gadget03",
]

PLAYER_ARCS = [
    # Leon (pl00)
    "uPl00AcHeadLeonAsia", "uPl00AcHeadLeonUsa",
    "uPl00HandLeftLeonAsia", "uPl00HandLeftLeonUsa",
    "uPl00HandRightLeonAsia", "uPl00HandRightLeonUsa",
    "uPl00HeadLeonAsia", "uPl00HeadLeonDebugId",
    "uPl00HeadLeonOmake00", "uPl00HeadLeonOmake01", "uPl00HeadLeonOmake02", "uPl00HeadLeonUsa",
    "uPl00LeonAsia", "uPl00LeonDebugId",
    "uPl00LeonOmake00", "uPl00LeonOmake01", "uPl00LeonOmake02", "uPl00LeonUsa",
    "uPlTex0000_0", "uPlTex0000_1", "uPlTex0000_2", "uPlTex0010_0",
    # Helena (pl01)
    "uPl01AcHeadHelenaAsia", "uPl01AcHeadHelenaUsa",
    "uPl01HandLeftHelenaAsia", "uPl01HandLeftHelenaUsa",
    "uPl01HandRightHelenaAsia", "uPl01HandRightHelenaUsa",
    "uPl01HeadHelenaAsia", "uPl01HeadHelenaDebugId",
    "uPl01HeadHelenaOmake00", "uPl01HeadHelenaOmake01", "uPl01HeadHelenaOmake02", "uPl01HeadHelenaUsa",
    "uPl01HelenaAsia", "uPl01HelenaDebola", "uPl01HelenaDebugId",
    "uPl01HelenaOmake00", "uPl01HelenaOmake01", "uPl01HelenaOmake02", "uPl01HelenaUsa",
    "uPlTex0100_0", "uPlTex0100_1", "uPlTex0100_2", "uPlTex0110_0",
]

WEAPON_AND_ITEM_ARCS = [
    # Player weapons & throwables
    "uWp0000", "uWp1010", "uWp1011", "uWp1012",
    "uWp1020", "uWp1021", "uWp1022", "uWp1030", "uWp1031", "uWp1080",
    "uWp1090", "uWp1091", "uWp1092", "uWp1093", "uWp1094", "uWp1095", "uWp1096", "uWp1097",
    "uWp1173",
    # uEm1000 J'avo weapons & Bank 1 motion sets
    "uWp1200", "uWp1201", "uWp1202", "uWp1204", "uWp1205", "uWp1206",
    "uWp1208", "uWp1210", "uWp1212", "uWp1215",
    # Pickups & consumables
    "uIt0200", "uIt0201", "uIt0202", "uIt0203", "uIt0204", "uIt0205", "uIt0206",
    "uIt0207", "uIt0208", "uIt0209", "uIt0210", "uIt0211", "uIt0212", "uIt0213",
    "uIt0300", "uIt0301",
    "uIt0400", "uIt0401", "uIt0402", "uIt0403", "uIt0404", "uIt0405",
    "uIt0406", "uIt0407", "uIt0408", "uIt0409", "uIt0410", "uIt0411",
]

ENEMY_ARCS = [
    "uEm1000", "uEm1000Base",
]

PROP_ARCS = [
    "uSm1001", "uSm1002", "uSm1007", "uSm1009", "uSm1010", "uSm1011",
    "uSm1015", "uSm1016", "uSm1019", "uSm1069", "uSm1078", "uSm1085",
    "uSm1102", "uSm1127", "uSm1128", "uSm1150", "uSm1335", "uSm1431",
    "uSm1562", "uSm1623", "uSm1625", "uSm1710", "uSm5923", "uSm5924", "uSm9000",
]

STAGE_ARCS = {
    "s1200": ["s1200", "s1200Etc", "s1200Scr", "s1200Soft"],
    "s1201": ["s1201", "s1201Etc", "s1201Scr", "s1201Soft"],
    "s1202": ["s1202", "s1202Etc", "s1202Scr", "s1202Soft"],
    "s0101": ["s0101", "s0101Scr", "s0101Soft"],
}


def resolve_arc(game_dir: Path, name: str) -> Path | None:
    candidates = [
        game_dir / "nativePC" / "arc" / "DX9" / f"{name}.arc",
        game_dir / "nativePC" / "arc" / f"{name}.arc",
    ]
    for c in candidates:
        if c.is_file():
            return c
    return None


def main() -> int:
    ap = argparse.ArgumentParser(description="Unpack RE6 PC .arc archives into extracted_assets/ for RE6-Rust.")
    ap.add_argument(
        "--game-dir",
        type=Path,
        default=REPO_ROOT.parent,
        help="Path to your Resident Evil 6 PC install directory (containing nativePC/). Default: parent dir.",
    )
    ap.add_argument(
        "--out-dir",
        type=Path,
        default=REPO_ROOT / "extracted_assets",
        help="Destination directory for unpacked archives. Default: ./extracted_assets",
    )
    ap.add_argument(
        "--profile",
        choices=["s1200", "full"],
        default="s1200",
        help="s1200 (default, Rail Yard Mercenaries MVP) or full (adds s1201, s1202, s0101).",
    )
    ap.add_argument("--force", action="store_true", help="Re-unpack archives even if output folder already exists.")
    ap.add_argument("--dry-run", action="store_true", help="Check archive presence without unpacking.")
    args = ap.parse_args()

    game_dir = args.game_dir.resolve()
    arc_root = game_dir / "nativePC" / "arc" / "DX9"
    if not arc_root.is_dir():
        print(f"ERROR: Could not find {arc_root}", file=sys.stderr)
        print("Pass --game-dir \"/path/to/Resident Evil 6\" pointing to your legal PC install.", file=sys.stderr)
        return 1

    wanted = list(CORE_ARCS) + list(PLAYER_ARCS) + list(WEAPON_AND_ITEM_ARCS) + list(ENEMY_ARCS) + list(PROP_ARCS)
    stages = ["s1200"] if args.profile == "s1200" else ["s1200", "s1201", "s1202", "s0101"]
    for st in stages:
        wanted.extend(STAGE_ARCS[st])

    type_cfg = REPO_ROOT / "tools" / "python" / "re6_type_map.cfg"
    type_map = unpack_arc.load_type_map(str(type_cfg))
    unknown: dict[int, int] = {}

    unpacked = 0
    skipped = 0
    missing: list[str] = []

    for name in wanted:
        src = resolve_arc(game_dir, name)
        if src is None:
            missing.append(name)
            continue
        dst = args.out_dir / name
        if dst.is_dir() and not args.force:
            skipped += 1
            continue
        if args.dry_run:
            unpacked += 1
            continue
        _, count, written = unpack_arc.unpack(str(src), str(dst), type_map, unknown)
        unpacked += 1
        print(f"OK   {name:28s} ({written}/{count} entries)")

    mode = "DRY-RUN" if args.dry_run else "DONE"
    print(f"\n[{mode}] profile={args.profile} total={len(wanted)} unpacked={unpacked} skipped={skipped} missing={len(missing)}")
    if missing:
        print(f"Missing ({len(missing)}): {', '.join(missing)}", file=sys.stderr)

    sound_dir = game_dir / "nativePC" / "sound" / "se"
    if not sound_dir.is_dir():
        print(f"Note: {sound_dir} not found; audio will run silent.")
    elif game_dir != REPO_ROOT.parent:
        print(
            "Note: For in-game audio, place this repo inside your Resident Evil 6 folder "
            f"(or symlink {REPO_ROOT.parent / 'nativePC'} -> {game_dir / 'nativePC'})."
        )

    if not args.dry_run and not missing:
        print("\nNext steps:")
        print("  cd re6_archive")
        print("  cargo test --lib && cargo test --example play")
        print("  cargo run --release --example play -- s1200")
    return 1 if missing else 0


if __name__ == "__main__":
    raise SystemExit(main())
