"""Generic GDB probe for run_trace.sh: breakpoints come from the "trace" block of sweeps.py.

Loaded inside winedbg --gdb (x86 BH6.exe). Env: RE6_SCRIPTS (dir with sweeps.py),
RE6_TRACE_KEYS (space-separated sweep keys), RE6_TRACE_LOG (JSONL output).

Probe kinds (see sweeps.py docstring):
  returns  break at a thiscall function entry, keep only calls whose return address is in
           "sites", optionally filter the first stack argument byte, then log EAX/AL at return.
  at       break at an instruction and log the player fields (this = register, default ECX).
Every record carries the core player fields below plus any probe "fields": (name, offset, kind)
is player-relative, (name, register, offset, kind) reads off another register (e.g. the
uPlIntel request block an evaluator gets in ECX) or a pointer chain tuple (see base()). Identical records
are logged once; repeats are counted at 2/10/100/1000. A probe with "log": "changes" instead logs
every hit that differs from that probe's previous hit (keeps order/timestamps of repeated
transitions); "log": "every" logs every hit (bounded by 20*MAX_RECORDS, for per-frame samplers
that are only hit during one action). Optional "gate" (see gate_open) skips hits before any field
read unless a player value condition holds. "this": None skips the player fields (stack/register "fields" only).
"""
import json
import os
import struct
import sys
import time

import gdb

sys.path.insert(0, os.environ["RE6_SCRIPTS"])
from sweeps import SWEEPS  # noqa: E402

# name: (player offset, type) — the fields every past trace needed.
PLAYER_FIELDS = {
    "action_f58": (0x0F58, "u32"),
    "hp_f10": (0x0F10, "i16"),
    "status_2a08": (0x2A08, "x32"),
    "state_301c": (0x301C, "x32"),
    "flags_4e68": (0x4E68, "x32"),
    "flags_4e78": (0x4E78, "x32"),
    "f4f68": (0x4F68, "f32"),
}
LOG_PATH = os.environ.get("RE6_TRACE_LOG", "/tmp/re6-trace-latest.jsonl")
LOG = open(LOG_PATH, "a", buffering=1)
SEEN = {}
MAX_RECORDS = 5000
AUTO = os.environ.get("RE6_AUTO") == "1"


def log(record):
    LOG.write(json.dumps(record, separators=(",", ":")) + "\n")


def reg(name):
    return int(gdb.parse_and_eval("$" + name)) & 0xFFFFFFFF


def read(address, kind):
    size, fmt = {"u32": (4, "<I"), "x32": (4, "<I"), "i16": (2, "<h"), "u16": (2, "<H"), "u8": (1, "<B"), "f32": (4, "<f")}[kind]
    value = struct.unpack(fmt, bytes(gdb.selected_inferior().read_memory(address & 0xFFFFFFFF, size)))[0]
    if kind == "x32":
        return "0x%08x" % value
    if kind == "f32" and value != value:
        return "NaN"
    return value


def base(register, player):
    """None = player; "eax" = register; ("player"|"abs"|reg, off, ...) = follow u32 pointers:
    ("player", 0x3324, 0x1b0) -> *(*(player+0x3324)+0x1b0); ("abs", 0x186e1b4) -> *0x186e1b4;
    ("joint", N[, chain...]) -> world matrix of joint no N of the player (or chained) uModel."""
    if not register:
        return player
    if isinstance(register, str):
        return reg(register)
    head, *offsets = register
    if head == "joint":
        # ("joint", N, chain...) = world matrix of joint no N of the uModel at chain (default player):
        # uModel vt+0x50 FUN_00fb47b0: idx = (*(model+0x398))[N]; 0xff -> model+0xc0, else
        # *(model+0x394) + 0x10 + idx*0xa0 (4x4 row-major, translation in the 4th row).
        number, *chain = offsets
        model = base(tuple(chain), player) if chain else player
        index = read(read(model + 0x398, "u32") + number, "u8")
        return model + 0xC0 if index == 0xFF else read(model + 0x394, "u32") + 0x10 + index * 0xA0
    if head == "parent":
        # ("parent", chain...) = world matrix of the joint a uCoord-derived object at chain hangs from
        # [INFERRED uCoord layout]: parent model *(obj+0x40), parent joint no *(i32*)(obj+0x44).
        obj = base(tuple(offsets), player)
        model, number = read(obj + 0x40, "u32"), read(obj + 0x44, "u32")
        if number & 0x80000000:
            return model + 0xC0
        index = read(read(model + 0x398, "u32") + (number & 0xFF), "u8")
        return model + 0xC0 if index == 0xFF else read(model + 0x394, "u32") + 0x10 + index * 0xA0
    address = player if head == "player" else 0 if head == "abs" else reg(head)
    for off in offsets:
        address = read(address + off, "u32")
    return address


