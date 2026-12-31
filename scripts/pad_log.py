#!/usr/bin/env python3
"""Log gamepad input (Linux evdev, stdlib only) as JSONL with the same clock as trace_gdb.py.

    scripts/pad_log.py OUT.jsonl [DEVICE]      (DEVICE default: $RE6_PAD_DEVICE or first
                                                /dev/input/by-id/*-event-joystick)
Records (timestamp_ns = kernel event time, CLOCK_REALTIME = time.time_ns() in trace_gdb.py):
    {"kind":"pad","event":"press"/"release","button":"L3",...}
    {"kind":"pad","event":"stick","stick":"L","dir":"down",...}   8-way direction, 50% deadzone
    {"kind":"pad","event":"axis","stick":"R","x":0.512,"y":-0.03}  raw normalized stick, logged when
                                                an axis moves >= 0.02 (camera / analog traces)
    {"kind":"pad","event":"trigger","trigger":"LT","state":"press"/"release"}  >30% travel
    {"kind":"pad","event":"dpad","dir":"up"/"neutral",...}
Read-only: the device is not grabbed, so the game still gets every input.
Run by scripts/run_trace.sh; stop with SIGTERM/Ctrl-C.
"""
import fcntl, glob, json, os, signal, struct, sys, time

EV_KEY, EV_ABS = 1, 3
BUTTONS = {304: "A", 305: "B", 307: "X", 308: "Y", 310: "LB", 311: "RB", 314: "Back",
           315: "Start", 316: "Guide", 317: "L3", 318: "R3"}
STICKS = {0: ("L", "x"), 1: ("L", "y"), 3: ("R", "x"), 4: ("R", "y")}
TRIGGERS = {2: "LT", 5: "RT"}
HAT_X, HAT_Y = 16, 17
EVENT = struct.Struct("llHHi")          # struct input_event (64-bit timeval)
DIRS = {(0, 0): "neutral", (0, -1): "up", (0, 1): "down", (-1, 0): "left", (1, 0): "right",
        (-1, -1): "up-left", (1, -1): "up-right", (-1, 1): "down-left", (1, 1): "down-right"}


def absinfo(fd, code):
    """(min, max) of an axis via EVIOCGABS; xpad default if the ioctl fails."""
    req = (2 << 30) | (24 << 16) | (ord("E") << 8) | (0x40 + code)
    try:
        _, lo, hi, _, _, _ = struct.unpack("6i", fcntl.ioctl(fd, req, bytes(24)))
        return lo, hi
    except OSError:
        return (0, 255) if code in TRIGGERS else (-32768, 32767)


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out = sys.argv[1]
    dev = sys.argv[2] if len(sys.argv) > 2 else os.environ.get("RE6_PAD_DEVICE") or \
        next(iter(sorted(glob.glob("/dev/input/by-id/*-event-joystick"))), None)
    with open(out, "a", buffering=1) as f:
        def log(rec):
            f.write(json.dumps(rec, separators=(",", ":")) + "\n")
        if not dev:
            log({"kind": "pad_error", "timestamp_ns": time.time_ns(), "error": "no joystick device found"})
            sys.exit("pad_log: no /dev/input/by-id/*-event-joystick (set RE6_PAD_DEVICE)")
        try:
            fd = os.open(dev, os.O_RDONLY)
        except OSError as e:
            log({"kind": "pad_error", "timestamp_ns": time.time_ns(), "device": dev, "error": str(e)})
            sys.exit("pad_log: %s: %s (need the 'input' group)" % (dev, e))
        ranges = {c: absinfo(fd, c) for c in list(STICKS) + list(TRIGGERS)}
        log({"kind": "pad_started", "timestamp_ns": time.time_ns(), "device": os.path.realpath(dev),
             "name": os.path.basename(dev), "note": "stick y: positive = down (evdev convention)"})
        signal.signal(signal.SIGTERM, lambda *_: sys.exit(0))
        axes = {c: 0 for c in STICKS}
        stick_dir = {"L": "neutral", "R": "neutral"}
        last_axis = {"L": (0.0, 0.0), "R": (0.0, 0.0)}
        trig = {c: False for c in TRIGGERS}
        hat = [0, 0]

        def norm(code, v):
            lo, hi = ranges[code]
            mid = (lo + hi) / 2.0
            return (v - mid) / ((hi - lo) / 2.0 or 1)
        try:
            while True:
                data = os.read(fd, EVENT.size * 64)
                for i in range(0, len(data) - EVENT.size + 1, EVENT.size):
                    sec, usec, typ, code, val = EVENT.unpack_from(data, i)
                    ts = sec * 1_000_000_000 + usec * 1000
                    base = {"kind": "pad", "timestamp_ns": ts}
                    if typ == EV_KEY and code in BUTTONS and val in (0, 1):
                        log(dict(base, event="press" if val else "release", button=BUTTONS[code]))
                    elif typ == EV_ABS and code in STICKS:
                        axes[code] = val
                        side = STICKS[code][0]
                        cx, cy = (0, 1) if side == "L" else (3, 4)
                        x, y = norm(cx, axes[cx]), norm(cy, axes[cy])
                        d = DIRS[(0 if abs(x) < 0.5 else (1 if x > 0 else -1),
                                  0 if abs(y) < 0.5 else (1 if y > 0 else -1))]
                        lx, ly = last_axis[side]
                        if abs(x - lx) >= 0.02 or abs(y - ly) >= 0.02:
                            last_axis[side] = (x, y)
                            log(dict(base, event="axis", stick=side, x=round(x, 3), y=round(y, 3)))
                        if d != stick_dir[side]:
                            stick_dir[side] = d
                            log(dict(base, event="stick", stick=side, dir=d, x=round(x, 2), y=round(y, 2)))
                    elif typ == EV_ABS and code in TRIGGERS:
                        lo, hi = ranges[code]
                        on = (val - lo) / float(hi - lo or 1) > 0.3
                        if on != trig[code]:
                            trig[code] = on
                            log(dict(base, event="trigger", trigger=TRIGGERS[code],
                                     state="press" if on else "release"))
                    elif typ == EV_ABS and code in (HAT_X, HAT_Y):
                        hat[code - HAT_X] = (val > 0) - (val < 0)
                        log(dict(base, event="dpad", dir=DIRS[tuple(hat)]))
        except (KeyboardInterrupt, SystemExit):
            pass
        except OSError as e:
            log({"kind": "pad_error", "timestamp_ns": time.time_ns(), "error": str(e)})
        log({"kind": "pad_ended", "timestamp_ns": time.time_ns()})


if __name__ == "__main__":
    main()
