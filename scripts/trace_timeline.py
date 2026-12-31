#!/usr/bin/env python3
"""Merge a run_trace.sh log with its gamepad log into one time-ordered timeline.

    scripts/trace_timeline.py TRACE.jsonl [PAD.jsonl]     (PAD default: TRACE minus .jsonl + .pad.jsonl)
Prints "  t(s)  PAD/GAME  ..." lines, t relative to trace_started. Action names come from
ACTION_TABLE.md. Game timestamps are taken when GDB handles the breakpoint, so they can lag the
pad's kernel timestamps by a few ms (more while the game stutters); read order, not exact gaps.
"""
import json, math, os, re, sys

here = os.path.dirname(os.path.abspath(__file__))
names = {}
try:
    for line in open(os.path.join(here, "..", "docs", "ACTION_TABLE.md")):
        m = re.match(r"\|\s*(\d+)\s*\|\s*(\w+)\s*\|", line)
        if m:
            names.setdefault(int(m.group(1)), m.group(2))
except OSError:
    pass


def act(n):
    return "%s %s" % (n, names.get(n, "?")) if isinstance(n, int) else str(n)


def load(path):
    try:
        return [json.loads(l) for l in open(path) if l.strip()]
    except OSError:
        return []


def yaw(r):
    """Yaw in degrees from the logged player quaternion +0x60..+0x6c (x,y,z,w; owner/layout verified
    statically: FUN_00fa64d0 reader, FUN_00fa7f00/FUN_00fa5880 writer). 2*atan2(qy,qw) assumes an upright
    (pure-Y) rotation. cam_yaw (+0x4e9c, degrees) is appended when logged."""
    cam = " cam=%7.1f" % r["cam_yaw"] if isinstance(r.get("cam_yaw"), (int, float)) else ""
    return _yaw(r) + cam


def _yaw(r):
    try:
        return " yaw=%7.1f pos=(%.0f,%.0f,%.0f)" % (math.degrees(2 * math.atan2(r["q_y"], r["q_w"])),
                                                   r.get("pos_x", 0), r.get("pos_y", 0), r.get("pos_z", 0)) \
            if "pos_x" in r else " yaw=%7.1f" % math.degrees(2 * math.atan2(r["q_y"], r["q_w"]))
    except (KeyError, TypeError):
        return ""


def cam_t(r):
    """Raw translation row of the vt+0x48 camera matrix (row-major, D3D row-vector layout assumed)."""
    try:
        return "(%.0f,%.0f,%.0f)" % (r["m30"], r["m31"], r["m32"])
    except (KeyError, TypeError):
        return "?"


def cam_eye(r):
    """Eye position if the matrix is a view matrix [R|t]: eye = -t * R^T (pure rotation assumed)."""
    try:
        m = [[r["m%d%d" % (i, j)] for j in range(4)] for i in range(4)]
        return "(%.0f,%.0f,%.0f)" % tuple(-sum(m[3][j] * m[i][j] for j in range(3)) for i in range(3))
    except (KeyError, TypeError):
        return "?"


def fmt(r):
    k = r.get("kind")
    if k == "pad":
        e = r["event"]
        if e in ("press", "release"):
            return "PAD   %-7s %s" % (e, r["button"])
        if e == "stick":
            return "PAD   %s-stick %s" % (r["stick"], r["dir"])
        if e == "axis":
            return "PAD   %s-stick axis x=%+.3f y=%+.3f" % (r["stick"], r["x"], r["y"])
        if e == "trigger":
            return "PAD   %-7s %s" % (r["state"], r["trigger"])
        return "PAD   d-pad %s" % r["dir"]
    if k == "at" and "look_dt" in r:
        return "GAME  look FUN_00615c40 dt=%.4f elev=%.4f yaw=%.4f aim=%s" % (
            r["look_dt"] or 0, r["elev_in"] or 0, r["yaw_in"] or 0, r["aim_mode"])
    if k == "at" and "smoother_vt" in r:
        return "GAME  smoother %s dt=%.3f r=%.3f in_eye=(%.0f,%.0f,%.0f)" % (
            r["smoother_vt"], r["smooth_dt_arg"] or 0, r["r_240"] or 0,
            r["in_eyex"] or 0, r["in_eyey"] or 0, r["in_eyez"] or 0)
    if k == "at" and "requested_action" in r:
        return "GAME  request %-34s <- %-34s caller=%s" % (act(r["requested_action"]), act(r["action_f58"]), r["caller"]) + yaw(r)
    if k == "at" and "frame_started" in r:
        return "GAME  action21 frame stick4e98=%.1f%s" % (r["stick_4e98"] or 0, yaw(r))
    if k == "at" and "m30" in r:
        return "GAME  slide frame %-28s motion=%s f=%.1f/%.1f blend=%.2f dt=%.4f stick=%.1f%s cam_t=%s eye=%s ctrl=%s" % (
            act(r.get("action_f58")), "0x%04x" % r["motion_634"] if r.get("motion_634") is not None else "?",
            r.get("frame_3fc") or 0, r.get("end_404") or 0, r.get("blend_3f4") or 0, r.get("dt") or 0,
            r.get("stick_4e98") or 0, yaw(r), cam_t(r), cam_eye(r), r.get("cam_ctrl_vt"))
    if k == "at" and "sector" in r:
        return "GAME  req[21] WRITE (in %s) buttons24=%s buttons20=%s stick=%.1f mag=%.2f sector=%s%s%s" % (
            act(r.get("action_f58")), r["buttons_24"], r["buttons_20"], r["stick_angle"] or 0,
            r["stick_mag"] or 0, r["sector"],
            " rel=%.1f" % r["stick_rel_body"] if isinstance(r.get("stick_rel_body"), (int, float)) else "", yaw(r))
    if k == "at" and "slide_flags" in r:
        return "GAME  slide entry FUN_00a5ae90 caller=%s flags=%s (act %s)" % (r["caller"], r["slide_flags"], act(r.get("action_f58")))
    if k in ("at", "returns"):
        return "GAME  %s %s @%s act=%s" % (k, r.get("probe"), r.get("site"), act(r.get("action_f58")))
    if k == "repeat_count":
        return "GAME  (repeat x%s) %s" % (r.get("count"), r.get("probe"))
    return "%-5s %s" % (k, {a: b for a, b in r.items() if a not in ("kind", "timestamp_ns", "probes")})


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    trace = sys.argv[1]
    pad = sys.argv[2] if len(sys.argv) > 2 else trace[:-len(".jsonl")] + ".pad.jsonl"
    # Raw stick "axis" events are dense (every 0.02 of travel); PAD_AXES=1 keeps them in the timeline.
    axes = os.environ.get("PAD_AXES") == "1"
    recs = [r for r in load(trace) + load(pad)
            if "timestamp_ns" in r and (axes or r.get("event") != "axis")]
    if not recs:
        sys.exit("no records in %s" % trace)
    recs.sort(key=lambda r: r["timestamp_ns"])
    t0 = next((r["timestamp_ns"] for r in recs if r.get("kind") == "trace_started"), recs[0]["timestamp_ns"])
    if not any(r.get("kind") == "pad_started" for r in recs):
        print("(no pad log: %s)" % pad)
    for r in recs:
        print("%8.3f  %s" % ((r["timestamp_ns"] - t0) / 1e9, fmt(r)))


if __name__ == "__main__":
    main()