def fields(player, extra):
    record = {} if player is None else {"player": "0x%08x" % player}
    specs = [] if player is None else [(n, None, o, k) for n, (o, k) in PLAYER_FIELDS.items()]
    specs += [f if len(f) == 4 else (f[0], None) + tuple(f[1:]) for f in extra]
    for name, register, offset, kind in specs:
        try:
            record[name] = read(base(register, player) + offset, kind)
        except gdb.MemoryError:
            record[name] = None
    return record


LAST = {}  # probe label -> previous record ("log": "changes")
CHANGES = [0]


def emit_change(record):
    if LAST.get(record["probe"]) == record:
        return
    LAST[record["probe"]] = record
    CHANGES[0] += 1
    if CHANGES[0] <= 20 * MAX_RECORDS:
        log(dict(record, timestamp_ns=time.time_ns()))


def emit_every(record):
    CHANGES[0] += 1
    if CHANGES[0] <= 20 * MAX_RECORDS:
        log(dict(record, timestamp_ns=time.time_ns()))


def emit(record, dedup_keys):
    key = tuple((k, str(record.get(k))) for k in dedup_keys)
    count = SEEN.get(key, 0) + 1
    SEEN[key] = count
    if count == 1 and len(SEEN) <= MAX_RECORDS:
        log(dict(record, timestamp_ns=time.time_ns()))
    elif count in (2, 10, 100, 1000):
        log({"kind": "repeat_count", "probe": record["probe"], "site": record.get("site"),
             "action_f58": record.get("action_f58"), "count": count})


def gate_open(probe, player):
    """Optional "gate": [(offset, kind, op, value), ...] on the player, any-of, checked before the
    (expensive) field reads. op "<=" / ">=" compare, "&" = any bit set."""
    gate = probe.get("gate")
    if not gate or player is None:
        return True
    for offset, kind, op, value in gate:
        try:
            v = read(player + offset, "u32" if kind == "x32" else kind)
        except gdb.MemoryError:
            continue
        if (op == "<=" and v <= value) or (op == ">=" and v >= value) or (op == "&" and v & value):
            return True
    return False


def wanted(probe, record):
    actions = probe.get("actions")
    return not actions or record.get("action_f58") in actions


PENDING = {}  # (gdb thread, return pc) -> entry record awaiting its return value


class ReturnSite(gdb.Breakpoint):
    """Permanent breakpoint on a return PC. GDB forbids creating breakpoints inside stop(),
    so these are installed up front and only act when the entry probe left a pending record."""

    def __init__(self, address):
        super().__init__("*0x%08x" % address, internal=True)
        self.address = address

    def stop(self):
        try:
            record = PENDING.pop((gdb.selected_thread().global_num, self.address), None)
            if record is not None:
                eax = reg("eax")
                record = dict(record, eax="0x%08x" % eax, al=eax & 0xFF)
                emit(record, [k for k in record if k not in ("thread",)])
        except Exception as error:
            gdb.write("[trace] return capture at 0x%08x failed: %s\n" % (self.address, error))
        return False


class ReturnsProbe(gdb.Breakpoint):
    def __init__(self, key, probe):
        super().__init__("*0x%08x" % probe["fn"], internal=True)
        self.key, self.probe = key, probe
        for site in probe["sites"]:
            ReturnSite(site)

    def stop(self):
        try:
            esp = reg("esp")
            return_pc = read(esp, "u32")
            sites = self.probe["sites"]
            if return_pc not in sites:
                return False
            arg = self.probe.get("arg1_byte")
            arg1 = read(esp + 4, "u32") & 0xFF
            if arg is not None and arg1 != arg:
                return False
            this = self.probe.get("this", "ecx")
            player = None if this is None else reg(this)
            record = dict(fields(player, self.probe.get("fields", ())), kind="return", sweep=self.key,
                          probe=self.probe["label"], site="0x%08x" % return_pc, site_label=sites[return_pc],
                          arg1_byte=arg1, thread=gdb.selected_thread().global_num)
            if wanted(self.probe, record):
                PENDING[(record["thread"], return_pc)] = record
        except Exception as error:
            gdb.write("[trace] %s entry capture failed: %s\n" % (self.probe["label"], error))
        return False


