#!/usr/bin/env python3
"""Decode the weapon-swap trace into the motion sequence the weapon-change action plays.

    python3 scripts/swap_trace.py traces/re6-trace-weapon-swap-*.jsonl             # full timeline
    python3 scripts/swap_trace.py traces/....jsonl --check                         # sanity asserts
    python3 scripts/swap_trace.py traces/....jsonl --probe "swap play_motion"      # one probe only

Action 38 (pl_act_weapon_change) requests motion ids shaped (LMT slot << 8) | clip
(docs/ANIMATION_FORMAT.md §7.6). FUN_00a57490 playMotion then runs the id through FUN_00a459d0,
which retries every slot-0/1 id as its slot-2/3 twin whenever that twin exists, and only afterwards
strips the slot down to the clip byte — so a logged slot 0/1 id whose clip exists in a slot-2/3 bank
actually plays from that bank. The trace hooks the playMotion entry ([esp+4] layer, [esp+8] id,
[esp+0xc] blend, [esp+0x10] start frame, [esp+0x14] speed), the paired-body call and a per-frame
changes hook.
"""
import json
import sys

GAP_NS = 1_000_000_000  # a >1 s pause starts a new swap episode


def sc(motion):
    """'slot s clip c' for a slot-encoded motion id."""
    motion = as_int(motion)
    if motion is None:
        return "?"
    if motion == 0xFFFF:
        return "clear layer"  # playMotion id 0xffff -> FUN_0062f120 (fade the layer out)
    return "slot %x clip %3d" % ((motion >> 8) & 0xF, motion & 0xFF)


def load(path, only=None):
    out = []
    for line in open(path):
        line = line.strip()
        if not line or '"probe"' not in line:
            continue
        rec = json.loads(line)
        if rec.get("kind") == "repeat_count":
            continue
        if only and rec.get("probe") != only:
            continue
        out.append(rec)
    for rec in out:  # x32 fields arrive as "0x00000007" strings
        for key in ("motion", "motion_634", "layer"):
            rec[key] = as_int(rec.get(key))
    return out


def fnum(value, fmt="%g"):
    if value is None:
        return "?"
    try:
        return fmt % value
    except TypeError:  # x32 fields come back as "0x00000000" strings
        return str(value)


def fnum(value, fmt="%g"):
    if value is None:
        return "?"
    try:
        return fmt % value
    except TypeError:  # x32 fields come back as "0x00000000" strings
        return str(value)


def as_int(value):
    return int(value, 16) if isinstance(value, str) else value


def show(rec):
    probe, t, act = rec["probe"], rec["timestamp_ns"] / 1e9, rec.get("action_f58")
    if probe == "swap play_motion":
        print("%9.3f  act %-3s layer %-2s  motion %5s (%s)  blend %s start %s speed %s"
              % (t, act, fnum(rec.get("layer"), "%s"), fnum(rec.get("motion"), "%d"), sc(rec.get("motion")),
                 fnum(rec.get("blend_frames"), "%.1f"), fnum(rec.get("start_frame"), "%.1f"),
                 fnum(rec.get("speed"), "%.2f")))
    elif probe == "swap resolved":
        motion = rec.get("resolved_motion")
        slot = (motion >> 8) & 0xF if motion is not None else None
        note = " [fallback bank]" if slot in (8, 9) else (" [promoted]" if slot in (2, 3) else "")
        print("%9.3f  act %-3s resolved     %5s (%s)%s"
              % (t, act, fnum(motion, "%d"), sc(motion), note))
    elif probe == "swap paired_body_motion":
        print("%9.3f  act %-3s paired body motion %5s%s  blend %s"
              % (t, act, fnum(rec.get("motion"), "%d"),
                 " (clear)" if rec.get("motion") == 0 else " (%s)" % sc(rec.get("motion")),
                 fnum(rec.get("blend"), "%.1f")))
    else:  # swap frame
        print("%9.3f  act %-3s weapon %s  motion_634 %s%s"
              % (t, act, rec.get("weapon"), rec.get("motion_634"),
                 " (%s)" % sc(rec.get("motion_634")) if act in (38, 39, 44) else ""))


def main():
    path = sys.argv[1]
    only = sys.argv[sys.argv.index("--probe") + 1] if "--probe" in sys.argv else None
    recs = load(path, only)
    if not recs:
        sys.exit("no swap records in %s -- did the sweep run, and did you actually change weapons "
                 "while action 38 was active?" % path)

    recs.sort(key=lambda r: r["timestamp_ns"])
    prev = None
    for rec in recs:
        if prev is not None and rec["timestamp_ns"] - prev["timestamp_ns"] > GAP_NS:
            print("%9.3f  ---- idle ----" % (rec["timestamp_ns"] / 1e9))
        show(rec)
        prev = rec

    motions = [r for r in recs if r["probe"] == "swap play_motion"]
    print("\n=== distinct playMotion requests under action 38/39/44 ===")
    seen = {}
    for r in motions:
        key = (r.get("action_f58"), as_int(r.get("motion")))
        seen[key] = seen.get(key, 0) + 1
    for (act, motion), n in sorted(seen.items(), key=lambda kv: (kv[0][0], kv[0][1] or 0)):
        print("  act %-3s motion %5d (%s)  x%d" % (act, motion, sc(motion), n))

    resolved = [r for r in recs if r["probe"] == "swap resolved"]
    if resolved:
        print("\n=== resolved ids (what actually loaded; slot 8/9 = fallback bank) ===")
        seen = {}
        for r in resolved:
            seen[r.get("resolved_motion")] = seen.get(r.get("resolved_motion"), 0) + 1
        for motion, n in sorted(seen.items(), key=lambda kv: kv[0] or 0):
            print("  motion %5s (%s)  x%d" % (motion, sc(motion), n))

    if "--check" in sys.argv:
        actions = {r.get("action_f58") for r in motions}
        assert 38 in actions or 44 in actions, "no action-38/44 motion plays: %s" % sorted(actions)
        real = [r for r in motions if r.get("motion") != 0xFFFF]
        assert real, "only layer clears were logged -- the swap never played a clip"
        assert all(0 <= r["motion"] < 0x1000 for r in real), "motion id out of range"
        promoted = sum(1 for r in real if ((r["motion"] >> 8) & 0xF) in (0, 1))
        print("\nslot 0/1 requests (promoted to slot 2/3 by FUN_00a459d0): %d of %d" % (promoted, len(real)))
        print("check ok")


if __name__ == "__main__":
    main()