class AtProbe(gdb.Breakpoint):
    def __init__(self, key, probe):
        super().__init__("*0x%08x" % probe["pc"], internal=True)
        self.key, self.probe = key, probe
        self.ent_state = {}  # entity ptr -> (hit_count, last_change_tuple)

    def stop(self):
        try:
            if self.probe.get("once"):
                self.enabled = False
            pe = self.probe.get("per_entity")
            if pe:
                ent = reg(pe.get("reg", "ecx"))
                cnt, prev_key = self.ent_state.get(ent, (0, None))
                stride = pe.get("stride", 20)
                chk = []
                for off, kind in pe.get("change_fields", ()):
                    try:
                        chk.append(read(ent + off, kind))
                    except gdb.MemoryError:
                        chk.append(None)
                cur_key = tuple(chk)
                self.ent_state[ent] = (cnt + 1, cur_key)
                if cnt != 0 and cur_key == prev_key and (cnt % stride) != 0:
                    return False
            this = self.probe.get("this", "ecx")
            player = None if this is None else reg(this)
            if not gate_open(self.probe, player):
                return False
            record = dict(fields(player, self.probe.get("fields", ())), kind="at", sweep=self.key,
                          probe=self.probe["label"], site="0x%08x" % self.probe["pc"],
                          **self.probe.get("tag", {}))
            if pe:
                record["ent"] = "0x%08x" % reg(pe.get("reg", "ecx"))
            if wanted(self.probe, record):
                mode = self.probe.get("log")
                if mode == "changes":
                    emit_change(record)
                elif mode == "every":
                    emit_every(record)
                else:
                    emit(record, list(record))
        except Exception as error:
            gdb.write("[trace] %s capture failed: %s\n" % (self.probe["label"], error))
        return False


class DumpProbe(gdb.Breakpoint):
    """One-shot read-only memory dump. Armed on the first `at` probe hit so the region is already
    populated by the time it runs (the WEAPON MOUNT TABLE is zero in the executable)."""

    def __init__(self, dump):
        super().__init__("*0x%08x" % dump["pc"], internal=True)
        self.dump = dump

    def stop(self):
        self.enabled = False
        try:
            data = bytes(gdb.selected_inferior().read_memory(self.dump["address"], self.dump["size"]))
        except Exception as error:
            log({"kind": "dump_failed", "timestamp_ns": time.time_ns(),
                 "label": self.dump["label"], "error": str(error)})
            gdb.write("[trace] dump %s failed: %s\n" % (self.dump["label"], error))
            return False
        log({"kind": "dump", "timestamp_ns": time.time_ns(), "label": self.dump["label"],
             "address": "0x%08x" % self.dump["address"], "size": len(data), "hex": data.hex()})
        gdb.write("[trace] dumped %d bytes at 0x%08x (%s)\n"
                  % (len(data), self.dump["address"], self.dump["label"]))
        return False


def install(keys):
    started = {"kind": "trace_started", "timestamp_ns": time.time_ns(), "log_path": LOG_PATH,
               "sweeps": keys, "probes": []}
    for key in keys:
        at_pc = None
        for probe in SWEEPS[key]["trace"]["probes"]:
            (ReturnsProbe if probe["kind"] == "returns" else AtProbe)(key, probe)
            started["probes"].append({"sweep": key, "kind": probe["kind"], "label": probe["label"]})
            if at_pc is None and probe["kind"] == "at":
                at_pc = probe["pc"]
        for dump in SWEEPS[key]["trace"].get("dump", ()):
            if dump.get("at", at_pc) is None:
                gdb.write("[trace] dump %s skipped: no `at` probe to arm on\n" % dump["label"])
                continue
            DumpProbe(dict(dump, pc=dump.get("at", at_pc)))
            started["probes"].append({"sweep": key, "kind": "dump", "label": dump["label"]})
    if AUTO:
        install_auto(started)
    log(started)
    gdb.write("[trace] %d probes from sweeps %s -> %s\n" % (len(started["probes"]), keys, LOG_PATH))


def on_stop(event):
    """Any stop that reaches here was NOT swallowed by a probe (signal/exception/unknown trap).
    Log it: before run() existed, such a stop dropped gdb to its prompt, stdin hit EOF, gdb quit
    and winedbg silently detached -- the game kept running with no probes."""
    record = {"kind": "debugger_stop", "timestamp_ns": time.time_ns(), "event": type(event).__name__}
    try:
        record["signal"] = getattr(event, "stop_signal", None)
        record["pc"] = "0x%08x" % reg("eip")
        record["thread"] = gdb.selected_thread().global_num
        for name in ("eax", "ebx", "ecx", "edx", "esi", "edi", "ebp", "esp"):
            record[name] = "0x%08x" % reg(name)
        inferior = gdb.selected_inferior()
        pc = reg("eip")
        record["bytes"] = bytes(inferior.read_memory(max(0, pc - 8), 32)).hex()
        record["stack"] = bytes(inferior.read_memory(reg("esp"), 32)).hex()
        record["vac"] = bytes(inferior.read_memory(VAC_POS, 32)).hex()
        record["cave_now"] = bytes(inferior.read_memory(VAC_CAVE, 0xA0)).hex()
        record["bt"] = gdb.execute("bt 6", to_string=True).strip().splitlines()
    except Exception as error:
        record["error"] = str(error)
    log(record)


ENDED = [False]


def on_exit(event):
    ENDED[0] = True
    log({"kind": "trace_ended", "timestamp_ns": time.time_ns(),
         "exit_code": getattr(event, "exit_code", None), "records": len(SEEN) + CHANGES[0]})


MENU_FIELDS = [
    ("row_38", ("abs", 0x017CF454), 0x38, "u32"),
    ("play_40", ("abs", 0x017CF454), 0x40, "u32"),
    ("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
    ("merc_50", ("abs", 0x017CF454), 0x50, "u32"),
    ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
    ("ret_5c", ("abs", 0x017CF454), 0x5C, "u32"),
    ("char_87c", ("abs", 0x017CF454), 0x87C, "u32"),
    ("stage_3e50", ("abs", 0x017CF454), 0x3E50, "u32"),
    ("launch_3efc", ("abs", 0x017CF454), 0x3EFC, "u32"),
    ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32"),
    ("id_mode", ("abs", 0x017CF478), 0x459C, "u32"),
    ("id_sub", ("abs", 0x017CF478), 0x45A0, "u32"),
]


class AutoInput(gdb.Breakpoint):
    """Frame-scripted cPad override for run_auto_trace.sh (RE6_AUTO_INPUT=json).
    Breaks right after cPad::update (0x00ac1ef6 call 0x00d9cd00) so the builder snapshots our values."""

    def __init__(self, path):
        super().__init__("*0x%08x" % 0x00AC1F01, internal=True)
        self.segments = json.load(open(path))
        self.total = sum(int(s.get("frames", 0)) for s in self.segments)
        self.slot = os.environ.get("RE6_AUTO_SLOT")
        self.target_slot = None if self.slot is None else int(self.slot)
        self.seen_slots = set()
        self.frame = 0
        self.prev_on = 0
        self.segment = 0
        self.left = int(self.segments[0].get("frames", 0)) if self.segments else 0
        self.ended = False

    @staticmethod
    def on_mask(seg):
        names = {"aim": 0x400, "fire": 0x800, "dash": 0x4000, "run": 0x4000}
        value = 0
        for item in seg.get("on", ()):
            value |= names[item] if isinstance(item, str) else int(item)
        return value

    @staticmethod
    def stick(seg, prefix):
        vector = seg.get(prefix)
        if vector is not None:
            x, y = float(vector[0]), float(vector[1])
            import math
            return math.degrees(math.atan2(x, y)), min(1.0, math.hypot(x, y))
        return float(seg.get("dir_" + prefix, 0.0)), float(seg.get("pow_" + prefix, 0.0))

    def write(self, address, kind, value):
        fmt = {"u32": "<I", "f32": "<f"}[kind]
        value = int(value) & 0xFFFFFFFF if kind == "u32" else float(value)
        gdb.selected_inferior().write_memory(address, struct.pack(fmt, value))

    def stop(self):
        try:
            cmd = reg("edi")
            player = read(cmd - 0x480 + 0x40, "u32")
            slot = read(player + 0x4E88, "u8")
            if slot not in self.seen_slots:
                self.seen_slots.add(slot)
                log({"kind": "auto", "event": "owner", "slot": slot, "player": "0x%08x" % player,
                     "timestamp_ns": time.time_ns()})
            if self.target_slot is None:
                self.target_slot = slot
            if slot != self.target_slot:
                return False
            if self.ended or self.frame >= self.total:
                if not self.ended:
                    self.ended = True
                    mouse = read(0x0186E974, "u32")
                    if mouse:
                        self.write(mouse + 0x3C, "u32", 0)
                        self.write(mouse + 0x40, "u32", 0)
                    base = cmd + 0x860
                    for off in (0x2C, 0x30, 0x34, 0x38, 0x1C4, 0x1C8, 0x1CC, 0x1D0, 0x1D4, 0x1D8, 0x1E8, 0x1EC, 0x1F0, 0x1F4):
                        self.write(base + off, "u32", 0)
                    for off in (0x1C4, 0x1C8, 0x1CC, 0x1D0, 0x1D4, 0x1D8, 0x1E8, 0x1EC, 0x1F0, 0x1F4):
                        self.write(base + off, "f32", 0.0)
                    self.write(cmd + 0x840, "f32", 0.0)
                    self.write(cmd + 0x844, "f32", 0.0)
                    log({"kind": "auto", "event": "input_ended", "frames": self.frame,
                         "timestamp_ns": time.time_ns()})
                    self.enabled = False
                    if os.environ.get("RE6_AUTO_QUIT", "1") == "1":
                        try:
                            log({"kind": "auto", "event": "quit_requested",
                                 "timestamp_ns": time.time_ns()})
                            gdb.execute("kill")
                        except Exception as error:
                            log({"kind": "auto", "event": "quit_failed", "error": str(error),
                                 "timestamp_ns": time.time_ns()})
                return False
            while self.segment < len(self.segments) and self.left <= 0:
                self.segment += 1
                if self.segment < len(self.segments):
                    self.left = int(self.segments[self.segment].get("frames", 0))
            seg = self.segments[self.segment]
            base = cmd + 0x860
            # PC gameplay uses the K/M port: look comes from FUN_00457d00's raw mouse
            # deltas, not cPad's right stick. Inject the look vector there while the
            # cPad left stick/buttons still drive movement.
            dir_r, pow_r = self.stick(seg, "look")
            import math
            mx = math.sin(math.radians(dir_r)) * pow_r
            my = math.cos(math.radians(dir_r)) * pow_r
            mouse = read(0x0186E974, "u32")
            if mouse:
                self.write(mouse + 0x3C, "u32", int(round(mx * 60.0)))
                self.write(mouse + 0x40, "u32", int(round(-my * 60.0)))
            on = self.on_mask(seg)
            trg = on & ~self.prev_on
            rel = self.prev_on & ~on
            self.write(base + 0x2C, "u32", on)
            self.write(base + 0x30, "u32", self.prev_on)
            self.write(base + 0x34, "u32", trg)
            self.write(base + 0x38, "u32", rel)
            dir_l, pow_l = self.stick(seg, "move")
            for off, value in ((0x1C4, dir_l), (0x1C8, dir_r), (0x1CC, pow_l), (0x1D0, pow_r),
                               (0x1D4, float(seg.get("trig_l", 0.0))), (0x1D8, float(seg.get("trig_r", 0.0))),
                               (0x1E8, dir_l), (0x1EC, pow_l), (0x1F0, dir_r), (0x1F4, pow_r)):
                self.write(base + off, "f32", value)
            self.write(cmd + 0x840, "f32", float(seg.get("trig_l", 0.0)))
            self.write(cmd + 0x844, "f32", float(seg.get("trig_r", 0.0)))
            if self.frame == 0:
                im = read(0x017C1384, "u32")
                log({"kind": "auto", "event": "input_started", "slot": slot, "frames": self.total,
                     "player": "0x%08x" % player, "mouse": "0x%08x" % mouse,
                     "port0": read(im + 0x364, "u32"), "port1": read(im + 0x368, "u32"),
                     "gate_35c": read(im + 0x35C, "u8"), "gate_35d": read(im + 0x35D, "u8"),
                     "gate_34": read(im + 0x34, "u8"),
                     "timestamp_ns": time.time_ns()})
            self.prev_on = on
            self.frame += 1
            self.left -= 1
        except Exception as error:
            gdb.write("[trace] auto input failed: %s\n" % error)
        return False


def install_auto(started):
    menu = {"kind": "at", "label": "auto menu state", "pc": 0x009C4DB0, "this": None,
            "log": "changes", "fields": MENU_FIELDS, "tag": {"auto": "menu"}}
    play = {"kind": "at", "label": "auto gameplay", "pc": 0x00AC1C00, "this": None,
            "once": True, "fields": MENU_FIELDS, "tag": {"auto": "gameplay"}}
    for probe in (menu, play):
        AtProbe("auto", probe)
        started["probes"].append({"sweep": "auto", "kind": probe["kind"], "label": probe["label"]})
    path = os.environ.get("RE6_AUTO_INPUT")
    if path:
        AutoInput(path)
        started["probes"].append({"sweep": "auto", "kind": "input", "label": "auto input"})
    gdb.write("[trace] auto probes installed\n")


def run():
    """Keep resuming until the game exits; never return to the (EOF) gdb prompt early."""
    while True:
        try:
            gdb.execute("continue")
        except KeyboardInterrupt:
            log({"kind": "trace_ended", "timestamp_ns": time.time_ns(), "reason": "interrupted"})
            return
        except gdb.error as error:  # "The program is not being run." after exit
            gdb.write("[trace] stopping: %s\n" % error)
            return
        if not gdb.selected_inferior().pid:
            if not ENDED[0]:
                ENDED[0] = True
                log({"kind": "trace_ended", "timestamp_ns": time.time_ns(), "reason": "quit"})
            return


# Zombie vac (RE6_ZOMBIE_VAC=1): port of "Zombie Vac 1.0" from the Steve Andrew cheat table.
# 0xe14c1a..0xe14c24 is the per-actor position store (eax = actor+0x50). Actor flag [eax-0x18]==1
# is a non-player actor; the player has !=1. Patched once with a jmp to a cave in .text slack:
# the player's position is copied to VAC_POS (x,y,z + ready flag at +0xc), and every non-player
# actor is parked at VAC_POS + RE6_VAC_OFFSET (default 10 km away) once VAC_POS has been captured.
VAC_HOOK, VAC_CAVE, VAC_POS, VAC_OFF = 0xE14C1A, 0x1501100, 0x1878F00, 0x1878F10
VAC_ORIGINAL = bytes.fromhex("f30f1100f30f10442414")
VAC_CODE = bytes.fromhex(
    "f30f1100f30f104424148378e8017549833d0c8f8701007468f30f1005008f8701f30f5805108f8701f30f1100"
    "f30f1005048f8701f30f5805148f8701f30f114004f30f1005088f8701f30f5805188f8701f30f114008eb3851"
    "8b08890d008f87018b4c2418890d048f87018b4c241c890d088f8701c7050c8f87010100000059f30f114004"
    "f30f10442418f30f114008f30f10442418e9983a91ff")


def zombie_vac():
    if os.environ.get("RE6_ZOMBIE_VAC") != "1":
        return
    inferior = gdb.selected_inferior()
    offset = [float(v) for v in os.environ.get("RE6_VAC_OFFSET", "0,10000,0").split(",")]
    record = {"kind": "zombie_vac", "timestamp_ns": time.time_ns(), "offset": offset}
    try:
        found = bytes(inferior.read_memory(VAC_HOOK, len(VAC_ORIGINAL)))
        if found != VAC_ORIGINAL:
            raise RuntimeError("unexpected bytes at 0x%x: %s" % (VAC_HOOK, found.hex()))
        inferior.write_memory(VAC_POS, struct.pack("<3f", 0.0, 0.0, 0.0) + struct.pack("<I", 0)
                              + struct.pack("<3f", *offset))
        # winedbg's GDB stub corrupts large write_memory calls (blocks repeat); write 16 bytes at a time.
        for i in range(0, len(VAC_CODE), 16):
            inferior.write_memory(VAC_CAVE + i, VAC_CODE[i:i + 16])
        jump = struct.pack("<Bi", 0xE9, VAC_CAVE - (VAC_HOOK + 5)) + b"\x90" * 5
        inferior.write_memory(VAC_HOOK, jump)
        record["ok"] = bytes(inferior.read_memory(VAC_HOOK, len(jump))) == jump
        record["cave_head"] = bytes(inferior.read_memory(VAC_CAVE, 16)).hex()
        record["cave_ok"] = bytes(inferior.read_memory(VAC_CAVE, len(VAC_CODE))) == VAC_CODE
        record["hook"] = bytes(inferior.read_memory(VAC_HOOK, len(jump))).hex()
        record["cave_at_1130"] = bytes(inferior.read_memory(0x1501130, 16)).hex()
    except Exception as error:
        record["ok"], record["error"] = False, str(error)
    log(record)
    gdb.write("[trace] zombie vac: %s\n" % record)

gdb.events.stop.connect(on_stop)
gdb.events.exited.connect(on_exit)
install(os.environ["RE6_TRACE_KEYS"].split())
zombie_vac()
