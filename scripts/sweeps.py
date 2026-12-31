"""Sweep specs for re6_sweep.py — one dict entry per native audit; no per-sweep scripts.

MASTER TEMPLATE (copy into SWEEPS, keep it data-only):

    "NN": {
        "title": "Sweep NN: <topic> (doc: PLAYER_CONTROLLER.md / ANIMATION_FORMAT.md section)",
        "steps": [
            ("note", "why this sweep exists / what is NOT covered"),
            ("groups", {0x00AB1234: ("label", [row, row, ...])}),       # callback -> expected player rows
            ("rows", (33, 381), {33: 0x00ABD1D0}, False),               # action rows, anchors, cPlParam?
            ("needles", "FUN_00d02c80", ["param_2 != 0x80000000"]),     # cheap pseudocode regression pins
            ("bytes", "RET 0x4 end of FUN_x", 0x00ABF928, b"\xc2\x04\x00"),
            ("struct", "table label", 0x0176C1F8, "<48I", 4),             # static table snapshot
            ("decompile", [("label", "FUN_00a5ae10"), ("label", "0x00ab2f70")]),
            ("search", ["0x4e78", "FUN_00a4a9e0"]),                      # literal decompiler search
            ("xrefs", [("label", "FUN_00dad0e0")], 12, True),            # show N, resolve caller fns
            ("disasm", [("label", "0x00a63570", 80)]),                  # code without a fn boundary
            ("call", custom_fn, arg),                                    # one-off decoder below
        ],
    },

Optional in-game trace (scripts/run_trace.sh KEY; probes validated by re6_sweep --groups-only):

        "trace": {
            "prompt": "what the player does in game",
            "probes": [
                {"kind": "returns", "label": "...", "fn": 0x00A4A9E0,   # thiscall entry
                 "sites": {0x00AC1A4A: "FUN_00ac19c0"},                 # return PC after CALL fn
                 "arg1_byte": 1, "actions": [427], "fields": [("name", 0x4f68, "f32")]},
                {"kind": "at", "label": "...", "pc": 0x00A5AE80,         # any instruction
                 "this": "ecx", "actions": [427], "tag": {"getup_action": 446},
                 "fields": [("req0", "esi", 0x484, "u8")]},             # 4-tuple = off another register
            ],
        },
    Every record logs player action/hp/flags (trace_gdb.PLAYER_FIELDS); "actions" filters on +0xf58;
    "gate": [(offset, kind, op, value), ...] (any-of, ops <= >= &) skips hits before any field read.

Explore before writing an entry: re6_sweep.py --rows N.. --decompile FN.. --disasm ADDR[:N].. --xrefs FN..

Rules: read-only only (no rename/comment tools here; use scripts/ghidra/*.py in the GUI for
boundary creation). Cheap kinds (note/rows/groups/needles/bytes/struct) also run under
--groups-only, so put pass/fail expectations there and keep decompiles for evidence dumps.
Name a sweep key after the original sweep numbers so docs can cite `re6_sweep.py <key>`.
"""
import struct


# ---- one-off decoders (step kind "call") --------------------------------------------------

def macro_snapshots(s, pointers=0x017699AC, slots=13, step_bytes=0x24):
    """Sweep 10: pad-macro pointer table -> first 3 steps (<5f4I) of each macro."""
    table = struct.unpack("<%dI" % slots, s.read(pointers, slots * 4))
    print("\n=== Sweep 10 macro pointer table @ 0x%08x: %s ===" % (pointers, ["0x%08x" % p for p in table]))
    for index, address in enumerate(table):
        raw, rows = s.read(address, 3 * step_bytes), []
        for offset in range(0, len(raw), step_bytes):
            rows.append(struct.unpack_from("<5f4I", raw, offset))
            if rows[-1][0] <= 0:
                break
        print("macro %d @ 0x%08x: %s" % (index, address, rows))


def object_keys(s, base=0x0173C3A4, records=20, stride=0x28):
    """Sweep 14: FUN_0048a970 scene object-key records (type byte, key word, 4 fallbacks)."""
    raw = s.read(base, records * stride)
    print("\n=== Sweep 14 object-key records @ 0x%08x stride=0x%x ===" % (base, stride))
    for i in range(records):
        o = i * stride
        pair = lambda p: ("%02x" % raw[p], "%04x" % struct.unpack_from("<H", raw, p + 2)[0])
        print("%02d primary=%s fallbacks=%s" % (i, pair(o), [pair(o + 8 + k * 8) for k in range(4)]))


def stamina_initializer(s, rows, start=0x014BEAB0, limit=2000):
    """Sweep 3/4: find where the static initializer writes cPlParam flags/rate for `rows`."""
    targets = {}
    for row in rows:
        targets[0x0180BA88 + row * 8] = "%d flags" % row
        targets[0x0180BA88 + row * 8 + 4] = "%d rate" % row
    lines, address = [], start
    while len(lines) < limit:
        chunk = s.disasm("0x%08x" % address, min(200, limit - len(lines))).splitlines()
        if not chunk:
            break
        lines += chunk
        if all(any("0x%08x" % t in l.lower() for l in lines) for t in targets):
            break
        fields = chunk[-1].split(maxsplit=2)
        if len(fields) < 2:
            break
        address = int(fields[0], 16) + len(fields[1]) // 2
    print("\n=== stamina-table initializer from 0x%08x (%d instructions) ===" % (start, len(lines)))
    missing = []
    for target, label in targets.items():
        hits = [i for i, l in enumerate(lines) if "0x%08x" % target in l.lower()]
        if not hits:
            missing.append(label)
        for i in hits:
            print("-- %s at 0x%08x --\n%s" % (label, target, "\n".join(lines[max(0, i - 2):i + 3])))
    print("initializer operands not found:", ", ".join(missing) or "none")


# ---- data (lifted verbatim from the retired per-sweep scripts) -----------------------------

S5_6_FUNCS = (('Sweep 5: stamina regeneration', 'FUN_00a63c50'),
 ('Sweep 5: requestAction stamina gate', 'FUN_00a45ef0'), ('Sweep 5: melee homing', 'FUN_00dbdba0'),
 ('Sweep 6: per-frame hit dispatcher', 'FUN_00aca330'), ('Sweep 6: canReceive', 'FUN_00a62b10'),
 ('Sweep 6: processHit', 'FUN_00acc1a0'), ('Sweep 6: reaction selector', 'FUN_00acc690'),
 ('Sweep 6: block damage quantizer', 'FUN_00a53050'), ('Sweep 6: damage-over-time', 'FUN_00a63760'),
 ('Sweep 6: invincibility predicate', 'FUN_00a445a0'))

S7_FUNCS = (('generic enemy hit dispatch', 'FUN_00942a80'), ('shared enemy damage/reaction', 'FUN_009425f0'),
 ('enemy applyDamage', 'FUN_0095cf00'), ('zombie selector dispatch', 'FUN_006e1d50'),
 ('zombie standing selector', 'FUN_006d4f20'), ('zombie crawl selector', 'FUN_006ce6d0'),
 ("J'avo selector", 'FUN_006f5890'), ("J'avo raw lookup helper", 'FUN_006f3180'),
 ('uEm3100 selector wrapper', '0x00702540'), ('uEm6000 reaction selector', 'FUN_0083e6e0'),
 ('uEm5000 / Light selector', 'FUN_007e6470'), ('uEm4100 selector', 'FUN_007258e0'),
 ('uEm7000 selector', 'FUN_008a03a0'), ('weapon mode count', 'FUN_00575010'),
 ('weapon mode dispatch', 'FUN_00a74270'), ('set weapon mode', 'FUN_00a50550'),
 ('cycle weapon mode', 'FUN_00a50610'))

S8_FUNCS = (('master locomotion FSM', 'FUN_00a68e30'), ('action-to-intent mapper', 'FUN_00a57580'),
 ('one-shot locomotion selector', 'FUN_00a5c6d0'), ('loop locomotion selector', 'FUN_00a5ce50'),
 ('stop locomotion selector', 'FUN_00a5d3b0'), ('paired motion loader', 'FUN_00a4a420'),
 ('locomotion reset', 'FUN_00a49ad0'), ('motion completion predicate', 'FUN_00fa8170'),
 ('yaw wrap helper', 'FUN_00e4e370'), ('set player yaw', 'FUN_00fa7f00'),
 ('direction / 135-degree test', 'FUN_00655e40'))

S8_LOCO_TABLES = (('idle', '0x0176c1f8'), ('start', '0x0176c378'), ('loop', '0x0176c2b8'), ('stop', '0x0176c4f8'),
 ('180-degree turns', '0x0176c438'), ('dash', '0x0176c5b8'), ('dash stop', '0x0176c678'))

S9_FUNCS = (('input snapshot and look-bias', 'FUN_00ac1c00'), ('intent classifier', 'FUN_00a57580'),
 ('camera reverse option getters', 'FUN_00554250'),
 ('camera reverse option getters', 'FUN_00554290'), ('camera speed option getter', 'FUN_005542d0'),
 ('aim reverse option getters', 'FUN_00554310'), ('aim reverse option getters', 'FUN_00554350'),
 ('aim speed option getter', 'FUN_00554390'), ('aim direction option getter', 'FUN_005543d0'),
 ('co-op intent replication', 'FUN_00d99690'))

S10_FUNCS = (('pad macro start', 'FUN_00ab6b30'), ('pad macro tick', 'FUN_00ab6be0'),
 ('pad macro release', 'FUN_00ab6ba0'), ('intel per-frame update', 'FUN_00abd0a0'),
 ('player macro request/defer', 'FUN_00a44970'), ('event restore record', 'FUN_00e525d0'),
 ('event handoff code dispatcher', 'FUN_00e51910'), ('scene macro-0 caller', 'FUN_0048a970'),
 ('dying-state classifier', 'FUN_00a532c0'), ('event-exit dying recovery', 'FUN_00a53030'),
 ('dying reset', 'FUN_00a52f40'), ('cover-side setter', 'FUN_00a73de0'),
 ('dash-exit state side effect', 'FUN_00dac880'))

S11_FUNCS = (('aim strafe selector', 'FUN_00a5d7e0'), ('lie strafe selector', 'FUN_00a5d9d0'),
 ('upper motion bank fallback', 'FUN_00a459d0'), ('cover-side setter', 'FUN_00a73de0'),
 ('cover exit selector', 'FUN_00a48790'), ('dash exit caller', 'FUN_00dac880'),
 ('straight dash selector', 'FUN_00a5d3b0'))

S12_FUNCS = (('sPlayer constructor', 'FUN_005934c0'), ('cPlParam defaults constructor', 'FUN_00e05930'),
 ('melee combo resolver', 'FUN_00a6e3e0'), ('melee follow-up evaluator', 'FUN_00ab8d90'),
 ('attack-ex start', 'FUN_00dcb0d0'), ('combo memory writer', 'FUN_00a44cf0'),
 ('upper reaction 680-685 evaluator', 'FUN_00ab2810'),
 ('damage-upper 607 evaluator', 'FUN_00ab48d0'), ('upper reaction exit resolver', 'FUN_00a48730'))

S11_TABLES = (('aim strafe clips', '0x0176c738', 32), ('aim lower-partner table', '0x01768970', 32),
 ('lying strafe clips', '0x0176c798', 32))

S11_DISASM = (('cover-wall-loop evaluator', '0x00abe360', 120), ('action-381 evaluator', '0x00abdec0', 120))

S13_FUNCS = (('locomotion phase FSM', 'FUN_00a68e30'), ('one-shot locomotion selector', 'FUN_00a5c6d0'),
 ('loop locomotion selector', 'FUN_00a5ce50'), ('paired motion loader', 'FUN_00a4a420'),
 ('locomotion reset', 'FUN_00a49ad0'), ('motion completion predicate', 'FUN_00fa8170'))

S14_FUNCS = (('cover state selector', 'FUN_00a45d90'), ('cover state dispatcher', 'FUN_00dad0e0'),
 ('cover action callback', 'FUN_00dc22e0'), ('cover side/hand helper', 'FUN_00a75a20'),
 ('cover-side state setter', 'FUN_00a73de0'), ('player-slot validity helper', 'FUN_005541d0'),
 ('scene macro/object lifecycle', 'FUN_0048a970'), ('scene update gate', 'FUN_0053f980'),
 ('stage mode gate', 'FUN_005518c0'), ('command availability', 'FUN_00a44910'),
 ('macro latch writer', 'FUN_00ab6b30'), ('object manager removal wrapper', 'FUN_00ad3f20'),
 ('object manager remove', 'FUN_005968b0'))

S25_FUNCS = (('Sweep 25 cover-loop evaluator', '0x00abf570'),
 ('Sweep 25 go-lying-down callback', 'FUN_00abf710'),
 ('Sweep 26 damage-lying evaluator', '0x00ab45e0'),
 ('Sweep 26 shared damage evaluator', '0x00ab3030'), ('lying-turn recovery callback', '0x00ab2f70'),
 ('get-up selector', '0x00a5ae10'), ('shared can-stand predicate', '0x00a4a9e0'),
 ('player+0x4f68 updater', '0x00acb940'), ('player update caller', '0x00ace590'),
 ('player field-combination predicate', '0x00a547e0'),
 ('candidate +0x301c sync writer', '0x0129b6b0'), ('candidate +0x301c logger', '0x00530570'),
 ('nested +0x4f68 reader', '0x00dbfc30'), ('sync writer caller', '0x0129c340'),
 ('sync parent A', '0x00fdadb0'), ('sync parent B', '0x00fdc680'),
 ('player update parent', '0x00a76690'))

S25_DISASM = (('recovery callback argument flow', '0x00ab2f70', 18), ('sync writer call site', '0x0129c6d0', 20),
 ('sync parent A call', '0x00fdb160', 20), ('sync parent B call', '0x00fdca10', 20),
 ('sync writer entry', '0x0129b6b0', 56))

S25_QUERIES = ('0x4f68', '0x301c', '0x301e', '0x2e28', '0x2e40', '0x2e48', 'FUN_00a4a9e0', 'FUN_0129c340')

S64_GROUPS = {
    0x00AB2850: ('Sweep 64 weapon-change/mode/fire completion evaluator', [107, 108, 113, 114, 116, 117, 150, 151, 156, 157, 159, 160, 161, 200, 201, 206, 207, 209, 210, 239, 240, 245, 246, 248, 249, 250, 274, 275, 280, 281, 286, 287, 288, 290, 291, 296, 297, 302, 303, 304]),
    0x00AB2B40: ('Sweep 64 weapon-change context/request evaluator', [110, 111, 153, 154, 155, 203, 204, 242, 243, 244]),
    0x00ABF370: ('Sweep 65 cover-wall weapon-ready-loop evaluator', [100, 101, 143, 144, 193, 194, 232, 233]),
    0x00AB2F70: ('Sweep 65 lying-down weapon-ready-turn evaluator', [430, 431, 432]),
}

S64_FUNCS = (('Sweep 64 discovery 1', '0x00ab2850'), ('Sweep 64 discovery 2', '0x00ab2b40'),
 ('Sweep 65 discovery 1', '0x00abf370'), ('Sweep 65 discovery 2', '0x00ab2f70'),
 ('Sweep 25 cover-loop comparison', '0x00abf570'),
 ('shared action-34 stage transition', '0x00a47ae0'), ('shared cover/dive handler', '0x00ab6360'),
 ('shared lying-down state predicate', '0x00a4a9e0'), ('shared HP-state selector', '0x00a532c0'),
 ('lying-turn branch predicate', '0x00a44550'), ('lying-turn action helper', '0x00a5ae10'),
 ('lying-turn completion helper', '0x00a49050'), ('shared context resolver', '0x00a489e0'),
 ('shared cover/context resolver', '0x00a48b60'))

S66_GROUPS = {
    0x00AB3CA0: ('Sweep 66 damage-sticking-end callback', [654]),
    0x00AB9890: ('Sweep 66 weapon-fire callback', [658]),
}

S66_FUNCS = (('Sweep 66 discovery 1', '0x00ab3ca0'), ('Sweep 66 discovery 2', '0x00ab9890'),
 ('Sweep 32 action-652 callback', '0x00ab94a0'), ('Sweep 32 action-653 callback', '0x00ab95d0'),
 ('Sweep 32 action-653 request guard', '0x00ab6590'),
 ('Sweep 32 action-656 callback', '0x00ab96c0'), ('related weapon-fire predicate', '0x00ab6710'),
 ('weapon-fire action selector', '0x00a52240'), ('weapon-fire request helper', '0x00a495b0'),
 ('damage-sticking selector', '0x00a45d90'), ('damage-sticking continue helper', '0x00a49050'),
 ('damage-sticking fallback helper', '0x00a47840'),
 ('damage-sticking stage-17 helper', '0x00a74aa0'), ('weapon-fire completion helper', '0x00a494e0'),
 ('weapon-fire fallback helper', '0x00a49570'), ('weapon-fire context resolver', '0x00ab6ce0'))

S67_GROUPS = {
    0x00AB2A60: ('Sweep 67 weapon-ready-begin callback', [98, 99, 141, 142, 191, 192, 230, 231]),
    0x00AB2AC0: ('Sweep 67 alternate weapon-ready-begin callback', [171, 260]),
    0x00AB1480: ('Sweep 67 weapon-ready-end callback', [278, 284, 294, 300]),
    0x00AB78E0: ('Sweep 68 weapon-fire callback', [36, 104, 105, 119, 147, 148, 162, 174, 197, 198, 212, 236, 237, 251, 263, 311]),
    0x00AB4250: ('Sweep 68 damage/bound-recovery callback', [580, 581, 582, 584, 591, 592, 596, 597, 637, 642]),
    0x00AB4DA0: ('Sweep 69 water-action continuation callback', [520, 521]),
    0x00AB4E10: ('Sweep 69 water-action threshold callback', [523, 524]),
    0x00AB5250: ('Sweep 70 water-action callback rows 540/541', [540, 541]),
    0x00AB5350: ('Sweep 70 water-action callback rows 542/543', [542, 543]),
    0x00AB7710: ('Sweep 71 motion-ex/gadget completion callback', [25, 28, 467, 469]),
    0x00AB8EB0: ('Sweep 71 weapon-reload callback', [106, 149, 199, 238]),
    0x00AB0FF0: ('Sweep 72 dash-wall-stop callback', [12, 15, 18]),
    0x00AB5610: ('Sweep 72 climb-action callback', [560, 563, 564]),
}

S67_FUNCS = (('Sweep 67 weapon-ready-begin', '0x00ab2a60'),
 ('Sweep 67 alternate weapon-ready-begin', '0x00ab2ac0'),
 ('Sweep 67 weapon-ready-end', '0x00ab1480'), ('Sweep 56 ready-end comparison A', '0x00ab8e10'),
 ('Sweep 56 ready-end comparison B', '0x00ab8e60'),
 ('Sweep 65 ready-loop comparison', '0x00abf370'), ('Sweep 25 ready-loop comparison', '0x00abf570'),
 ('ready-begin context resolver', '0x00a489e0'), ('ready-end context resolver', '0x00a47da0'),
 ('motion-finished maintenance', '0x00a45da0'), ('pose maintenance', '0x00a57ae0'),
 ('Sweep 68 weapon-fire callback', '0x00ab78e0'),
 ('Sweep 68 damage/bound-recovery callback', '0x00ab4250'),
 ('Sweep 69 water-action continuation callback', '0x00ab4da0'),
 ('Sweep 69 water-action threshold callback', '0x00ab4e10'),
 ('Sweep 70 water-action callback rows 540/541', '0x00ab5250'),
 ('Sweep 70 water-action callback rows 542/543', '0x00ab5350'),
 ('Sweep 71 motion-ex/gadget completion callback', '0x00ab7710'),
 ('Sweep 71 weapon-reload callback', '0x00ab8eb0'),
 ('Sweep 72 dash-wall-stop callback', '0x00ab0ff0'),
 ('Sweep 72 climb-action callback', '0x00ab5610'),
 ('Sweep 63 shared action-request helper', '0x00ab5a30'),
 ('Sweep 65 directional-request helper', '0x00ab6360'),
 ('state selector used by directional helper', '0x00a451b0'),
 ('directional request fixed-action route', '0x00a48ca0'),
 ('directional request action selector', '0x00a48d80'),
 ('weapon-reload completion resolver', '0x00a48790'),
 ('weapon-reload context resolver', '0x00a48730'),
 ('Sweep 31 water-event comparator', '0x00ab4eb0'),
 ('Sweep 29 water-action request comparator 535', '0x00ab50c0'),
 ('Sweep 29 water-action request comparator 538', '0x00ab51c0'),
 ('Sweep 29 water completion selector', '0x00ab5450'),
 ('water-action selector helper', '0x00a45d60'), ('water-action request helper', '0x00a47660'),
 ('shared action request helper', '0x00a47700'), ('contextual action command helper', '0x00a596c0'),
 ('contextual spatial action helper', '0x00a684e0'), ('climb action dispatcher', '0x00a47730'),
 ('Sweep 26 damage-lying comparator', '0x00ab45e0'),
 ('Sweep 26 shared damage-reaction comparator', '0x00ab3030'),
 ('Sweep 29 dying-loop comparator', '0x00ab3fb0'),
 ('Sweep 22 prone weapon-fire comparator', '0x00ab8f70'),
 ('Sweep 43 standing-fire comparator', '0x00ab9cc0'),
 ('Sweep 66 weapon-fire comparator', '0x00ab9890'), ('damage-to-lying selector', '0x00a49300'),
 ('damage get-up selector', '0x00a49260'), ('bound-recovery selector', '0x00a492b0'),
 ('motion-ex recovery selector', '0x00a493f0'), ('dying-loop selector', '0x00a49630'),
 ('walk-to-wait recovery selector', '0x00a47840'), ('motion-ex fallback selector', '0x00a49020'),
 ('lying-down fallback selector', '0x00a49050'), ('critical-state predicate', '0x00a532c0'),
 ('mode-1 recovery predicate', '0x00a4a9e0'))


# Sweep 73: two locomotion evaluators with no Ghidra function boundary (raw code only), plus the
# two neighbouring uncovered locomotion evaluators they are best compared with. uPlIntel (ECX)
# request bytes: req[id] = +0x484+id (req[0] wait +0x484, req[9]/[10] dash-turn +0x48d/+0x48e).
S73_GROUPS = {
    0x00AB0FB0: ('Sweep 73 dash-turn hold evaluator (no fn boundary)', [9, 10]),
    0x00AB76D0: ('Sweep 73 back-step evaluator (no fn boundary)', [21, 22, 23]),
    0x00AB7620: ('Sweep 73 comparison: walk variant-1 evaluator', [5]),
    0x00AB7680: ('Sweep 73 comparison: dash-stop evaluator', [11]),
}

S73_FUNCS = (('Sweep 73 comparison: walk variant-1', 'FUN_00ab7620'),
 ('Sweep 73 comparison: dash-stop', 'FUN_00ab7680'), ('walk action-4 evaluator', 'FUN_00ab7590'),
 ('shared request arbiter (req[9]/[10] -> dash turn)', 'FUN_00ab5a30'),
 ('dash-turn dispatcher (action 9 / 10)', 'FUN_00a479b0'), ('fixed action-1 dispatcher', 'FUN_00a47840'),
 ('fixed action-5 dispatcher', 'FUN_00a47920'), ('arbiter gate (+0x5048/+0x504c, ratio<50%)', 'FUN_00a45aa0'),
 ('wait-exit gate (+0x5048, action 5/7, ratio>=20%)', 'FUN_00a45a40'))


# Sweep 74: two previously uncovered animation callbacks for weapon-tame-loop and cover-wall
# weapon-ready-begin actions. Ghidra has no function boundaries; raw bytes/disassembly are pinned.
# Sweep 76: gadget 24/466 and weapon-tame-loop 273/308 callbacks (no Ghidra fn boundaries).
S76_GROUPS = {
    0x00AB1150: ('Sweep 76 gadget request-hold evaluator', [24, 466]),
    0x00AB15B0: ('Sweep 76 weapon-tame-loop fire-pair selector', [273, 308]),
}
S76_HELPERS = (('motion_ex 456 dispatcher', 'FUN_00a49020'), ('plain action dispatcher', 'FUN_00a47700'),
 ('stage-value 0x226/0x227 dispatcher (496/504/35)', 'FUN_00a47ae0'),
 ('pose-maintain + action 427 dispatcher', 'FUN_00a49050'),
 ('fire dispatcher storing recipient+0x4e8c', 'FUN_00a6de00'),
 ('flag selector from player+0x4e68', 'FUN_00a451b0'), ('selected-recipient resolver', 'FUN_00a48790'))

S75_GROUPS = {
    0x00AB4D00: ('Sweep 75 water request-arbiter callback', [518, 532, 550]),
    0x00ABEAA0: ('Sweep 75 cover-wall walk callback', [92, 93, 134, 135]),
}
S75_HELPERS = (('half-turn yaw writer / action dispatcher', 'FUN_00a47660'),
 ('cover ready/aim selector (120 deg facing gate)', 'FUN_00a5a8b0'),
 ('cover loop selector', 'FUN_00a48730'), ('cover hand-change selector', 'FUN_00a48840'),
 ('cover walk selector', 'FUN_00a488e0'), ('cover state predicate', 'FUN_00a45c10'),
 ('cover aim-state helper', 'FUN_00ab6450'))

S74_GROUPS = {
    0x00AB1310: ('Sweep 74 weapon-tame-loop transition evaluator', [276, 282, 292, 298]),
    0x00AB14E0: ('Sweep 74 cover-wall weapon-ready-begin evaluator', [277, 283, 293, 299]),
}
S74_HELPERS = (('flag selector from player+0x4e68', 'FUN_00a451b0'),
 ('selected-recipient resolver', 'FUN_00a48790'), ('plain action dispatcher', 'FUN_00a47700'),
 ('state-copy action dispatcher', 'FUN_00a475f0'),
 ('cover-wall ready-end comparison', 'FUN_00a47da0'))

# Return addresses of the mode-1 FUN_00a4a9e0 calls (CALL rel32 ends here); label = caller.
S25_RECOVERY_SITES = {
    0x00AB2F9B: "FUN_00ab2f70", 0x00AB31BC: "FUN_00ab3030", 0x00AB40D3: "FUN_00ab3fb0",
    0x00AB42C3: "FUN_00ab4250", 0x00AB4351: "FUN_00ab4250", 0x00AB4403: "FUN_00ab4250",
    0x00AB4500: "FUN_00ab44c0", 0x00AB4578: "FUN_00ab44c0", 0x00AB4637: "FUN_00ab45e0",
    0x00AB46B0: "FUN_00ab45e0", 0x00AB66A7: "FUN_00ab6650", 0x00AB91D7: "FUN_00ab9180",
    0x00ABF763: "FUN_00abf710", 0x00ABFA05: "FUN_00abf930", 0x00ABFBA6: "FUN_00abfb20",
    0x00AC1A4A: "FUN_00ac19c0", 0x00AC1BBB: "FUN_00ac1a90",  # 427 ready loop, 428 scoot (same get-up path)
}

def matrix_fields(prefix, chain, base_off=0):
    """12 f32 fields of a 4x4 row-major world matrix (3 axis rows + translation row, w dropped)."""
    return [("%s_%s%s" % (prefix, row, axis), chain, base_off + 0x10 * i + 4 * j, "f32")
            for i, row in enumerate(("x", "y", "z", "t")) for j, axis in enumerate("xyz")]


COVER_ACTIONS = list(range(1, 9)) + list(range(33, 37)) + list(range(60, 301)) + list(range(411, 416)) + list(range(450, 454))
# Actions for drops, landings, sliding down to cover, and climb-ups. Keep the existing traversal
# ranges and add climb actions 556-570 plus the generic fall action 630.
DROP_DOWN_ACTIONS = COVER_ACTIONS + list(range(556, 571)) + [630]
# Full-height wall cover, adjacent transitions, and low-cover destinations for the A-toggle trace.
COVER_WALL_A_ACTIONS = list(range(1, 9)) + list(range(33, 37)) + list(range(60, 105)) + list(range(127, 147)) + list(range(179, 205))
# Standing attack_ex variants plus ready/locomotion context for the melee trace.
# 45-51 = quick-shot chain (LT+RT within 0.30 s), kept so an accidental quick shot is still captured.
STANDING_MELEE_ACTIONS = list(range(1, 9)) + list(range(33, 37)) + list(range(45, 52)) + list(range(370, 411))
# Player layer records: stride 0x140 from L0 id 0x3b4 (id+0x44 weight, +0x48 frame, +0x50 end);
# verified on the prone-turn trace (l0/l2 ids match play_motion layer 0/2 motions).
LAYER_FIELDS = [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("l0_id", 0x3B4, "u16"), ("l0_w", 0x3F8, "f32"), ("l0_frame", 0x3FC, "f32"), ("l0_end", 0x404, "f32"),
                            ("l1_id", 0x4F4, "u16"), ("l1_w", 0x538, "f32"), ("l1_frame", 0x53C, "f32"),
                            ("l2_id", 0x634, "u16"), ("l2_w", 0x678, "f32"), ("l2_frame", 0x67C, "f32"),
                            ("l3_id", 0x774, "u16"), ("l3_w", 0x7B8, "f32"), ("l3_frame", 0x7BC, "f32"),
                            ("l4_id", 0x8B4, "u16"), ("l4_w", 0x8F8, "f32"), ("l4_frame", 0x8FC, "f32"),
                            ("l5_id", 0x9F4, "u16"), ("l5_w", 0xA38, "f32"), ("l5_frame", 0xA3C, "f32"),
                            ("mirror_2f21", 0x2F21, "u8"),
                            ("action_state_4e68", 0x4E68, "x32"), ("action_state_4e78", 0x4E78, "x32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"), ("aim_yaw_4ec0", 0x4EC0, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]

SWEEPS = {
    "1-2": {
        "title": "Sweeps 1-2: action table -> evaluator bridge, requestAction/setAction",
        "steps": [
            ("rows", (33, 34, 36, 50, 51, 381),
             {33: 0x00ABD1D0, 36: 0x00AB78E0, 50: 0x00AB8450, 51: 0x00AB8450, 381: 0x00ABDEC0}),
            ("needles", "FUN_00d02c80", ["param_2 != 0x80000000", "param_2 != 0xffffffff"]),
            ("xrefs", [("requestAction", "0x00a45ef0"), ("setAction", "0x00d02c80")], 3),
            ("disasm", [("action-381 evaluator (no fn boundary)", "0x00abdec0", 24)]),
        ],
    },
    "3-4": {
        "title": "Sweeps 3-4: melee, stamina table, limb IK",
        "steps": [
            ("rows", (338, 381, 382, 383, 384, 411), None, True),
            ("decompile", [("limb IK solver", "FUN_0063c870"), ("deferred stamina charge", "FUN_00a500a0"),
                           ("cPlParam constructor", "FUN_00e05930")]),
            ("call", stamina_initializer, (338, 381, 382, 383, 384, 411)),
        ],
    },
    "5-6": {
        "title": "Sweeps 5-6: stamina regen and damage/hit pipeline",
        "steps": [
            ("decompile", S5_6_FUNCS),
            ("disasm", [("applyDamage entry (inside fn, no boundary)", "0x00a63570", 80)]),
        ],
    },
    "7-8": {
        "title": "Sweeps 7-8: enemy reaction selectors, weapon modes, locomotion FSM/tables",
        "steps": [
            ("decompile", S7_FUNCS),
            ("decompile", S8_FUNCS),
            ("struct", "Sweep 7 J'avo lookup", 0x0153E644, "<12i"),
            *[("struct", "Sweep 8 locomotion %s (12 rows x 4)" % label, int(address, 16), "<48I", 4)
              for label, address in S8_LOCO_TABLES],
        ],
    },
    "9-10": {
        "title": "Sweeps 9-10: input/intent, options, co-op replication, pad macros, event handoff",
        "steps": [
            ("decompile", S9_FUNCS),
            ("decompile", S10_FUNCS),
            ("call", macro_snapshots),
        ],
    },
    "11-12": {
        "title": "Sweeps 11-12: strafe/cover/dash selectors, sPlayer/cPlParam, melee combo",
        "steps": [
            ("decompile", S11_FUNCS),
            ("decompile", S12_FUNCS),
            *[("struct", label, int(address, 16), "<%dH" % (size // 2)) for label, address, size in S11_TABLES],
            ("disasm", S11_DISASM),
        ],
    },
    "13-14": {
        "title": "Sweeps 13-14: locomotion parent (13 is viewer-side) and cover/scene macro gating",
        "steps": [
            ("note", "Sweep 13 was a viewer-side correction; these are its native Sweep 8 parents."),
            ("decompile", S13_FUNCS),
            ("decompile", S14_FUNCS),
            ("call", object_keys),
            ("xrefs", [("cover-state dispatcher", "FUN_00dad0e0")], 12, True),
            ("xrefs", [("cover-side setter", "FUN_00a73de0")]),
        ],
    },
    "25-26": {
        "title": "Sweeps 25-26: lying-down/damage callbacks, get-up selector, +0x4f68/+0x301c flow",
        "steps": [
            ("groups", {
                0x00ABF570: ("Sweep 25 cover-loop evaluator", [172, 261]),
                0x00ABF710: ("Sweep 25 go-lying-down callback", [419, 420, 421, 422]),
                0x00AB45E0: ("Sweep 26 damage-lying evaluator", [588, 590]),
                0x00AB3030: ("Sweep 26 shared damage evaluator",
                             [585, 586, 593, 594, 595, 602, 603, 604, *range(614, 628), 643, 644, 647, 648, 686, 687]),
            }, True),
            ("bytes", "FUN_00abf710 ends RET 0x4 before FUN_00abf930", 0x00ABF928, b"\xc2\x04\x00"),
            ("search", S25_QUERIES),
            ("decompile", S25_FUNCS),
            ("disasm", S25_DISASM + (("mode-1 recovery predicate", "0x00a4a9e0", 48),)),
            ("xrefs", [(n, n) for n in ("FUN_00a4a9e0", "FUN_00ab2f70", "FUN_00abf710", "FUN_00a5ae10",
                                         "FUN_00acb940", "FUN_00ace590", "FUN_00a76690", "FUN_0129b6b0",
                                         "FUN_0129c340", "FUN_00fdadb0", "FUN_00fdc680", "FUN_00530570")], 40),
        ],
        "trace": {
            "prompt": "Aim-held slide into prone, release Aim to get up (once with stick released, once "
                      "holding the left stick fully -> expect 446 then 447). No damage. Menu exit.",
            "probes": [
                {"kind": "returns", "label": "mode-1 recovery predicate FUN_00a4a9e0",
                 "fn": 0x00A4A9E0, "arg1_byte": 1, "sites": S25_RECOVERY_SITES},
                *({"kind": "at", "label": "get-up selector -> %d" % action, "pc": pc,
                   "actions": [427, 428], "tag": {"getup_action": action}}
                  for pc, action in ((0x00A5AE53, 449), (0x00A5AE5B, 448),
                                     (0x00A5AE78, 447), (0x00A5AE80, 446))),
            ],
        },
    },
    "77": {
        "title": "Sweep 77: ready-loop 309/313, weapon/wepmode-change 39/41, ready-begin 317, lying-down 481, gunemp-cover 493",
        "steps": [
            ("note", "Five undiscovered callback bodies decoded from disasm (no function boundary in Ghidra; "
                     "see scripts/ghidra/create_callback_functions.py Sweep77). 0x00ab18f0 (309/313) has no "
                     "bit-28 path: req[34] -> 310/314 (bit4), else req[36] -> pose maintenance, else "
                     "player+0x4f8c vs [0x017d0468]+0xdc picks 311/315 vs 312/316 via FUN_00a47f80. "
                     "0x00abdbd0 (39/41) arbitrates req[38] > req[41] > req[37] > req[36] after skipping "
                     "when (FUN_00a44340 in 0x112/0x117 and +0xf58==0x29) or +0x4f4c>0. 0x00ab19c0 (317) "
                     "req[34]==0 -> 319, else FUN_00a5b880 -> 0x15b/0x188, then req[411]/420/421/422, then "
                     "bit28 -> FUN_00a480b0 -> 318. 0x00ab3bb0 (481): req[34] -> FUN_00a49050 -> 427, else "
                     "FUN_00a4a9e0(1)==1 -> FUN_00a5ae10 -> 446/447/448/449 by +0xf10 and bit2, else bare "
                     "ret. 0x00ab4a10 (493): req[33] -> FUN_00a59740 (494/502/33), else req[37] -> "
                     "FUN_00a59870, else ret."),
            ("groups", {0x00AB18F0: ("weapon-ready-loop 309/313", [309, 313]),
                        0x00ABDBD0: ("weapon/wepmode-change 39/41", [39, 41]),
                        0x00AB19C0: ("weapon-ready-begin 317", [317]),
                        0x00AB3BB0: ("lying-down motion_ex 481", [481]),
                        0x00AB4A10: ("gunemp-cover motion_ex 493", [493])}),
            ("disasm", [("0x00ab18f0", 90), ("0x00ab3bb0", 40), ("0x00ab4a10", 40)]),
        ],
        "trace": {
            "prompt": "Quiet area with one weak enemy, handgun + a second weapon, no partner nearby. "
                      "(1) T1-then-stand: hold Aim for 5 s doing nothing, release Aim, stand still 3 s - three times. "
                      "(2) Aim, fire one shot, keep aiming 3 s, release - twice (this is the req[36] vs req[34] split). "
                      "(3) Aim, fire one shot, release Aim immediately (the +0x4f8c vs cfg+0xdc split that picks "
                      "weapon_fire 311/315 vs piers_canon_fire 312/316). "
                      "(4) Weapon swap three times while aiming, once mid-reload, once with no aim (rows 39/41 vs 38/40). "
                      "(5) Let the enemy knock you down and stay lying for 5 s, then get up (row 481 -> 427); do it twice, "
                      "once mashing the movement stick while down (the FUN_00a4a9e0 gate). "
                      "(6) If reachable: enter the bike or the stage cannon (rows 493/494/502) and press Reload/mode change there. "
                      "Keep 3 s of stillness after every transition; exit via the menu, do not force-kill.",
            "probes": [
                # 0x00ab18f0 (rows 309/313): ESI=player, ECX=intel on both sides of the first gate.
                {"kind": "at", "label": "ready-loop 309/313 fire held", "pc": 0x00AB18FE, "this": "esi",
                 "log": "changes", "actions": [309, 313],
                 "fields": [("req34", "ecx", 0x4A6, "u8"), ("req36", "ecx", 0x4A8, "u8")]},
                {"kind": "at", "label": "ready-loop 309/313 aim released -> motion_ex 310/314", "pc": 0x00AB194E,
                 "this": "esi", "log": "changes", "actions": [309, 313],
                 "fields": [("req36", "ecx", 0x4A8, "u8")]},
                {"kind": "at", "label": "ready-loop 309/313 cannon split", "pc": 0x00AB1964, "this": "esi",
                 "log": "changes", "actions": [309, 313],
                 "fields": [("f_4f8c", 0x4F8C, "f32"), ("cfg_dc", ("abs", 0x017D0468), 0xDC, "f32")]},
                # 0x00abdbd0 (rows 39/41): ESI=player, EDI=intel from 0x00abdbdd on.
                {"kind": "at", "label": "change 39/41 pre-arbitration", "pc": 0x00ABDBDF, "this": "esi",
                 "log": "changes", "actions": [39, 41],
                 "fields": [("req36", "edi", 0x4A8, "u8"), ("req37", "edi", 0x4A9, "u8"),
                            ("req38", "edi", 0x4AA, "u8"), ("req41", "edi", 0x4AD, "u8"),
                            ("fire_timer_4f4c", 0x4F4C, "f32"), ("w_13a1", 0x13A1, "x32")]},
                # 0x00ab19c0 (row 317): ESI=player, ECX=intel.
                {"kind": "at", "label": "ready-begin 317 entry", "pc": 0x00AB19C8, "this": "esi",
                 "log": "changes", "actions": [317],
                 "fields": [("req34", "ecx", 0x4A6, "u8"), ("req36", "ecx", 0x4A8, "u8"),
                            ("fire_timer_4f4c", 0x4F4C, "f32"), ("req411", "ecx", 0x61F, "u8"),
                            ("req420", "ecx", 0x628, "u8"), ("req421", "ecx", 0x629, "u8"),
                            ("req422", "ecx", 0x62A, "u8")]},
                # 0x00ab3bb0 (row 481): both arms pass 0x00ab3bbc with ESI=player, ECX=intel.
                {"kind": "at", "label": "lying-down 481 entry", "pc": 0x00AB3BBC, "this": "esi",
                 "log": "changes", "actions": [481],
                 "fields": [("req34", "ecx", 0x4A6, "u8"), ("w_f10", 0x0F10, "u16"),
                            ("w_13a1", 0x13A1, "x32")]},
                # 0x00ab4a10 (row 493): the two request arms load ESI at different points.
                {"kind": "at", "label": "gunemp-cover 493 req[33] arm", "pc": 0x00AB4A21, "this": "esi",
                 "log": "changes", "actions": [493],
                 "fields": [("req37", "ecx", 0x4A9, "u8"), ("w_13a1", 0x13A1, "x32")]},
                {"kind": "at", "label": "gunemp-cover 493 req[37] arm", "pc": 0x00AB4A53, "this": "esi",
                 "log": "changes", "actions": [493],
                 "fields": [("w_13a1", 0x13A1, "x32")]},
                # Row map, unfiltered: any action row that plays a clip lands here with its layer/id, and the
                # per-record context already carries action_f58. The last knockdown run recorded NOTHING at all,
                # so the mercs down state is provably not one of the rows above; this probe names it instead of
                # guessing at another row filter. "changes" keeps it bounded (deduped tuples).
                {"kind": "at", "label": "play_motion unfiltered row map", "pc": 0x00A57490, "this": "ecx",
                 "log": "changes",
                 "fields": [("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("blend", "esp", 12, "f32"), ("speed", "esp", 20, "f32")]},
                # Which clip each of these actions actually plays: playMotion entry, ECX=player, args on stack.
                # 427 (lying loop), 435/446-449 (get-up picks) and the damage rows are here because the 481
                # exit is their entry: a knockdown that skips 481 must still leave its clips in the record.
                {"kind": "at", "label": "play_motion for the five groups", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "actions": [39, 41, 309, 313, 317, 481, 493,
                             427, 435, 446, 447, 448, 449,
                             302, 303, 304, 305, 306],
                 "fields": [("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("blend", "esp", 12, "f32"), ("start", "esp", 16, "f32"),
                            ("speed", "esp", 20, "f32")]},
            ],
        },
    },
    "76": {
        "title": "Sweep 76: gadget 24/466 request hold and weapon-tame-loop 273/308 fire-pair selector",
        "steps": [
            ("note", "Discovery 1: gadget callback 0x00ab1150 (rows 24/466) holds while req[24] (+0x49c) is "
                     "set; once clear it exits immediately (no bit28 gate): +0x4e68 bit4 -> FUN_00a49020 "
                     "(motion_ex 456), else FUN_00a47700 -> action 25. Discovery 2: weapon-tame-loop "
                     "0x00ab15b0 (rows 273/308): +0x4a6==0 -> bits12/13 FUN_00a48790, bit4 -> 427, else "
                     "FUN_00a47ae0; +0x4a6!=0 and no bit4/12/13 -> req[85]/[127]/[411]/[421]/[422] chain. "
                     "Then layer-2 frame +0x67c >= 21.0 (DAT_01518708) and not (+0x4e78 b11 & +0x4e74 b5) "
                     "-> switch on player+0xf58-273: 273 -> 271/272 via FUN_00a6de00, 308 -> 306/307 via "
                     "FUN_00a47700; higher id when DAT_017d0468+0xd8 <= player+0x4f8c. Pose maintenance "
                     "always follows. Unknown: request producers, clips, timing."),
            ("groups", S76_GROUPS),
            ("bytes", "gadget callback body", 0x00AB1150, bytes.fromhex(
                "80b99c04000000754c0f57c0568b7424088b86684e000051c1e804f30f1104248bce6a00a80174186a00e8e14bf9ff0f"
                "b6c85156e8977ef9ff83c4145ec204006a19e8c94bf9ff0fb6d05256e85f65f9ff83c4145ec20400")),
            ("bytes", "weapon-tame-loop callback body", 0x00AB15B0, bytes.fromhex(
                "53568b74240c8b9e580f00008b86684e0000578bf980bfa604000000756c0f57c051f30f1104248bce6a00a900300000"
                "74226a03e8c73bf9ff508bcee86f47f9ff0fb6c05056e89571f9ff83c4145f5e5bc204006a00a8107418e85147f9ff0f"
                "b6c85156e8377af9ff83c4145f5e5bc20400e83947f9ff0fb6d05256e8af64f9ff83c4145f5e5bc20400a9003000000f"
                "8504010000a8100f85fc00000080bfd90400000074270f57c051f30f1104246a006a048bcee8f646f9ff0fb6c05056e8"
                "6c6efbff83c4145f5e5bc204006a168bcee89a9bf9ff80bf030500000074270f57c051f30f1104246a006a088bcee8bd"
                "46f9ff0fb6c85156e8336efbff83c4145f5e5bc2040080bf1f06000000742a0f57c051f30f1104246a0068800000008b"
                "cee88a46f9ff0fb6d05256e8b097faff83c4145f5e5bc2040080bf290600000074270f57c051f30f1104246a006a048b"
                "cee85a46f9ff0fb6c05056e87076f9ff83c4145f5e5bc2040080bf2a0600000074270f57c051f30f1104246a006a088b"
                "cee82a46f9ff0fb6c85156e84076f9ff83c4145f5e5bc20400f30f10867c0600000f2f05088751010f822f0100008b96"
                "784e0000c1ea0bf6c20174118b86744e0000c1e805a8010f85100100008b0d68047d01f30f10868c4f000033c00f2f81"
                "d80000007205b8010000008d8beffeffff83f9230f87e30000000fb691c818ab00ff2495a418ab000f57c051f30f1104"
                "246a00050f010000508bcee89045f9ff0fb6c05056e826c6fbffe9ab0000000512010000e9840000000f57c051f30f11"
                "04246a000518010000508bcee85f45f9ff0fb6d052eb7d0f57c051f30f1104246a00051f010000508bcee84145f9ff0f"
                "b6c050eb5f0522010000eb410f57c051f30f1104246a000528010000508bcee81c45f9ff0fb6d052eb3a0f57c051f30f"
                "1104246a00052f010000508bcee8fe44f9ff0fb6c050eb1c05320100000f57c051f30f1104246a00508bcee8e044f9ff"
                "0fb6c85156e8765ef9ff83c4148bcee80c45f9ff8bcee84562faff5f5e5bc20400")),
            ("bytes", "weapon-tame-loop switch: 9 targets + index[player+0xf58-273]", 0x00AB18A4, bytes.fromhex(
                "b817ab00df17ab00e917ab000718ab002518ab002c18ab004a18ab006818ab008d18ab00"
                "000808080801080808080802080808080308080808040808080808050808080806080807")),
            ("bytes", "layer-2 frame threshold DAT_01518708 = 21.0f", 0x01518708, bytes.fromhex("0000a841")),
            ("disasm", [("gadget callback", "0x00ab1150", 25)]),
            ("xrefs", [("gadget callback slots", "0x00ab1150"),
                       ("weapon-tame-loop callback slots", "0x00ab15b0")], 8),
            ("decompile", S76_HELPERS),
        ],
    },
    "75": {
        "title": "Sweep 75: water request arbiter 518/532/550 and cover-wall walk 92/93/134/135",
        "steps": [
            ("note", "Discovery 1: water callback 0x00ab4d00 (rows 518/532/550) is an ungated priority "
                     "arbiter req[520]>req[526]>req[527] -> actions 520/526/527, else stay; no event31 gate "
                     "and no bit28 fallthrough (contrast Sweep 31 FUN_00ab4eb0). FUN_00a47660 sets recipient "
                     "+0x4ec0 target yaw = facing +/-3.1241395 rad for 526/527 (half turns). Discovery 2: "
                     "cover-wall walk 0x00abeaa0 is fully request-held: own-direction request stays, opposite "
                     "request -> hand_type_change 91/133, none -> cover loop 87/129; no bit28 check. Ready "
                     "requests route through FUN_00a5a8b0 (120 deg facing gate -> 170/171, else 33; "
                     "+0x4e74 bit5 -> FUN_00a47da0). Unknown: request producers, clips, timing. No fn boundaries."),
            ("groups", S75_GROUPS),
            ("bytes", "water request-arbiter callback body", 0x00AB4D00, bytes.fromhex(
                "80b98c0600000056742c0f57c08b74240851f30f1104246a0068080200008bcee83b10f9ff0fb6c05056e83129f9ff83"
                "c4145ec2040080b99206000000742c0f57c08b74240851f30f1104246a00680e0200008bcee80610f9ff0fb6c85156e8"
                "fc28f9ff83c4145ec2040080b9930600000074280f57c08b74240851f30f1104246a00680f0200008bcee8d10ff9ff0f"
                "b6d05256e8c728f9ff83c4145ec20400")),
            ("bytes", "cover-wall walk callback body", 0x00ABEAA0, bytes.fromhex(
                "53568b74240c8b9e580f000057568bf9e84bb4ffff3c010f843204000080bfaa04000000742f0f57c051f30f1104246a"
                "006a038bcee8d666f8ff508bcee87e72f8ff0fb6c05056e824b1f9ff83c4145f5e5bc2040080bfac04000000742f0f57"
                "c051f30f1104246a006a038bcee89e66f8ff508bcee84672f8ff0fb6c85156e84c57fbff83c4145f5e5bc2040080bfa9"
                "04000000742f0f57c051f30f1104246a006a038bcee86666f8ff508bcee80e72f8ff0fb6d05256e814adf9ff83c4145f"
                "5e5bc2040080bfbc04000000742f0f57c051f30f1104246a006a038bcee82e66f8ff508bcee8d671f8ff0fb6c05056e8"
                "bcb7f9ff83c4145f5e5bc204006a01568bcfe8b977ffff3c010f844003000080be745000000074648bcee85170f8ff3c"
                "017559568bcfe88578ffff84c00f851c0300006a038bcee8d465f8ffa8040f84e701000080bfa60400000075620f57c0"
                "51f30f1104246a006a038bcee8af65f8ff508bcee85771f8ff0fb6d05256e87d9bf8ff83c4145f5e5bc2040080bf2e05"
                "00000074ae0f57c051f30f1104246a0068081800008bcee82471f8ff0fb6c85156e86abcf9ff83c4145f5e5bc2040080"
                "bfdc04000000742f0f57c051f30f1104246a006a038bcee84465f8ff508bcee8ec70f8ff0fb6c05056e892baf9ff83c4"
                "145f5e5bc2040080bfe604000000740f0f57c051f30f1104246a006a05eb9680bfe70400000074270f57c051f30f1104"
                "246a006a068bcee8a470f8ff0fb6d05256e8eabbf9ff83c4145f5e5bc204008b86684e0000c1e813a801754680be7450"
                "000000743d8bcee8246ff8ff84c075320f57c051f30f1104246a006a028bcee8ac64f8ff83c808508bcee85170f8ff0f"
                "b6c85156e8c79bf8ff83c4145f5e5bc204008a8fe004000084c9742f83fb5c742a0f57c051f30f1104246a0068050002"
                "008bcee81870f8ff0fb6d05256e8ee9af8ff83c4145f5e5bc204008a87e104000084c0742f83fb5d742a0f57c051f30f"
                "1104246a0068060002008bcee8df6ff8ff0fb6c05056e8b59af8ff83c4145f5e5bc2040084c90f855301000084c00f85"
                "4b0100000f57c051f30f1104246a006a048bcee8a86ff8ff0fb6c85156e86e99f8ff83c4145f5e5bc2040080bfa60400"
                "00000f8415feffff80bf06050000000f8573feffff80bf2f0500000074150f57c051f30f1104246a006808080000e932"
                "feffff80bf110500000074270f57c051f30f1104246a006a098bcee8406ff8ff0fb6d05256e886baf9ff83c4145f5e5b"
                "c2040080bf120500000074270f57c051f30f1104246a006a0a8bcee8106ff8ff0fb6c05056e856baf9ff83c4145f5e5b"
                "c204008a8f0a05000084c9743281fb86000000742a0f57c051f30f1104246a0068090002008bcee8d46ef8ff0fb6c851"
                "56e8aa99f8ff83c4145f5e5bc204008a870b05000084c0741d81fb8700000074150f57c051f30f1104246a00680a0002"
                "00e97bfeffff84c9752584c075210f57c051f30f1104246a006a088bcee87e6ef8ff0fb6c05056e84498f8ff83c4145f"
                "5e5bc20400")),
            ("disasm", [("water request-arbiter callback", "0x00ab4d00", 50),
                        ("cover-wall walk callback", "0x00abeaa0", 200)]),
            ("xrefs", [("water callback slots", "0x00ab4d00"),
                       ("cover-wall walk callback slots", "0x00abeaa0")], 8),
            ("decompile", S75_HELPERS),
        ],
    },
    "74": {
        "title": "Sweep 74: weapon-tame-loop and cover-wall weapon-ready-begin transition selectors",
        "steps": [
            ("note", "Discovery 1: weapon-tame-loop rows 276/282/292/298 share a callback whose completion "
                     "handoff requires both +0x4e78 bit 11 and +0x4e74 bit 5; priority is +0x4e68 bit 12, "
                     "then bit 19, else. Without that pair, the bit-12/bit-19 destination branch runs even "
                     "before completion. Discovery 2: cover-wall weapon-ready-begin rows 277/283/293/299 "
                     "use the same bit-12/bit-19 priority but only at bit-28 completion, with no pair gate; "
                     "otherwise they maintain pose. The +0x4a6 byte-zero route in both callbacks uses the "
                     "shared flag/recipient resolver. Unknown: semantic producers of these bits, exact clips, "
                     "and in-game timing. Callback bodies lack Ghidra function boundaries."),
            ("groups", S74_GROUPS),
            ("bytes", "weapon-tame-loop callback body", 0x00AB1310, bytes.fromhex(
                "80b9a604000000568b742408752d0f57c051f30f1104246a006a038bcee87e3ef9ff508bcee8264af9ff"
                "0fb6c05056e84c74f9ff83c4145ec204008b8e784e0000c1e90bf6c1010f84a30000008b96744e0000c1ea05"
                "f6c2010f84910000008b86684e00008bc8c1e91cf6c101746f0f57c08bd051c1ea0cf30f1104248bce6a00"
                "f6c201741b6816010000e8c049f9ff0fb6c05056e84662f9ff83c4145ec20400c1e813a801741b682c010000"
                "e89e49f9ff0fb6c85156e82462f9ff83c4145ec20400681c010000e88349f9ff0fb6d05256e80962f9ff83c414"
                "5ec204008bcee8ab49f9ff8bcee8e466faff5ec204008b86684e00000f57c08bc8c1e90c51f30f110424f6c101"
                "6a008bce741b6812010000e83949f9ff0fb6d05256e8cf62f9ff83c4145ec20400c1e813a801741b6828010000"
                "e81749f9ff0fb6c05056e8ad62f9ff83c4145ec204006818010000e8fc48f9ff0fb6c85156e89262f9ff83c4145ec20400")),
            ("bytes", "cover-wall weapon-ready-begin callback body", 0x00AB14E0, bytes.fromhex(
                "80b9a604000000568b742408752d0f57c051f30f1104246a006a038bcee8ae3cf9ff508bcee85648f9ff"
                "0fb6c05056e87c72f9ff83c4145ec204008b86684e00008bc8c1e91cf6c101746f0f57c08bd051c1ea0c"
                "f30f1104248bce6a00f6c201741b6813010000e81448f9ff0fb6c05056e8aa61f9ff83c4145ec20400"
                "c1e813a801741b6829010000e8f247f9ff0fb6c85156e88861f9ff83c4145ec204006819010000e8d747f9ff"
                "0fb6d05256e86d61f9ff83c4145ec204008bcee8ff47f9ff8bcee83865faff5ec20400")),
            ("disasm", [("weapon-tame-loop callback", "0x00ab1310", 100),
                        ("cover-wall weapon-ready-begin callback", "0x00ab14e0", 65)]),
            ("xrefs", [("weapon-tame-loop callback slots", "0x00ab1310"),
                       ("cover-wall ready-begin callback slots", "0x00ab14e0")], 8),
            ("decompile", S74_HELPERS),
        ],
    },
    "64-65": {"title": "Sweeps 64-65: weapon change/ready-loop/lying-turn callbacks",
              "steps": [("groups", S64_GROUPS), ("decompile", S64_FUNCS)]},
    "66": {"title": "Sweep 66: damage-sticking-end and weapon-fire callbacks (+ Sweep 32 paths)",
           "steps": [("groups", S66_GROUPS), ("decompile", S66_FUNCS)]},
    "67-72": {"title": "Sweeps 67-72: weapon-ready, fire, damage-bound, water, reload, dash-stop, climb callbacks",
              "steps": [("groups", S67_GROUPS), ("decompile", S67_FUNCS)]},
    "73": {
        "title": "Sweep 73: dash-turn 9/10 and back-step 21-23 evaluators (raw, no fn boundary) vs walk 5 / dash-stop 11",
        "steps": [
            ("note", "Discovery 1: dash turn 9/10 has no completion (bit28) gate and no request arbiter; "
                     "it holds while req[9] or req[10] is set and exits to action 1 the moment both clear. "
                     "Discovery 2: back-step 21-23 runs the shared arbiter FUN_00ab5a30, then req[0] -> action 1, "
                     "with neither FUN_00a45aa0 nor FUN_00a45a40 gating (walk 5 / dash-stop 11 use both). "
                     "Both bodies lack Ghidra functions: pinned by bytes, see scripts/ghidra/create_callback_functions.py."),
            ("groups", S73_GROUPS),
            ("bytes", "dash-turn body: req[9]||req[10] -> RET; else FUN_00a47840(action 1)", 0x00AB0FB0, bytes.fromhex(
                "80b98d04000000753080b98e0400000075270f57c0568b74240851f30f1104246a006a008bcee8854df9ff"
                "0fb6c05056e85b68f9ff83c4145ec20400")),
            ("bytes", "back-step body: FUN_00ab5a30 || !req[0] -> RET; else FUN_00a47840(action 1)", 0x00AB76D0, bytes.fromhex(
                "56578b7c240c578bf1e852e3ffff84c0752938868404000074210f57c051f30f1104246a006a008bcfe862e6f8ff"
                "0fb6c05057e83801f9ff83c4145f5ec20400")),
            # 9/10 ABI follow-up (2026-10-16): FUN_00590b00 is callee-cleanup (ret 4), so FUN_00a479b0's
            # `cmp [esp+0xc],0` reads the caller's 3rd arg = constant 1 (req[9]) / 2 (req[10]); both are
            # nonzero, so both arbiter paths request action 10. Action 9 is never requested here.
            ("bytes", "FUN_00a479b0: arg3==0 -> action 9 else 10 (after ret-4 FUN_00590b00)", 0x00A479B0, bytes.fromhex(
                "8b4424088b0d68047d0150e84091b4ff8bc885c97420837c240c008b118b82b80000006a006aff6a006a0075056a09ff"
                "d0c36a0affd0c3")),
            ("bytes", "FUN_00590b00 first exit is ret 4 (callee pops its one stack arg)", 0x00590B0B, bytes.fromhex("c20400")),
            ("bytes", "arbiter req[9]/req[10] callsites: push 0.0f,0,1|2; FUN_00a45d60; push sel,player; call; add esp,0x14",
             0x00AB5E3F, bytes.fromhex(
                "80bb8d04000000742e83ff0974290f57c051f30f1104246a006a018bcee8fffef8ff0fb6c05056e8451bf9ff83c4145f"
                "5eb0015bc2040080bb8e04000000742e83ff0a74290f57c051f30f1104246a006a028bcee8c8fef8ff0fb6c85156e80e"
                "1bf9ff83c4145f5eb0015bc2")),
            ("needles", "FUN_00a47840", ["(1,0,0,0xffffffff,0)"]),
            ("needles", "FUN_00a479b0", ["(9,0,0,0xffffffff,0)", "(10,0,0,0xffffffff,0)"]),
            ("needles", "FUN_00ab5a30", ["param_1 + 0x48d", "param_1 + 0x48e", "FUN_00a479b0"]),
            ("needles", "FUN_00ab7620", ["FUN_00a45aa0", "param_1 + 0x484", "FUN_00a45a40"]),
            ("disasm", [("dash-turn evaluator", "0x00ab0fb0", 19), ("back-step evaluator", "0x00ab76d0", 21)]),
            ("decompile", S73_FUNCS),
        ],
        "trace": {
            "prompt": "Dash (sprint), flick the stick back to trigger a dash turn and release the stick at once; "
                      "then do a back-step (quick turn/back input) from standing and release. "
                      "Expect each exit with flags_4e68 bit28 possibly clear (dash turn is not completion-gated).",
            "probes": [
                {"kind": "at", "label": "dash-turn exit -> action 1", "pc": 0x00AB0FD4, "this": "esi",
                 "actions": [9, 10], "fields": [("req9", "ecx", 0x48D, "u8"), ("req10", "ecx", 0x48E, "u8")],
                 "tag": {"exit_action": 1}},
                {"kind": "at", "label": "back-step exit -> action 1", "pc": 0x00AB76F7, "this": "edi",
                 "actions": [21, 22, 23], "fields": [("req0", "esi", 0x484, "u8")], "tag": {"exit_action": 1}},
            ],
        },
    },
    "21-src": {
        "title": "Sweep 73 follow-up: req[21] back-step decision site in the request producer FUN_00ac1c00",
        "steps": [
            ("note", "Static (objdump, 2026-10-16): FUN_00ac1c00 keeps EDI = uPlIntel+0x480 (req[i] = [edi+i+4]; "
                     "cf. push 0x15 / [edi+0x19], push 0x19f / [edi+0x1a3], push 8 / [edi+0xc]) and EBX = player. "
                     "req[21] is written only at 0x00ac4c8a: [esp+0x38] = [esp+0x24] & 0x4000 (logical dash/run "
                     "button, also set by logical 0x2 at 0x00ac20a5), FUN_00a4a6a0(0) == 0, stick sector "
                     "[esp+0x30] == 2 (rear: |stick angle [esp+0x90]| > cfg+0x60, set at 0x00ac46cb; sectors "
                     "1 front < cfg+0x5c, 4/8 sides; only when stick magnitude [esp+0x50] >= cfg+0x154), then the "
                     "action gate FUN_00a447b0(21)&0x10 || vt+0x1f0() >= FUN_00a44780(21)."),
            ("bytes", "req[21] store: mov byte [edi+0x19],1", 0x00AC4C8A, bytes.fromhex("c6471901")),
            ("bytes", "rear sector store: mov dword [esp+0x30],2", 0x00AC46CB, bytes.fromhex("c744243002000000")),
        ],
        "trace": {
            # Re-scoped 2026-10-16 (GHIDRA_PLAN_ACTION21_SPIN.md step 4): every req[21] store, every action-21
            # update frame, every requestAction. Facing = player quaternion +0x60..+0x6c (x,y,z,w; static
            # [C]: FUN_00fa64d0 reads it, FUN_00fa7f00/FUN_00fa5880 write it; euler order int at +0x48).
            # cam_yaw = player+0x4e9c, degrees, written each frame at 0x00ac404d from the camera matrix of the
            # +0x3324 object. stick_4e98 = raw pad StickDirL (deg, camera-relative) latched at 0x00ac285a.
            "prompt": "Quiet area, no enemies. Gunshot marker (aim, fire, release aim), wait ~3 s. "
                      "Stand still, hold the left stick straight back and tap L3 once, release everything, wait ~5 s. "
                      "Repeat 3 times (new gunshot marker each time). Note which attempt visibly spins and whether "
                      "the camera, the character, or both turned. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "req[21] write FUN_00ac1c00", "pc": 0x00AC4C8A, "this": "ebx",
                 "log": "every",
                 "fields": [("buttons_24", "esp", 0x24, "x32"), ("buttons_20", "esp", 0x20, "x32"),
                            ("stick_angle", "esp", 0x90, "f32"), ("stick_mag", "esp", 0x50, "f32"),
                            ("sector", "esp", 0x30, "u32"), ("stick_rel_body", "esp", 0x10, "f32"),
                            ("cam_yaw", 0x4E9C, "f32"), ("euler_order", 0x48, "u32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32")]},
                # FUN_00db32d0 = cPlAction_pl_act_back update (vtable 0x16b3004 +0x1c); 0x00db33bc is after the
                # optional 30 deg/s stick steer (FUN_00fa7f00), ESI = player. Hit only while action 21 runs.
                {"kind": "at", "label": "action21 update FUN_00db32d0", "pc": 0x00DB33BC, "this": "esi",
                 "log": "every",
                 "fields": [("frame_started", "edi", 0x14, "u8"), ("stick_4e98", 0x4E98, "f32"),
                            ("cam_yaw", 0x4E9C, "f32"), ("euler_order", 0x48, "u32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32")]},
            ],
        },
    },
    "20-415": {
        "title": "Sweeps 20/73 follow-up: log every player action request (who asked, from which action) to classify the stick-back+L3 spin",
        "steps": [
            ("note", "Generic transition logger for live tests. uPlayer::requestAction FUN_00a45ef0 is __thiscall "
                     "(ECX=player, [esp]=caller return PC, [esp+4]=requested action, [esp+8]=arg2); action_f58 at "
                     "entry is the PREVIOUS action. Slide-family entry FUN_00a5ae90 is cdecl (arg1, selector, flags; "
                     "flags 0x20000 -> 415 sliding turn, 0x80 -> 413) with 16 callers incl. slide evaluator "
                     "FUN_00abf930 (0x00abfa74) and arbiter FUN_00ab5a30 (0x00ab5f0d/0x00ab5f36); its return PC "
                     "names the caller. Both probes use log=changes so repeated trials keep their timestamps."),
            ("bytes", "FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx (thiscall)", 0x00A45EF0, bytes.fromhex("5356578bf9")),
            ("bytes", "FUN_00a5ae90 entry: push ebp; mov ebp,esp; and esp,-16; mov eax,[ebp+0xc]", 0x00A5AE90,
             bytes.fromhex("558bec83e4f08b450c")),
            ("xrefs", [("slide-family entry", "FUN_00a5ae90")], 16, True),
        ],
        "trace": {
            "prompt": "Note the clock time before each trial; ~5 s apart, no damage. "
                      "T1 stand still, hold stick back, click L3, let go. "
                      "T2 stand still, click L3 first, then pull stick back. "
                      "T3 sprint forward, pull stick back + click L3. "
                      "T4 sprint, slide, pull stick back during the slide (known slide turn 415, control). "
                      "Write down which trials spun the camera. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"),
                            # uCoord: pos +0x50/54/58 (CE teleporter), quat +0x60..+0x6c (x,y,z,w; unverified)
                            ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32")]},
                {"kind": "at", "label": "slide-family entry FUN_00a5ae90", "pc": 0x00A5AE90, "this": None,
                 "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("arg1", "esp", 4, "x32"), ("selector", "esp", 8, "u32"),
                            ("slide_flags", "esp", 12, "x32")]},
            ],
        },
    },
    "slide-motion": {
        "title": "Slide 1:1 capture: per-frame player pose, motion frame and camera matrix through 8 -> 411 -> 415/427 -> 446",
        "steps": [
            ("note", "Static (objdump, 2026-10-17): FUN_00ac1c00 (request producer, runs once per player frame, "
                     "EBX = player) latches StickDirL into +0x4e98 at 0x00ac28cc, then loads the camera object "
                     "[ebx+0x3324] (skips to 0x00ac4055 if null) and calls its vt+0x48 with out = esp+0x2f0. "
                     "0x00ac28f2 (mov ecx,eax) is right after: EAX = 4x4 float matrix the code then inverts "
                     "(0x00ac3d80..) and turns into cam_yaw +0x4e9c (atan2 * 57.29, store 0x00ac404d). Read as the "
                     "camera VIEW matrix [INFERRED]; the timeline prints both its raw translation and the derived "
                     "eye position. Camera controller vtable = *(*(player+0x3324)+0x1b0) (uCameraQFPS etc.). "
                     "dt = *(*0x0186e1b4 + 0x10234). Motion: +0x634 u16 bank<<8|index (FUN_00a68e30 param_1[0x18d]), "
                     "layer-0 frame +0x3fc / end +0x404 / blend +0x3f4."),
            ("bytes", "per-frame hook: mov ecx,eax after call [vt+0x48]", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "camera ptr load: mov ecx,[ebx+0x3324]", 0x00AC28D5, bytes.fromhex("8b8b24330000")),
        ],
        "trace": {
            "prompt": "Quiet flat area, no enemies, take no damage. Gunshot marker (aim, fire, release), wait ~3 s "
                      "between trials. T1 sprint straight, slide, release everything until he stands up. "
                      "T2 sprint, slide, pull the stick straight back during the slide (slide turn), release. "
                      "T3 sprint, slide, hold aim (LT) during the slide so he stays on the ground (lying down 427), release aim, get up. "
                      "T4 like T1 but turn the camera with the right stick during the slide. "
                      "Expect lower FPS while sprinting/sliding (per-frame probe). Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "slide frame FUN_00ac1c00 camera", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [8] + list(range(411, 450)),
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("motion_634", 0x634, "u16"), ("frame_3fc", 0x3FC, "f32"), ("end_404", 0x404, "f32"),
                            ("blend_3f4", 0x3F4, "f32"), ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32"),
                            ("cam_ctrl_vt", ("player", 0x3324, 0x1B0), 0, "x32")]
                           + [("m%d%d" % (i // 4, i % 4), "eax", 4 * i, "f32") for i in range(16)]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"),
                            ("pos_z", 0x58, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32")]},
            ],
        },
    },
    "camera-layer4": {
        "title": "Camera layer 4 runtime selection and QFPS request (reload/weapon actions)",
        "steps": [
            ("note", "FUN_00acb4d0 chooses collection-2 camera events from layer 4 > 2 > 0 and calls "
                     "FUN_00611d40 with the actual camera object in ECX. The player+0x3324 pointer is a different "
                     "camera controller; capture request id/layer and QFPS fields at FUN_00611d40."),
        ],
        "trace": {
            "prompt": "Quiet safe area, no enemies. Start from standing idle and do a normal weapon reload (reload with the current weapon); repeat once while aiming if practical. Avoid moving or turning the camera. The probes capture layer bits/remaps at FUN_00acb4d0 and actual requested camera id/layer/current priority at FUN_00611d40. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "FUN_00acb4d0 camera layer selection", "pc": 0x00ACB4D0,
                 "this": "ecx", "log": "changes",
                 "fields": [
                     ("layer0_bits", 0x4C8, "x32"), ("layer0_remap", 0x4B8, "x32"),
                     ("layer0_cam0", ("ecx", 0x4B8), 0, "u16"), ("layer0_cam1", ("ecx", 0x4B8), 2, "u16"),
                     ("layer2_bits", 0x748, "x32"), ("layer2_remap", 0x738, "x32"),
                     ("layer2_cam0", ("ecx", 0x738), 0, "u16"), ("layer2_cam1", ("ecx", 0x738), 2, "u16"),
                     ("layer4_bits", 0x9C8, "x32"), ("layer4_remap", 0x9B8, "x32"),
                     ("layer4_cam0", ("ecx", 0x9B8), 0, "u16"), ("layer4_cam1", ("ecx", 0x9B8), 2, "u16"),
                     ("layer_override", 0x4E6E, "u8"), ("selected_layer", 0x4DF4, "u32") ]},
                {"kind": "at", "label": "FUN_00611d40 camera request", "pc": 0x00611D40,
                 "this": None, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_camera", "esp", 4, "u16"),
                            ("requested_layer", "esp", 8, "u32"), ("q_vtable", "ecx", 0, "x32"),
                            ("q_camera_entry", "ecx", 0x2C0, "u32"),
                            ("q_priority", "ecx", 0x2D4, "x32"),
                            ("q_playstate", "ecx", 0x2D8, "x32"),
                            ("q_type", "ecx", 0x2DC, "x32")]},
            ],
        },
    },
    "getup-camera": {
        "title": "Action 446 camera elevation, timer, crossfade, and final view",
        "steps": [
            ("note", "At 0x00625099, FUN_00624d60 calls FUN_00616320: ESP+4/+8 are elevation/yaw inputs; ESI is the QFPS camera. Log its elevation/yaw, all five camera-state timers, entry id, and crossfade. Pair with action-446 camera view matrices."),
        ],
        "trace": {
            "prompt": "Quiet flat area, no enemies. Start a sprint-slide, then release all controls as soon as action 446/get-up begins; do not touch the right stick. Repeat once from the same camera orientation. The trace samples the live Up/Mid/Down blend inputs, all camera timers and crossfade state, plus the final view matrix. Exit through the real-time immersive menu when finished; its crouch/camera movement is expected and will be excluded by pairing only action-446 samples and entry-5 timer records.",
            "probes": [
                {"kind": "at", "label": "QFPS camera pose blend FUN_00616320 call", "pc": 0x00625099,
                 "this": None, "log": "changes",
                 "fields": [
                     ("selected_entry", "esi", 0x2C0, "u32"),
                     ("q_elevation", "esi", 0x290, "f32"), ("q_yaw", "esi", 0x294, "f32"),
                     ("blend_elevation", "esp", 4, "f32"), ("blend_yaw", "esp", 8, "f32"),
                     ("blend_pose_data", "esp", 0, "x32"), ("blend_output", "esp", 12, "x32"),
                     ("crossfade_remaining", "esi", 0x19F0, "f32"),
                     ("crossfade_total", "esi", 0x19F4, "f32"),
                     ("state0_flags", "esi", 0x354, "x32"), ("state0_timer", "esi", 0x358, "f32"), ("state0_length", "esi", 0x35C, "f32"),
                     ("state1_flags", "esi", 0x744, "x32"), ("state1_timer", "esi", 0x748, "f32"), ("state1_length", "esi", 0x74C, "f32"),
                     ("state2_flags", "esi", 0xB34, "x32"), ("state2_timer", "esi", 0xB38, "f32"), ("state2_length", "esi", 0xB3C, "f32"),
                     ("state3_flags", "esi", 0xF24, "x32"), ("state3_timer", "esi", 0xF28, "f32"), ("state3_length", "esi", 0xF2C, "f32"),
                     ("state4_flags", "esi", 0x1314, "x32"), ("state4_timer", "esi", 0x1318, "f32"), ("state4_length", "esi", 0x131C, "f32") ]},
                {"kind": "at", "label": "camera pose after Up-Mid-Down blend", "pc": 0x0062509e,
                 "this": None, "log": "changes",
                 "fields": [("selected_entry", "esi", 0x2C0, "u32"), ("camera_timer", "esi", 0x358, "f32"),
                            ("elevation", "esi", 0x290, "f32"),
                            ("mid_y", ("esp", 0), 0x64, "f32"), ("up_y", ("esp", 0), 0x24, "f32"),
                            ("down_y", ("esp", 0), 0xA4, "f32"),
                            ("blended_eye_x", "edi", 0x10, "f32"), ("blended_eye_y", "edi", 0x14, "f32"),
                            ("blended_eye_z", "edi", 0x18, "f32"), ("blended_target_y", "edi", 0x24, "f32")]},
                {"kind": "at", "label": "camera pose after FUN_00615620 transform", "pc": 0x00625104,
                 "this": None, "log": "changes",
                 "fields": [("selected_entry", "esi", 0x2C0, "u32"), ("camera_timer", "esi", 0x358, "f32"),
                            ("camera_type", "esi", 0x2DC, "u32"),
                            ("transform_qx", "esi", 0x110, "f32"), ("transform_qy", "esi", 0x114, "f32"),
                            ("transform_qz", "esi", 0x118, "f32"), ("transform_qw", "esi", 0x11C, "f32"),
                            ("transformed_eye_x", "edi", 0x10, "f32"), ("transformed_eye_y", "edi", 0x14, "f32"),
                            ("transformed_eye_z", "edi", 0x18, "f32"),
                            ("crossfade_remaining", "esi", 0x19F0, "f32"), ("crossfade_total", "esi", 0x19F4, "f32"),
                            ("camera_offset_x", "esi", 0x1F0, "f32"), ("camera_offset_y", "esi", 0x1F4, "f32"),
                            ("camera_offset_z", "esi", 0x1F8, "f32")]},
                {"kind": "at", "label": "camera eye after crossfade and offset", "pc": 0x00625279,
                 "this": None, "log": "changes",
                 "fields": [("selected_entry", "esi", 0x2C0, "u32"), ("camera_timer", "esi", 0x358, "f32"),
                            ("eye_x", "edi", 0x10, "f32"), ("eye_y", "edi", 0x14, "f32"),
                            ("eye_z", "edi", 0x18, "f32"),
                            ("camera_offset_x", "esi", 0x1F0, "f32"), ("camera_offset_y", "esi", 0x1F4, "f32"),
                            ("camera_offset_z", "esi", 0x1F8, "f32")]},
                {"kind": "at", "label": "action 446 final camera view", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every", "actions": [446],
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("motion_634", 0x634, "u16"), ("frame_3fc", 0x3FC, "f32"),
                            ("end_404", 0x404, "f32"), ("blend_3f4", 0x3F4, "f32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32"),
                            ("cam_ctrl_vt", ("player", 0x3324, 0x1B0), 0, "x32")]
                           + [("m%d%d" % (i // 4, i % 4), "eax", 4 * i, "f32") for i in range(16)]}
            ],
        },
    },
    "getup-camera-manager": {
        "title": "Action 446 QFPS-to-manager final camera delta",
        "steps": [
            ("note", "At 0x00AC28F2, log the existing final view matrix plus the outer camera manager and its QFPS child. Compare child eye Y, manager's copied/staged eye Y, and the final manager eye Y; inspect transition/override state.")
        ],
        "trace": {
            "prompt": "Quiet flat area, no enemies. Make two sprint-slide/get-up trials, with a gunshot marker (aim, fire, release aim) before each and about 3 seconds between them. Release all controls as soon as action 446 begins; do not touch either stick. Exit normally through the real-time immersive menu; its crouch/camera movement is expected and will be excluded by the action-446 filter.",
            "probes": [
                {"kind": "at", "label": "single-stop action 446 manager and final view", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every", "actions": [446],
                 "fields": [
                     ("manager_vt", ("player", 0x3324), 0, "x32"),
                     ("child_ptr", ("player", 0x3324), 0x1B0, "x32"),
                     ("child_vt", ("player", 0x3324, 0x1B0), 0, "x32"),
                     ("entry", ("player", 0x3324, 0x1B0), 0x2C0, "u32"),
                     ("child_timer", ("player", 0x3324, 0x1B0), 0x358, "f32"),
                     ("child_eye_y", ("player", 0x3324, 0x1B0), 0x54, "f32"),
                     ("child_target_y", ("player", 0x3324, 0x1B0), 0x74, "f32"),
                     ("manager_copy_eye_y", ("player", 0x3324), 0x94, "f32"),
                     ("manager_copy_target_y", ("player", 0x3324), 0xA4, "f32"),
                     ("manager_stage_eye_y", ("player", 0x3324), 0x634, "f32"),
                     ("manager_stage_target_y", ("player", 0x3324), 0x654, "f32"),
                     ("manager_final_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("manager_final_target_y", ("player", 0x3324), 0x74, "f32"),
                     ("manager_transition", ("player", 0x3324), 0x370, "f32"),
                     ("manager_override_flags", ("player", 0x3324), 0x4A04, "x32"),
                     ("manager_override_obj", ("player", 0x3324), 0x49E0, "x32"),
                     ("frame_3fc", 0x3FC, "f32"), ("player_y", 0x54, "f32"),
                     ("motion_634", 0x634, "u16")]
                   + [("m%d%d" % (i // 4, i % 4), "eax", 4 * i, "f32") for i in range(16)]}
            ],
        },
    },
    "getup-camera-smoother": {
        "title": "Action 446 manager+0x380 smoother (FUN_00600c50) base/flags check",
        "steps": [
            ("note", "Static call order rules out an intervening writer on this path: FUN_0060d380 updates the QFPS child (vt+0x54), copies child+0x140 to manager+0x5d0 (= smoother+0x250), then calls FUN_00600c50. FUN_0061a430 sets child+0x140 to 0.8 iff child+0x31a is nonzero. The new entry probe logs actual smoother ECX+0x250 and [esp+4] dt alongside the action-446 child timer; compare their deltas to resolve the remaining unit mismatch.")
        ],
        "trace": {
            "prompt": "Same as getup-camera-manager: quiet flat area, two sprint-slide/get-up trials, release all controls as soon as action 446 begins.",
            "probes": [
                {"kind": "at", "label": "FUN_00600c50 actual smoother arguments", "pc": 0x00600C50,
                 "this": None, "log": "every",
                 "fields": [("smoother_vt", "ecx", 0, "x32"), ("smoother_base", "ecx", 0x250, "f32"),
                            ("smoother_flags", "ecx", 0x1B0, "x32"),
                            ("smooth_in_eye_y", "ecx", 0x94, "f32"),
                            ("smooth_out_eye_y", "ecx", 0x54, "f32"),
                            ("smooth_dt_arg", "esp", 4, "f32")]},
                {"kind": "at", "label": "single-stop action 446 smoother state", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every", "actions": [446],
                 "fields": [
                     ("child_timer", ("player", 0x3324, 0x1B0), 0x358, "f32"),
                     ("child_smooth_140", ("player", 0x3324, 0x1B0), 0x140, "f32"),
                     ("child_flag_31a", ("player", 0x3324, 0x1B0), 0x31A, "u8"),
                     ("child_eye_y", ("player", 0x3324, 0x1B0), 0x54, "f32"),
                     ("smoother_base_5d0", ("player", 0x3324), 0x5D0, "f32"),
                     ("smoother_flags_530", ("player", 0x3324), 0x530, "x32"),
                     ("smoother_in_eye_y", ("player", 0x3324), 0x414, "f32"),
                     ("smoother_out_eye_y", ("player", 0x3324), 0x3D4, "f32"),
                     ("sub1360_out_eye_y", ("player", 0x3324), 0x13B4, "f32"),
                     ("manager_stage_eye_y", ("player", 0x3324), 0x634, "f32"),
                     ("frame_3fc", 0x3FC, "f32"), ("motion_634", 0x634, "u16")]}
            ],
        },
    },
    "walk-back": {
        "title": "Native stick-back / back-walk / back-to-forward reversal from standing and walking (viewer keeps walking back)",
        "steps": [
            ("note", "Viewer bug (2026-10-17): plain stick-back requests back-step 21 (play.rs BACKWARD_INPUT_ANGLE_DEG "
                     "PLACEHOLDER) and holds it, and forward input while backing keeps backing. Native static: req[21] is "
                     "written only at 0x00ac4c8a and needs the held dash/run mask 0x4000; plain stick-back = walk action 4 "
                     "turn-around substates (+0x5048 10/12, FUN_00a68e30, target yaw +0x4ea0). This trace records what the "
                     "game really does per frame (action, walk substate, motion, yaw, stick) plus every action request."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "req[21] store: mov byte [edi+0x19],1", 0x00AC4C8A, bytes.fromhex("c6471901")),
            ("bytes", "FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx (thiscall)", 0x00A45EF0, bytes.fromhex("5356578bf9")),
        ],
        "trace": {
            "prompt": "Quiet flat area, no enemies, take no damage. Controller preferred (the pad is logged). Gunshot marker "
                      "(aim, fire, release aim) before each trial, ~3 s apart, do not touch L3/sprint. "
                      "T1 stand still, hold stick straight back ~3 s, release. "
                      "T2 walk forward ~2 s, then pull stick straight back and hold ~3 s, release. "
                      "T3 stand, hold stick back ~2 s, then push straight forward and hold ~2 s, release. "
                      "T4 like T3 but flick back->forward quickly (under 0.5 s back). "
                      "T5 hold stick back-left diagonal ~2 s, release. Optional T6: repeat T3 with keyboard (S then W). "
                      "Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "walk-back frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": list(range(0, 30)),
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("walk_sub_5048", 0x5048, "x32"), ("target_yaw_4ea0", 0x4EA0, "f32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("motion_634", 0x634, "u16"), ("frame_3fc", 0x3FC, "f32"), ("end_404", 0x404, "f32"),
                            ("blend_3f4", 0x3F4, "f32"), ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]},
                {"kind": "at", "label": "req[21] write FUN_00ac1c00", "pc": 0x00AC4C8A, "this": "ebx", "log": "every",
                 "fields": [("buttons_24", "esp", 0x24, "x32"), ("stick_angle", "esp", 0x90, "f32"),
                            ("stick_mag", "esp", 0x50, "f32"), ("sector", "esp", 0x30, "u32")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("walk_sub_5048", 0x5048, "x32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32")]},
            ],
        },
    },
    "prone-scoot": {
        "title": "Prone 427 -> scoot 428 per-layer motion requests (viewer T-pose/hand-spread flash at scoot start)",
        "steps": [
            ("note", "Viewer bug (2026-10-17): entering scoot 428 from prone ready 427 flashes bind pose (Helena T-pose, "
                     "Leon hand spread). Viewer binds 428 = lower-only BhA172/174/176/178 + separate layer-2 aim165. "
                     "Static: every layer motion goes through player vt+0x200 = FUN_00a57490 (thiscall, ret 0x1c): "
                     "[esp+4]=layer, [esp+8]=motion id (0xffff = clear), [esp+0xc..0x14]=3 floats (vt+0x78 wrapper "
                     "0x00a45890 passes them through; [esp+0x14] zeroed when +0x3b68==1), [esp+0x18]=arg6, [esp+0x1c]=arg7 "
                     "(1 from the wrappers). Log every call while prone plus per-frame layer-0 (+0x3f4/+0x3fc/+0x404) and "
                     "layer-2 frame +0x67c (confirmed, evaluator 33). l2_blend_674/l2_end_684 assume the layer-0 -> layer-2 "
                     "stride 0x280 implied by +0x3fc -> +0x67c [INFERRED]."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Quiet flat area, no enemies, take no damage. No gunshot markers (firing while prone adds motions); "
                      "instead keep still ~3 s between trials. Get prone: sprint, "
                      "slide, hold aim (LT) through the slide so you stay lying down. While still holding aim: "
                      "T1 push stick forward ~2 s (scoot forward), release stick, wait ~2 s. T2 stick right ~2 s, release. "
                      "T3 stick forward again ~2 s, release. Then release aim and get up. Repeat the whole thing once. "
                      "Same character you saw the flash on (Helena is clearest). Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": [411] + list(range(427, 434)) + [446, 447],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "prone frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [411] + list(range(427, 434)) + [446, 447],
                 "fields": [("motion_634", 0x634, "u16"), ("l0_blend_3f4", 0x3F4, "f32"), ("l0_frame_3fc", 0x3FC, "f32"),
                            ("l0_end_404", 0x404, "f32"), ("l2_blend_674", 0x674, "f32"),
                            ("l2_frame_67c", 0x67C, "f32"), ("l2_end_684", 0x684, "f32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
            ],
        },
    },
    "sprint-start": {
        "title": "Sprint (dash 8) start from stand/walk/run: native per-layer motion requests vs viewer start 'shimmy'",
        "steps": [
            ("note", "Historical viewer report: at sprint start Leon showed a short repeated 'shimmy'; that binding has since changed. "
                     "Current viewer starts with BhA 54 -> BhA 78 from idle/start phases, or switches to BhA 78 at carried phase from loops; release uses BhA 80. "
                     "Static: dash start = +0x5048 phase 0xf (mode 0x11, table "
                     "0x176c378), FUN_00a5ce50(0x11) may reuse each layer's current frame as start frame. Log every "
                     "FUN_00a57490 (player vt+0x200 play_motion: [esp+4] layer, [esp+8] motion, [esp+0xc] blend frames, "
                     "[esp+0x10] start frame, [esp+0x14] speed, arg6, arg7 -- a3/a4/a5 meanings INFERRED from the "
                     "prone-scoot trace: a3 10/20, a4 = carried phase on sector change, a5 1.25 on rolls) during "
                     "locomotion/dash actions, plus per-frame +0x5048/+0x634/L0 frame/blend and L2 frame."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon (the shimmy shows on him). Quiet flat area, no enemies. Gunshot marker (aim, fire, release "
                      "aim) before each trial, ~3 s apart. T1 stand still, then hold forward + sprint ~3 s, release both. "
                      "T2 walk forward ~2 s (light stick), then add sprint ~3 s, release. T3 run forward (full stick) "
                      "~2 s, then add sprint ~3 s, release. T4 stand, tap sprint on/off twice quickly while holding "
                      "forward. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": [1, 4, 5, 8, 11],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("walk_sub_5048", 0x5048, "x32")]},
                {"kind": "at", "label": "sprint frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [1, 4, 5, 8, 11],
                 "fields": [("walk_sub_5048", 0x5048, "x32"), ("motion_634", 0x634, "u16"),
                            ("l0_blend_3f4", 0x3F4, "f32"), ("l0_frame_3fc", 0x3FC, "f32"), ("l0_end_404", 0x404, "f32"),
                            ("l2_frame_67c", 0x67C, "f32"), ("stick_4e98", 0x4E98, "f32"),
                            ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
            ],
        },
    },
    "sprint-right-stick": {
        "title": "Sprint 8 while panning the right stick: motion, body yaw, camera yaw and locomotion state",
        "steps": [
            ("note", "Capture native sprint locomotion while the camera is moved independently with the right stick. "
                     "Keep the left stick forward and sprint held during each pan so camera-relative movement and "
                     "body-facing changes can be compared. The pad logger records raw stick axes."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "FUN_00615c40 entry: push ebx; push esi; push edi; mov edi,[esp+0x10]", 0x00615C40,
             bytes.fromhex("5356578b7c2410")),
            ("bytes", "FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx (thiscall)", 0x00A45EF0,
             bytes.fromhex("5356578bf9")),
        ],
        "trace": {
            "prompt": "Leon, quiet flat open area, no enemies. Controller preferred. Fire one marker shot, then wait "
                      "2 s. T1: hold left stick straight forward + sprint for ~5 s; after the first second, hold the "
                      "right stick fully RIGHT for 2 s, release it to center for 2 s, then release sprint/left stick. "
                      "Wait 2 s. T2: repeat with the right stick fully LEFT. T3: begin moving the right stick RIGHT "
                      "before starting forward sprint, keep both for ~3 s, then release. Do not aim or slide. Repeat "
                      "T1 once if time permits. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "sprint play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": [1, 4, 5, 8, 11],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("blend_frames", "esp", 0xC, "f32"), ("start_frame", "esp", 0x10, "f32"),
                            ("speed", "esp", 0x14, "f32"), ("walk_sub_5048", 0x5048, "x32")]},
                {"kind": "at", "label": "sprint frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [1, 4, 5, 8, 11],
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("walk_sub_5048", 0x5048, "x32"), ("motion_634", 0x634, "u16"),
                            ("l0_blend_3f4", 0x3F4, "f32"), ("l0_frame_3fc", 0x3FC, "f32"),
                            ("l2_frame_67c", 0x67C, "f32"), ("stick_4e98", 0x4E98, "f32"),
                            ("cam_yaw_4e9c", 0x4E9C, "f32"), ("target_yaw_4ea0", 0x4EA0, "f32"),
                            ("action_state_4e78", 0x4E78, "x32"), ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]},
                {"kind": "at", "label": "right-stick look FUN_00615c40", "pc": 0x00615C40, "this": None,
                 "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("look_player", "esp", 4, "x32"),
                            ("look_dt", "esp", 8, "f32"), ("elev_in", ("esp", 0xC), 0, "f32"),
                            ("yaw_in", ("esp", 0x10), 0, "f32"), ("aim_mode", "esp", 0x14, "u8"),
                            ("flags_2b8", "ecx", 0x2B8, "x32"), ("yaw_mul_348", "ecx", 0x348, "f32"),
                            ("child_elev_290", "ecx", 0x290, "f32"), ("child_yaw_294", "ecx", 0x294, "f32")]},
                {"kind": "at", "label": "sprint requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("walk_sub_5048", 0x5048, "x32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32")]},
            ],
        },
    },
    "weapon-grip": {
        "title": "Held weapon world transform vs hand joints (viewer shotgun sits wrong in the hands)",
        "steps": [
            ("note", "Viewer mounts are render-fit (equipment.rs WeaponMount::right 1012 (-16,-2,6), 1020 (-29,-2,6) "
                     "in socket 9 local cm), not native. Native: current weapon = *(player+0x46c8); uModel vt+0x50 "
                     "FUN_00fb47b0 gives joint world matrices (*(m+0x394)+0x10+idx*0xa0, idx=(*(m+0x398))[no], "
                     "0xff -> m+0xc0). Logs per frame the weapon's world matrix (+0xc0), its local pos/quat/scale "
                     "and parent model/joint ([INFERRED uCoord] +0x40/+0x44/+0x50/+0x60/+0x70), the parent-joint "
                     "matrix, and player joints 8/9 (right wrist/hand) and 13/14 (left wrist/hand). Weapon-in-hand "
                     "offset = inverse(hand 9) * weapon matrix; left-hand-on-weapon = inverse(weapon) * joint 14."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "uModel vt+0x50 FUN_00fb47b0 (player vtable 0x015ab678+0x50)", 0x015AB6C8,
             bytes.fromhex("b047fb00")),
            ("bytes", "weapon vt+0x1c0 mount setup FUN_00ccab90", 0x00CCAB90, bytes.fromhex("558bec")),
        ],
        "trace": {
            # Protocol notes. (a) Three weapon swaps: every swap re-runs the mount setup (weapon vfunc
            # +0x1c0 FUN_00ccab90), so a value that repeats across all holds is a real mount and not a
            # one-time init artefact -- this is what fixed the shotgun on the 2026-10-17 run. (b) Start and
            # end on the handgun baseline whose native mount is already known (1012 (-13.968,-2.332,6.857)),
            # so an untraced vtable can be identified by contrast. (c) The mount table row carries four
            # offsets (R/L x male/female, +0x60/+0x70/+0x80/+0x90); which pair the game reads for a given
            # actor is NOT recorded anywhere, so run this on LEON (male) and diff against a Helena run --
            # compare the measured weapon-in-hand offset (inv(joint 9) * weapon matrix) against each column.
            "prompt": "Quiet area, no enemies. LEON (campaign Chapter 1 start, or Mercenaries), his handgun + a "
                      "shotgun (the Hydra if his loadout has it, otherwise any shotgun -- note which). "
                      "Gunshot marker before each trial, ~3 s apart, and SWAP WEAPONS 3 TIMES (each swap "
                      "rewrites the mount). "
                      "T1 handgun baseline: stand still 3 s lowered, hold aim 3 s. "
                      "T2 swap to the shotgun: stand still 3 s lowered, hold aim 3 s, fire once and keep aiming 2 s "
                      "(pump/break-open reload), walk forward 2 s lowered. "
                      "T3 swap back to the handgun: stand still 2 s lowered, hold aim 2 s. "
                      "T4 swap to the shotgun again: stand still 2 s lowered, hold aim 2 s, lower, hold still 3 s. "
                      "Exit via the in-game menu.",
            # One-shot READ-ONLY dump of the weapon mount table, taken on the first frame hit above.
            # Rows are 400 B: FUN_00e0fc20(kind, flag) returns 0x180d0b0 + (kind & 0xff, cap 0x2f)*400,
            # or a shared row when flag != 0 (0x103->0x18110c0, 0x10b->0x1811250, 0x10d/0x128->0x18113e0,
            # 0x10e->0x1811570, 0x110->0x1811700, 0x116->row 0x2f, 0x117->0x1811890). FUN_00ccab90 reads
            # positions +0x60/+0x70/+0x80/+0x90 (R-male, L-male, R-female, L-female) and those same four
            # as Euler DEGREES at +0xa0/+0xb0/+0xc0/+0xd0. The whole region is zero in BH6.exe, so this
            # dump is the only source for male rows and for WeaponMount.offset_ang. Decode with
            # scripts/mount_table.py.
            "dump": [{"label": "weapon mount table 0x180d0b0", "address": 0x180D0B0, "size": 0x2F * 400 + 400}],
            "probes": [
                {"kind": "at", "label": "weapon grip frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "fields": [("weapon", 0x46C8, "x32"), ("weapon_vt", ("player", 0x46C8), 0, "x32"),
                            ("motion_634", 0x634, "u16"),
                            # NOTE: do not read player+0x3b6c/+0x3b70 here. At 0x00AC28F2 [esp+4] is an
                            # unrelated stack slot, so dereferencing it read junk (and made an earlier
                            # run look "male" regardless of character). The mount row/hand/female
                            # selectors are logged by the 0x00CCAB90 entry probe below instead.
                            ("wp_parent", ("player", 0x46C8), 0x40, "x32"), ("wp_parent_no", ("player", 0x46C8), 0x44, "x32"),
                            ("wp_lx", ("player", 0x46C8), 0x50, "f32"), ("wp_ly", ("player", 0x46C8), 0x54, "f32"),
                            ("wp_lz", ("player", 0x46C8), 0x58, "f32"),
                            ("wp_qx", ("player", 0x46C8), 0x60, "f32"), ("wp_qy", ("player", 0x46C8), 0x64, "f32"),
                            ("wp_qz", ("player", 0x46C8), 0x68, "f32"), ("wp_qw", ("player", 0x46C8), 0x6C, "f32"),
                            ("wp_sx", ("player", 0x46C8), 0x70, "f32")]
                           + matrix_fields("wp", ("player", 0x46C8), 0xC0)
                           + matrix_fields("par", ("parent", "player", 0x46C8))
                           + matrix_fields("j8", ("joint", 8)) + matrix_fields("j9", ("joint", 9))
                           + matrix_fields("j13", ("joint", 13)) + matrix_fields("j14", ("joint", 14))},
                # Entry-site probe on the mount setup itself (thiscall, ECX = weapon object, real frame:
                # 55 8bec / 83e4f0). [esp+4]/[esp+8]/[esp+c] are the three raw arguments -- this is the
                # only place the mount call's inputs are visible; reading them mid-function does not work.
                {"kind": "at", "label": "mount setup FUN_00ccab90", "pc": 0x00CCAB90, "this": "ecx",
                 "log": "changes",
                 "fields": [("arg1", "esp", 4, "x32"), ("arg2", "esp", 8, "x32"), ("arg3", "esp", 12, "x32"),
                            ("weapon", 0x46C8, "x32"),
                            ("motion_634", 0x634, "u16")]},
            ],
        },
    },
    "weapon-swap": {
        "title": "Weapon change (action 38): which motion ids/slots play, in what order, on which layers",
        "steps": [
            ("note", "docs/ANIMATION_FORMAT.md §7.6: motion id = (LMT slot << 8) | clip; playMotion uPlayer vt+0x200 "
                     "FUN_00a57490(layer, id, ...) maps the id through FUN_00a459d0 (slot 0/1 -> slot 2/3 when the slot-2/3 "
                     "twin exists, else slot 8/9) and then strips the slot again: final clip = eax & 0xff. WEAPONS.md quotes "
                     "action 38 as playing motion ids 1, 5, 567, 573, 577, 579 - i.e. slot 0 clips 1/5 and slot 2 clips "
                     "55/61/65/67 (0x237/0x23d/0x241/0x243), NOT block ids 567+. Every stance bank has those blocks "
                     "(pl0000HgA/ArA/BhA/InA 55/61/65/67 = 50 f, BhB/ArB 69/46/56/56), so the 'missing bank' reading in "
                     "WEAPONS.md needs a runtime check. This sweep logs the raw request and the resolved id at the same "
                     "instruction."),
            ("bytes", "playMotion FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "slot strip in playMotion: mov ecx,eax after the FUN_00a459d0 call",
             0x00A57519, bytes.fromhex("8bc8")),
            ("bytes", "playMotion pushes the resolved id: push ecx", 0x00A57568, bytes.fromhex("51")),
            ("bytes", "paired body motion FUN_00a458e0 entry: movss xmm0,[esp+0x10]", 0x00A458E0,
             bytes.fromhex("f30f10442410")),
            ("bytes", "motion id remap FUN_00a459d0 entry: push ecx; push ebx; mov ebx,[esp+0xc]", 0x00A459D0,
             bytes.fromhex("51538b5c240c")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            # Why these three sites. (a) the playMotion entry is the same hook the prone/sprint sweeps use, so
            # arg1/arg2 stack offsets are already proven: [esp+4] layer, [esp+8] motion id, [esp+0xc] blend
            # frames, [esp+0x10] start frame, [esp+0x14] speed. Do NOT hook 0x00a57519 instead: that site needs
            # EDI/EAX and those read back null (EDI is clobbered by the FUN_00a459d0 call), which cost one run on
            # 2026-10-29. The slot->clip resolution is reproduced offline by scripts/swap_trace.py instead.
            # (b) 0x00a57568 is `PUSH ECX` on the call path that actually plays the clip, and ECX there is the
            # id that came back from FUN_00a459d0 (slot already promoted or fallen back to 8/9) -- reading $ecx
            # works where reading $eax/$edi did not, so this is how the resolved bank gets pinned. Note ECX is NOT
            # the player at that site, so the probe reads `this` from ESI (still the uPlayer).
            # (c) FUN_00a458e0 is the paired-body path (motion N on layer 0 + N+1 on layer 2) that the swap uses
            # for the body half, and it is NOT a playMotion call, so it has to be hooked separately; motion 0 there
            # means "clear the pair". (d) the per-frame 0x00ac28f2 hook is logged as "changes" only, so it costs
            # one record per state change and yields the swap timeline (action id, held-weapon pointer, motion).
            "prompt": "Quiet area, no enemies, stand still (do not walk or fire - only the swap should be captured). "
                      "The point of this run is the REVERSE direction, so alternate between exactly two weapons and "
                      "end on the handgun: T1 handgun -> secondary, T2 back to the HANDGUN, T3 secondary again, "
                      "T4 back to the handgun. 3 s of standing still after each swap. "
                      "Then T5: if the character has a third weapon (Helena: grenade launcher), take it and swap "
                      "back to the handgun twice (GL -> handgun -> GL -> handgun). "
                      "Exit via the in-game menu (do not force-kill).",
            "probes": [
                {"kind": "at", "label": "swap play_motion", "pc": 0x00A57490, "this": "ecx", "log": "every",
                 "actions": [38, 39, 44],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"),
                            ("motion", "esp", 8, "x32"), ("blend_frames", "esp", 0xC, "f32"),
                            ("start_frame", "esp", 0x10, "f32"), ("speed", "esp", 0x14, "f32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8"),
                            ("weapon", 0x46C8, "x32"), ("motion_634", 0x634, "u16")]},
                {"kind": "at", "label": "swap resolved", "pc": 0x00A57568, "this": "esi", "log": "every",
                 "actions": [38, 39, 44],
                 "fields": [("resolved_motion", "ecx", 0, "x32"), ("weapon", 0x46C8, "x32")]},
                {"kind": "at", "label": "swap paired_body_motion", "pc": 0x00A458E0, "this": "ecx",
                 "log": "changes", "actions": [38, 39, 44],
                 "fields": [("motion", "esp", 4, "x32"), ("blend", "esp", 8, "f32"),
                            ("arg3", "esp", 0xC, "x32"), ("arg4", "esp", 0x10, "f32"),
                            ("arg5", "esp", 0x14, "x32"), ("weapon", 0x46C8, "x32")]},
                {"kind": "at", "label": "swap frame", "pc": 0x00AC28F2, "this": "ebx", "log": "changes",
                 "fields": [("weapon", 0x46C8, "x32"), ("weapon_vt", ("player", 0x46C8), 0, "x32"),
                            ("motion_634", 0x634, "u16"), ("stick_4e98", 0x4E98, "f32"),
                            ("aim_2f21", 0x2F21, "u8")]},
            ],
        },
    },
    "gunfire": {
        "title": "Gunfire pipeline prep: fire evaluator -> request -> action-36 phases -> damage (ammo/cooldown/LMT bits)",
        "steps": [
            ("note", "Static chain (docs: PLAYER_CONTROLLER.md Sweep 68, ANIMATION_FORMAT.md 7.3/7.4, WEAPONS.md): evaluator "
                     "FUN_00ab78e0 (ecx=uPlIntel, player=[esp+4]) -> gate FUN_00ab6710 (ammo FUN_00a52240>0, cooldown "
                     "player+0x4f4c<=0) -> request FUN_00a67f00 (5 stack args; arg2 = player handle resolved by "
                     "FUN_00590b00, no player in ecx) -> action 36 update 0x00dd57c0 (ecx=action; +0x10 flags, +0x14 "
                     "phase 0..4 via jump table 0xdd7128, +0x18 owner). FUN_00472a20 (cdecl, [ebp+8]=vec*) is a "
                     "raycast CANDIDATE; FUN_00cfc8e0 is a thiscall setter (this+0x50 = *arg1), probably NOT the bullet "
                     "spawn. Muzzle/shell/SE/recoil/ammo-decrement sites unknown. Ammo offsets +0x46e0+i*0x1c+0xa/+0x10 "
                     "are [INFERRED]."),
            ("bytes", "fire evaluator FUN_00ab78e0: push ebp/esi; mov esi,[esp+0xc]; push edi; mov edi,ecx", 0x00AB78E0,
             bytes.fromhex("55568b74240c578bf9")),
            ("bytes", "fire request FUN_00a67f00: mov ecx,[0x017d0468]; push esi/edi", 0x00A67F00,
             bytes.fromhex("8b0d68047d015657")),
            ("bytes", "action-36 update 0x00dd57c0: aligned frame, sub esp,0x174", 0x00DD57C0,
             bytes.fromhex("558bec83e4f081ec74010000")),
            ("bytes", "raycast? FUN_00472a20: aligned frame, sub esp,0x20, mov eax,[ebp+8]", 0x00472A20,
             bytes.fromhex("558bec83e4f083ec208b4508")),
            ("bytes", "enemy applyDamage FUN_0095cf00: aligned frame, sub esp,0x174", 0x0095CF00,
             bytes.fromhex("558bec83e4f081ec74010000")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("decompile", [("action-36 update", "0x00dd57c0"), ("fire gate", "FUN_00ab6710"),
                           ("ammo count", "FUN_00a52240"), ("try-fire", "FUN_00ab9fd0"),
                           ("phase reset/cooldown", "FUN_00dc1a10"), ("cooldown value", "FUN_00a50f90"),
                           ("raycast?", "FUN_00472a20"), ("weapon fire update", "0x00e49a90"),
                           ("dry fire", "FUN_00ab6ce0")]),
            ("xrefs", [("raycast?", "FUN_00472a20"), ("enemy applyDamage", "FUN_0095cf00")], 12, True),
        ],
        "trace": {
            "prompt": "Leon, Mercenaries s1200, Wing Shooter. Do NOT shoot enemies (no damage probe; shoot walls). "
                      "~3 s still between trials. T1: HOLD LT+RT 3 s. T2: hold LT, MASH RT as fast as possible 3 s. "
                      "T3: empty the magazine, pull RT once more, let it reload. T4: shotgun, repeat T1 and T2. "
                      "Exit via the in-game menu. Probes slow the game.",
            "probes": [
                {"kind": "at", "label": "fire evaluator FUN_00ab78e0", "pc": 0x00AB78E0, "this": None, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("req_fire_4a8", "ecx", 0x4A8, "u8"),
                            ("req_aim_4a6", "ecx", 0x4A6, "u8"),
                            # gate bypass byte (FUN_00ab6710: light kinds fire regardless of cooldown when set;
                            # no static writer found). req_fire_4a8 = RT held (trace 20261025-165956).
                            ("intel_f28", "ecx", 0xF28, "u8"), ("intel_f29", "ecx", 0xF29, "u8"),
                            ("refire_4aa0", ("esp", 4), 0x4AA0, "u8"),
                            ("action", ("esp", 4), 0xF58, "u32"), ("cooldown_4f4c", ("esp", 4), 0x4F4C, "f32"),
                            ("weapon", ("esp", 4), 0x46C8, "x32"),
                            ("mag0_a", ("esp", 4), 0x46EA, "i16"), ("mag0_10", ("esp", 4), 0x46F0, "i16"),
                            ("mag1_a", ("esp", 4), 0x4706, "i16"), ("mag1_10", ("esp", 4), 0x470C, "i16")]},
                # Gate verdict per call (AL). 0xab7b76 = action-36 evaluator (re-fire from inside 36),
                # 0xab8157 = aim-loop evaluator, 0xab9119 = prone FUN_00ab8f70.
                {"kind": "returns", "label": "fire gate FUN_00ab6710", "fn": 0x00AB6710,
                 "sites": {0x00AB7B76: "act36", 0x00AB8157: "aim", 0x00AB9119: "prone"},
                 "fields": [("intel_f29", "ecx", 0xF29, "u8"), ("req_fire_4a8", "ecx", 0x4A8, "u8"),
                            ("cooldown_4f4c", ("esp", 4), 0x4F4C, "f32"), ("action", ("esp", 4), 0xF58, "u32"),
                            ("mag0_a", ("esp", 4), 0x46EA, "i16")]},
                {"kind": "at", "label": "fire request FUN_00a67f00", "pc": 0x00A67F00, "this": None, "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("a1", "esp", 4, "x32"), ("player_handle", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "x32"), ("a4", "esp", 0x10, "x32"), ("a5", "esp", 0x14, "x32")]},
                {"kind": "at", "label": "action-36 update 0x00dd57c0", "pc": 0x00DD57C0, "this": None, "log": "changes",
                 "fields": [("act_flags", "ecx", 0x10, "x32"), ("phase", "ecx", 0x14, "u32"),
                            ("act_1c", "ecx", 0x1C, "x32"), ("act_20", "ecx", 0x20, "u8"),
                            ("action", ("ecx", 0x18), 0xF58, "u32"), ("cooldown_4f4c", ("ecx", 0x18), 0x4F4C, "f32"),
                            ("l0_id", ("ecx", 0x18), 0x3B4, "u16"), ("l0_frame", ("ecx", 0x18), 0x3FC, "f32"),
                            ("l2_id", ("ecx", 0x18), 0x634, "u16"), ("l2_frame", ("ecx", 0x18), 0x67C, "f32"),
                            ("l0_c0_bits", ("ecx", 0x18), 0x4C0, "x32"), ("l2_c0_bits", ("ecx", 0x18), 0x740, "x32"),
                            ("l2_c2_bits", ("ecx", 0x18), 0x748, "x32"),
                            ("mag0_a", ("ecx", 0x18), 0x46EA, "i16"), ("mag0_10", ("ecx", 0x18), 0x46F0, "i16")]},
                # applyDamage FUN_0095cf00 probe removed: its first hit tripped GDB internal-error
                # finish_step_over (trap_expected) and froze the game (trace 20261025-165956).
            ],
        },
    },
    "recoil": {
        "title": "Native recoil: camera view matrix + aim fields per frame around each shot, shot-release call, dry-fire click",
        "steps": [
            ("note", "Question: does native apply camera/aim kick on a shot? Static: FUN_00dd57c0 -> FUN_00dc1a10/00dc5010 set "
                     "cooldown then FUN_00591580(player, DAT_017d0468+0xe0 clamp) = locked vt+0xb0 dispatch (target unknown; "
                     "log vt+0xb0 target). Compare final view matrix m00..m33 (eax at 0x00AC28F2) between frames just before "
                     "and after each shot (act_flags/phase change in 'action-36 update'); steady aim should be flat, a kick "
                     "shows as a decaying pitch/translation. Dry fire = FUN_00ab6ce0 (SE 0xc0)."),
            ("decompile", [("dispatch", "FUN_00591580"), ("dry fire", "FUN_00ab6ce0")]),
        ],
        "trace": {
            "prompt": "Leon, Mercenaries s1200, Wing Shooter. Shoot a wall, camera and stick untouched. T1: aim (LT), single "
                      "RT taps x5, ~1 s apart. T2: hip (no LT) taps x5. T3: hold LT+RT 3 s. T4: empty the magazine and pull RT "
                      "on empty (dry fire) x3 with no reserve if possible. T5: shotgun, repeat T1. Exit via the in-game menu. "
                      "Per-frame probe slows the game.",
            "probes": [
                {"kind": "at", "label": "camera frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [34, 36, 433],
                 "fields": [("motion_634", 0x634, "u16"), ("l2_frame", 0x67C, "f32"), ("cooldown_4f4c", 0x4F4C, "f32"),
                            ("cam_yaw", 0x4E9C, "f32"), ("stick_4e98", 0x4E98, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]
                           + [("m%d%d" % (i // 4, i % 4), "eax", 4 * i, "f32") for i in range(16)]},
                {"kind": "at", "label": "shot release dispatch FUN_00591580", "pc": 0x00591580, "this": None, "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("obj", "ecx", 0, "x32"), ("arg_obj", "esp", 4, "x32"),
                            ("arg_vt", ("esp", 4), 0, "x32"), ("vt_b0", ("esp", 4, 0), 0xB0, "x32"),
                            ("arg3", "esp", 8, "x32")]},
                {"kind": "at", "label": "shot reset FUN_00dc1a10", "pc": 0x00DC1A10, "this": None, "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("action", ("ecx", 0x18), 0xF58, "u32"),
                            ("cooldown_4f4c", ("ecx", 0x18), 0x4F4C, "f32")]},
                {"kind": "at", "label": "action-36 update 0x00dd57c0", "pc": 0x00DD57C0, "this": None, "log": "changes",
                 "fields": [("act_flags", "ecx", 0x10, "x32"), ("phase", "ecx", 0x14, "u32"),
                            ("l2_id", ("ecx", 0x18), 0x634, "u16"), ("l2_frame", ("ecx", 0x18), 0x67C, "f32")]},
                {"kind": "at", "label": "dry fire FUN_00ab6ce0", "pc": 0x00AB6CE0, "this": None, "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("flag_aa9", "ecx", 0xAA9, "u8")]},
            ],
        },
    },
    "reload": {
        "title": "Reload + reserve ammo: action-37 evaluator, reserve->magazine transfer FUN_00a523d0, inventory",
        "steps": [
            ("note", "Static chain: reload request FUN_00a59870 needs FUN_00a522a0(player,1) >= 0 (-1 = mag full or no "
                     "reserve; 0 = infinite: player+0x4e74 bit11 / mode 0x226 / FUN_0054ff70). Action 37 evaluator "
                     "0xab8250 (ecx=uPlIntel, [esp+4]=player): req[0x26] weapon_change -> FUN_00a59c10, req[0x2a] "
                     "hand_type_change -> FUN_00a47ba0; FUN_00ab5a30; req[0x1a5/0x1a6] -> FUN_00a48d80 4/8; on "
                     "player+0x4e68 bit28: bits 12|13 -> FUN_00a489e0, aim req[0x4a6] + bit2 -> FUN_00a47a50 "
                     "(ready loop), req[0] + FUN_00a45a40() -> FUN_00a47840 (row 1 walk_to_wait), else "
                     "FUN_00a478f0 (row 4 walk). Low-posture row 470 evaluator 0xab3b70: bit28 -> FUN_00a49020. "
                     "Aimed/ready row 498 evaluator 0xab4af0 (no Ghidra boundary): req[0x4a5] + !bit2 -> "
                     "FUN_00a59740 (ready begin 494/502/33 by stage), bit28 -> FUN_00a47a50 (ready loop "
                     "495/503/34). Transfer FUN_00a523d0 (thiscall player, arg count; 0 = fill): need = "
                     "cap(+0x10) - loaded(+0xa), pulled from ammo stacks FUN_00a43870(FUN_00a522a0(0)). Call "
                     "sites (return pc): 0xdc203d full mag (non-shell kinds), 0xdc208a shell-by-shell "
                     "(0x106/0x108/0x112, count from LMT 0x1b), 0xdc2196 alt, 0xdc4a32 FUN_00dc4350 (LMT 0x1e)."),
            ("bytes", "reload evaluator 0xab8250: push esi; mov esi,[esp+8]; mov eax,[esi+0x4e68]", 0x00AB8250,
             bytes.fromhex("568b7424088b86684e0000")),
            ("bytes", "ammo transfer FUN_00a523d0: push ecx; push ebp; mov ebp,ecx", 0x00A523D0,
             bytes.fromhex("51558be9")),
            ("bytes", "low-posture reload evaluator 0xab3b70: bit28 test", 0x00AB3B70,
             bytes.fromhex("568b7424088b86684e0000c1e81ca801")),
            ("bytes", "aimed/ready reload evaluator 0xab4af0: cmp byte [ecx+0x4a5],0", 0x00AB4AF0,
             bytes.fromhex("80b9a504000000")),
            ("disasm", [("transfer thunk (jmp FUN_00a523d0)", "0x00a62a70", 2),
                        ("aimed reload ready-begin helper", "0x00a59740", 2),
                        ("aimed reload ready-loop helper", "0x00a47a50", 2)]),
            ("decompile", [("ammo transfer", "FUN_00a523d0"), ("reserve slot / can reload", "FUN_00a522a0"),
                           ("reload request", "FUN_00a59870"), ("capacity", "FUN_00d7f740"),
                           ("low-posture reload completion", "FUN_00a49020"),
                           ("aimed reload ready-begin", "FUN_00a59740"),
                           ("aimed reload ready-loop", "FUN_00a47a50"),
                           ("action stage sanitizer", "FUN_00a45d60")]),
        ],
        "trace": {
            "prompt": "Leon, Mercenaries s1200. Shoot walls only. ~3 s still between trials. "
                      "T1 Wing Shooter: fire 3 shots, tap reload (partial reload), keep LT held throughout. "
                      "T2: same, but RELEASE LT as soon as the reload starts. T3: empty the mag, pull RT once "
                      "(auto-reload), hold LT. T4 shotgun: fire 3 shells, reload, let it finish; then fire 2, "
                      "reload and press RT mid-reload (interrupt). T5: keep emptying any gun until reserve runs "
                      "out, then pull RT and press reload once more. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "reload evaluator 0xab8250", "pc": 0x00AB8250, "this": None, "log": "changes",
                 "fields": [("req_aim_4a6", "ecx", 0x4A6, "u8"), ("req_fire_4a8", "ecx", 0x4A8, "u8"),
                            ("req_reload_4ae", "ecx", 0x4AE, "u8"),
                            ("action", ("esp", 4), 0xF58, "u32"), ("state_4e68", ("esp", 4), 0x4E68, "x32"),
                            ("l0_id", ("esp", 4), 0x3B4, "u16"), ("l0_frame", ("esp", 4), 0x3FC, "f32"),
                            ("slot", ("esp", 4), 0x46D8, "u32"),
                            ("mag0_a", ("esp", 4), 0x46EA, "i16"), ("mag1_a", ("esp", 4), 0x4706, "i16")]},
                # Entry state = before the transfer; EAX/AL = success. Inventory dump: 24 x 0x1c entries
                # (+5 slot, +6 kind, +0xa count/loaded, +0x10 capacity) to locate the reserve stacks.
                {"kind": "returns", "label": "ammo transfer FUN_00a523d0 (via jmp thunk 0xa62a70)", "fn": 0x00A62A70,
                 "sites": {0x00DC203D: "full", 0x00DC208A: "shell", 0x00DC2196: "alt", 0x00DC4A32: "dc4350"},
                 "fields": [("count_arg", "esp", 4, "u32"), ("slot", "ecx", 0x46D8, "u32"),
                            ("flags_4e74", "ecx", 0x4E74, "x32"), ("mode_4e90", "ecx", 0x4E90, "u32")]
                           + [f for i in range(24) for f in (
                               ("inv%02d_slot" % i, "ecx", 0x46E5 + i * 0x1C, "u8"),
                               ("inv%02d_kindmode" % i, "ecx", 0x46E6 + i * 0x1C, "x32"),
                               ("inv%02d_n" % i, "ecx", 0x46EA + i * 0x1C, "i16"),
                               ("inv%02d_cap" % i, "ecx", 0x46F0 + i * 0x1C, "i16"))]},
            ],
        },
    },
    "slide-flip-anim": {
        "title": "Session 1: slide flip 415 body animation 1:1 (layers, actor quat, root/hips/spine joint world matrices)",
        "steps": [
            ("note", "The 2026-10-17 session-1 trace omitted native player+0x4ed0 aim elevation (Lie ReadyPitch) and "
                     "the +0x4f68/+0x301c inputs to FUN_00a4a9e0's standability gate. This follow-up logs those and action "
                     "state +0x4e68/+0x4e78 alongside FUN_00a57490 motion calls and per-frame actor pos/quat, L0/L2 frames, "
                     "and world matrices of joints 0-3 for 8/411/415/418/427/446. It also records L0 blend duration, remaining "
                     "time, computed factor, and cubic control points: FUN_00fb2e60 computes the factor using FUN_00e949b0 "
                     "on layer +0x6c/+0x70, but the control values and pose-weight convention remain unverified. The frame "
                     "probe also logs camera manager eye/target, transition, and override flags. Keep camera pitch unchanged "
                     "through the flip."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat open area. Per trial: stand 2 s, sprint straight ~2 s, aim to slide, "
                      "pull the left stick straight back once during the slide (flip), keep aim held into prone, wait 3 s, "
                      "release aim and get up, stand 2 s. Turning the camera with the right stick while standing between trials is fine; keep it untouched from the sprint until back on your feet. One marker shot between trials. "
                      "3 trials. Prone extras (2026-10-18e, user protocol): (1) prone, fire twice, stand up; (2A) prone, "
                      "swap LEFT x3, stand up; (2B) prone, swap RIGHT x3, stand up; (2C) prone, swap L-R-L, stand up. "
                      "Marker shot between passes. (2026-10-18f get-up directions) Prone needs aim held: hold LT and tap sprint "
                      "with a direction (dive) or slide from a sprint. While prone, keep the stick neutral, then release LT and "
                      "at once push the stick fully FORWARD / LEFT / RIGHT / BACK with sprint held (one trial each). Re-aim the "
                      "camera freely between trials (away from walls/enemies); only keep it still from the dive to standing. "
                      "Marker shot between trials. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": [8, 411, 415, 418] + list(range(427, 439)) + [446, 447, 448, 449],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "flip frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [8, 411, 415, 418] + list(range(427, 439)) + [446, 447, 448, 449],
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("motion_634", 0x634, "u16"), ("l0_blend_duration_3f0", 0x3F0, "f32"),
                            ("l0_blend_3f4", 0x3F4, "f32"), ("l0_blend_weight_410", 0x410, "f32"),
                            ("l0_curve_p0_41c", 0x41C, "f32"), ("l0_curve_p1_420", 0x420, "f32"),
                            ("l0_frame_3fc", 0x3FC, "f32"), ("l0_end_404", 0x404, "f32"),
                            ("l2_frame_67c", 0x67C, "f32"), ("l2_blend_rem_674", 0x674, "f32"),
                            ("l2_factor_690", 0x690, "f32"), ("l0_weight_3f8", 0x3F8, "f32"),
                            ("l1_id_4f4", 0x4F4, "u16"), ("l1_weight_538", 0x538, "f32"), ("l1_frame_53c", 0x53C, "f32"),
                            ("l3_id_774", 0x774, "u16"), ("l3_weight_7b8", 0x7B8, "f32"), ("l3_frame_7bc", 0x7BC, "f32"),
                            ("mirror_2f21", 0x2F21, "u8"), ("l2_bez_c0_69c", 0x69C, "f32"), ("l2_bez_c1_6a0", 0x6A0, "f32"),
                            ("action_state_4e68", 0x4E68, "x32"), ("action_state_4e78", 0x4E78, "x32"),
                            ("mode1_timer_4f68", 0x4F68, "f32"), ("mode1_state_301c", 0x301C, "x32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("camera_eye_x", ("player", 0x3324), 0x50, "f32"),
                            ("camera_eye_y", ("player", 0x3324), 0x54, "f32"),
                            ("camera_eye_z", ("player", 0x3324), 0x58, "f32"),
                            ("camera_target_x", ("player", 0x3324), 0x70, "f32"),
                            ("camera_target_y", ("player", 0x3324), 0x74, "f32"),
                            ("camera_target_z", ("player", 0x3324), 0x78, "f32"),
                            ("camera_transition", ("player", 0x3324), 0x370, "f32"),
                            ("camera_override_flags", ("player", 0x3324), 0x4A04, "x32"),
                            ("aim_pitch_4ed0", 0x4ED0, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]
                 + matrix_fields("j0", ("joint", 0)) + matrix_fields("j1", ("joint", 1))
                 + matrix_fields("j2", ("joint", 2)) + matrix_fields("j3", ("joint", 3))},
            ],
        },
    },
    "prone-turn": {
        "title": "Prone turning (427/428 + right stick): leg turn animation, layers, yaw",
        "steps": [
            ("note", "Viewer rotates the prone body at AIM_TRACK_RATE and the legs glide. No existing trace turns in 427 (actor yaw never changed in 20 traces). Log play_motion, requests (429-432/461-465 turn rows) and all layer ids/frames per frame."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat open area. One marker shot between trials, stay still 2 s after each. Get prone with an aim dive and keep LT held throughout. T1 prone: right stick slowly right for ~2 s, then slowly left ~2 s. T2 prone: right stick fully right ~3 s (big turn, 180 deg+), then fully left ~3 s. T3 prone: quick small right-stick flicks left/right. T4 crawl forward (left stick up) while turning with the right stick. T5 prone: hold the left stick to the side (not a roll flick, just hold) for ~2 s. T6 prone: right stick fully up then down (look up/down). Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": list(range(1, 9)) + [33, 34, 35, 36] + list(range(411, 470)),
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "layer frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": list(range(1, 9)) + [33, 34, 35, 36] + list(range(411, 470)),
                 # Layer records stride 0x140 (L0 id 0x3b4; id+0x44 weight, +0x48 frame, +0x50 end),
                 # inferred from the known L0 frame 0x3fc / L1 id 0x4f4 weight 0x538 / L2 frame 0x67c / L3 id 0x774.
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("l0_id", 0x3B4, "u16"), ("l0_w", 0x3F8, "f32"), ("l0_frame", 0x3FC, "f32"), ("l0_end", 0x404, "f32"),
                            ("l1_id", 0x4F4, "u16"), ("l1_w", 0x538, "f32"), ("l1_frame", 0x53C, "f32"),
                            ("l2_id", 0x634, "u16"), ("l2_w", 0x678, "f32"), ("l2_frame", 0x67C, "f32"),
                            ("l3_id", 0x774, "u16"), ("l3_w", 0x7B8, "f32"), ("l3_frame", 0x7BC, "f32"),
                            ("l4_id", 0x8B4, "u16"), ("l4_w", 0x8F8, "f32"), ("l4_frame", 0x8FC, "f32"),
                            ("l5_id", 0x9F4, "u16"), ("l5_w", 0xA38, "f32"), ("l5_frame", 0xA3C, "f32"),
                            ("mirror_2f21", 0x2F21, "u8"),
                            ("action_state_4e68", 0x4E68, "x32"), ("action_state_4e78", 0x4E78, "x32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"), ("aim_yaw_4ec0", 0x4EC0, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]},
            ],
        },
    },
    "cover": {
        "title": "Cover + A-button traversal: wall cover (LT), low cover (A prompt), vault/climb, peek/fire, camera",
        "steps": [
            ("note", "Viewer has no cover or vaulting. User-confirmed input: any wall -> hold LT near it; "
                     "half-height object -> on-screen prompt 'A: take cover'. Rows 60-84 (fence/1m up/down/"
                     "getting_over/dash_to_getting_over), 85-300 cover (begin/loop/walk/peeping/weapon_ready/end, "
                     "sides by tflags), 411-415 slides, 450-453 lying/slide to cover. Logs play_motion, requests, "
                     "per-frame layers (L0-L5 offsets verified on the prone-turn trace) AND the camera "
                     "(QFPS entry/yaw/elevation, smoother, player camera eye/target, view matrix)."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "QFPS pose blend call FUN_00616320", 0x00625099, bytes.fromhex("e88212ffff")),
            ("bytes", "camera smoother FUN_00600c50 entry", 0x00600C50, bytes.fromhex("558bec83e4f0")),
        ],
        "trace": {
            "prompt": "Leon, handgun, a spot with a full-height wall AND a half-height object (crate/low wall), no enemies close. "
                      "One marker shot between trials (away from the wall), then 2 s with no input. "
                      "WALL COVER (LT): T1 walk to the wall, hold LT next to it to take cover, wait 2 s, let go of LT to leave. "
                      "T2 in wall cover: move left along the wall to the end, then right to the other end. "
                      "T3 in wall cover at an edge: aim out (peek), fire once, release; then the other edge. "
                      "T4 run at the wall and hold LT to take cover from the run. "
                      "LOW COVER (A prompt): T5 walk to the half-height object, press A at the prompt, wait 2 s, leave cover. "
                      "T6 in low cover: move left/right along it; from each side, aim to peek around the side, then return to cover. While side-peeking, separately turn the camera through 180 degrees with the right stick and note if it exits to prone. Then test over-cover aim from BOTH the left and right positions: hold the left stick in the direction needed to peek and sustain the top aim. While still visibly aiming over the top, keep that left-stick direction held as required and use the right stick up, center, down, center, left, center, right, center; then turn the camera through 180 degrees and note whether it exits to standing aim or prone. Record any left-stick movement/walking as part of the input, not as a neutral-stick comparison. Fire once and release. "
                      "T7: first confirm that pressing A from low cover does not vault (user-observed). To compare object vaultability, leave cover before each attempt, then use the same A + forward approach on two half-height objects: one known vaultable and one suspected cover-only/non-vaultable. Record whether 78→179 occurs and whether Leon physically crosses the object; keep this separate from T8's open-area A-without-object control. "
                      "A WITHOUT COVER: T8 walk at the half-height object and press A without stopping (vault over, no cover). "
                      "T9 run/sprint at it and press A. T10 in the open, away from any object: tap A standing, then tap A while walking; record the walking+A animation behavior as observed (the user reports it also occurs in the original game, so don't treat it as a viewer regression). "
                      "T11 (optional) slide (sprint + LT) into the low object. "
                      "Exit via the in-game menu. The game runs slower than usual under the probes; that is fine.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": COVER_ACTIONS,
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "QFPS pose blend FUN_00616320 call", "pc": 0x00625099, "this": None,
                 "log": "every",
                 "fields": [("selected_entry", "esi", 0x2C0, "u32"),
                            ("q_elevation", "esi", 0x290, "f32"), ("q_yaw", "esi", 0x294, "f32"),
                            ("blend_elevation", "esp", 4, "f32"), ("blend_yaw", "esp", 8, "f32"),
                            ("crossfade_remaining", "esi", 0x19F0, "f32")]},
                {"kind": "at", "label": "camera smoother FUN_00600c50", "pc": 0x00600C50, "this": None,
                 "log": "every",
                 "fields": [("smoother_vt", "ecx", 0, "x32"), ("smoother_flags", "ecx", 0x1B0, "x32"),
                            ("smooth_dt_arg", "esp", 4, "f32"), ("r_240", "ecx", 0x240, "f32")]
                 + [("in_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x90), ("tgt", 0xA0)) for i, c in enumerate("xyz")]
                 + [("prev_out_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x50), ("tgt", 0x70)) for i, c in enumerate("xyz")]
                 + [("M%d%d" % (i // 4, i % 4), "ecx", 0x200 + 4 * i, "f32") for i in (0, 2, 12, 13, 14)]},
                {"kind": "at", "label": "layer frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": COVER_ACTIONS,
                 "fields": LAYER_FIELDS + [
                            ("camera_eye_x", ("player", 0x3324), 0x50, "f32"),
                            ("camera_eye_y", ("player", 0x3324), 0x54, "f32"),
                            ("camera_eye_z", ("player", 0x3324), 0x58, "f32"),
                            ("camera_target_x", ("player", 0x3324), 0x70, "f32"),
                            ("camera_target_y", ("player", 0x3324), 0x74, "f32"),
                            ("camera_target_z", ("player", 0x3324), 0x78, "f32"),
                            ("camera_transition", ("player", 0x3324), 0x370, "f32"),
                            ("camera_override_flags", ("player", 0x3324), 0x4A04, "x32"),
                            ("cam_ctrl_vt", ("player", 0x3324, 0x1B0), 0, "x32")]
                           + [("m%d%d" % (i // 4, i % 4), "eax", 4 * i, "f32") for i in range(16)]},
            ],
        },
    },
    "drop-down": {
        "title": "Surface traversal: sprint drop, prompted drop, slide-to-cover, climb-up",
        "steps": [
            ("note", "Focused traversal trace for the s1200 open square/subway route and the separate drop-down location. No ledge action or surface-bit meaning is assumed; per-frame height/action samples distinguish falling, prompted 1m/2m down, slide-down-to-cover, and climb-up routes. Keep locations and trials separate; avoid enemies."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "requestAction FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx", 0x00A45EF0,
             bytes.fromhex("5356578bf9")),
        ],
        "trace": {
            "prompt": "Use s1200, Leon with handgun, and keep the camera mostly fixed. Stand still about 2 s before and after each trial; the pad log timestamps input. T1 OPEN SQUARES / SUBWAY: go to the square sections that were previously closed but are now open. Sprint across the same square section into the subway drop as you do in the retail game; release controls on landing and record whether the path is open, the exact prompt (if any), and whether Leon crosses/falls/lands. T2 OTHER DROP AREA: go to the separate area where retail Leon can drop down but the viewer currently cannot. Repeat the retail approach/input once; record prompt text and whether the action starts or is blocked. Do not combine locations. If time allows, on the first location separately test a prompted A drop and a sprint+LT slide/drop-to-cover, waiting for landing between trials. Repeat only a clean failed route once. Exit via the in-game menu. Probes slow the game; keep trial order and locations explicit; do not infer success from the action name alone.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": DROP_DOWN_ACTIONS,
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("action_state_4e68", 0x4E68, "x32"),
                            ("action_state_4e78", 0x4E78, "x32")]},
                {"kind": "at", "label": "traversal per-frame layer/height/state", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": DROP_DOWN_ACTIONS,
                 "fields": LAYER_FIELDS + [
                            ("action_state_4e84", 0x4E84, "x32"), ("action_selector_4e88", 0x4E88, "u8"),
                            ("action_timer_4f48", 0x4F48, "f32"), ("raw_state_4f68", 0x4F68, "x32"),
                            ("event_word_4c0", 0x4C0, "x32")]},
            ],
        },
    },
    "ladder": {
        "title": "Ladder source trace (unfiltered motion plus caller)",
        "steps": [
            ("note", "Sweep83 ladder caller trace. Sweep82 established that action 0x80000000 runs the ascent, with slot15 motions 0xF00-0xF07; this adds the wrapper's high-level return address so the state handler can be identified. Fire one marker shot at the bottom, wait 1 s, tap the ladder prompt once, stay neutral during ascent, then do the usual crouch/exit action at the top and wait 2 s. Record the exit input; prior action24 was pl_act_gadget and is not confirmed as crouch."),
            ("bytes", "play_motion FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "shared wrapper at 00a45890: ret 0x18 after 28-byte indirect-call args", 0x00A45890,
             bytes.fromhex("8b542418f30f10442414")),
            ("bytes", "slot-bank replacement FUN_00fa86f0 entry: push ebx; load dest slot; push esi; mov esi,ecx", 0x00FA86F0,
             bytes.fromhex("538b5c240c568bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "requestAction FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx", 0x00A45EF0,
             bytes.fromhex("5356578bf9")),
            # Sweep87 (IMPLEMENTED in viewer TRAVERSE_LADDER_CLIMB): cSmVLadderAct_Climb update. State +0x14:
            # 0 align (FUN_00ad33f0) + play 0xF00 (0xF0A if +0x10==2); 1 on clip end: n=+0x30 < count ->
            # 0xF02+2*(n&1), y = ladder_top - (count-n-1)*50 - 200; else terminal 0xF06+2*(n&1)
            # (0xF0E+2*(n&1) when +0x2d in {0,3,5..} and ladder+0x3055==0); 2 -> 10 exit (mode +0x2c==0 ->
            # FUN_00a68b60(1,-1,0) = REQ 0 from 0x00a68c50).
            ("bytes", "ladder climb update FUN_00ca3580 entry: push ebp; mov ebp,esp; and esp,-16", 0x00CA3580,
             bytes.fromhex("558bec83e4f083ec3453")),
            # count = ROUND((mHeight@ladder+0x3050 - 200) * 0.02 + 0.5): s1200 h600 -> 8, s1202 h550 -> 7.
            ("bytes", "ladder step count FUN_00ca1e80: sub esp,0xc; fld [ecx+0x3050] (mHeight)", 0x00CA1E80,
             bytes.fromhex("83ec0cd98150300000")),
            ("bytes", "ladder bank install FUN_00ca42c0 (ladder slot1 bank -> player slot15)", 0x00CA42C0,
             bytes.fromhex("83ec2c568bf1")),
            # Sweep 88: init sets +0x30 n=(+0x10==2) and the per-parity re-seat table via
            # cSmVLadder_localToWorld (0x00AD3020, yaw+pi): player A=(-40,0,1.171) @+0x40 (even n, F02),
            # B=(-41.997,0,1.171) @+0x50 (odd n, F04). Update case 1 snaps actor xz to it each step.
            ("bytes", "ladder climb init cSmVLadderAct_Climb_init 0x00CA4A00 (rung-line table)", 0x00CA4A00,
             bytes.fromhex("558bec83e4f081eca800")),
        ],
        "trace": {
            "prompt": "Sweep83 caller capture on the same s1200 ladder. Leon, quiet area. At the bottom fire one shot as a marker, wait 1 s, tap the on-screen ladder prompt once, then stay neutral through the ascent. At the top do the usual crouch/exit action once and wait 2 s. Record which control exits the ladder. The trace will include high-level callsite candidates for slot15 motions; action24 in the previous run was pl_act_gadget, not confirmed crouch. Probes slow the game.",
            "probes": [
                # Do not action-filter: the climb-up interval uses a transient action sentinel.
                {"kind": "at", "label": "ladder play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            # The shared wrapper pushes 28 bytes before CALL; validate this caller candidate in the trace.
                            ("state_return_candidate", "esp", 0x20, "x32"),
                            ("slot15_bank_ptr", "ecx", 0xE40, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "ladder slot-bank replacement FUN_00fa86f0", "pc": 0x00FA86F0, "this": None,
                 "log": "every", "fields": [("caller", "esp", 0, "x32"), ("replacement_bank_ptr", "esp", 4, "x32"),
                            ("dest_slot", "esp", 8, "u32")] +
                            [("slot%d" % slot, "ecx", 0xE04 + 4 * slot, "x32") for slot in range(16)]},
                {"kind": "at", "label": "ladder requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("action_state_4e68", 0x4E68, "x32"),
                            ("action_state_4e78", 0x4E78, "x32")]},
                {"kind": "at", "label": "ladder per-frame action/pose/height", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "fields": LAYER_FIELDS + [("action_state_4e84", 0x4E84, "x32"),
                            ("action_selector_4e88", 0x4E88, "u8"), ("action_timer_4f48", 0x4F48, "f32"),
                            ("raw_state_4f68", 0x4F68, "x32"), ("event_word_4c0", 0x4C0, "x32")]},
            ],
        },
    },
    "high-drop": {
        "title": "Falls and landings from elevated objects (multiple heights)",
        "steps": [
            ("note", "High-drop trace. Captures player actions/motions and per-frame world height across ordinary falls, prompted drops, and landing/recovery. Do not assume generic fall action 630 is used; all requestAction changes are recorded and 630 is only one monitored candidate. Use safe, known landing areas; do not combine with ladder trials."),
            ("bytes", "play_motion FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "requestAction FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx", 0x00A45EF0,
             bytes.fromhex("5356578bf9")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet area with at least two safe elevated objects of clearly different heights and unobstructed lower floors. Keep the camera mostly fixed. For each height, stand still 2 s, then step/walk off without A or LT; do not hold the stick after leaving the edge, and wait for landing/recovery. If that object offers an explicit drop prompt, repeat as a separate trial by tapping A once at the prompt. Do not jump unless the game requires it to leave the object. Record which object/height, the exact prompt, whether the edge was walked off or prompted, and any landing damage/roll/get-up. Allow 2 s neutral time between trials; use one marker shot to separate heights. Exit normally through the in-game menu. Probes slow the game; use one fall per trial.",
            "probes": [
                {"kind": "at", "label": "high-drop play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": DROP_DOWN_ACTIONS,
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "high-drop requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("action_state_4e68", 0x4E68, "x32"),
                            ("action_state_4e78", 0x4E78, "x32")]},
                {"kind": "at", "label": "high-drop per-frame action/pose/height", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": DROP_DOWN_ACTIONS,
                 "fields": LAYER_FIELDS + [("action_state_4e84", 0x4E84, "x32"),
                            ("action_selector_4e88", 0x4E88, "u8"), ("action_timer_4f48", 0x4F48, "f32"),
                            ("raw_state_4f68", 0x4F68, "x32"), ("event_word_4c0", 0x4C0, "x32")]},
            ],
        },
    },
    "cover-camera": {
        "title": "Low-cover camera framing (minimal one-breakpoint trace)",
        "steps": [
            ("note", "Camera-only follow-up to the full cover trace. Deliberately omits the high-frequency QFPS and FUN_00600c50 smoother breakpoints that caused debugger stalls; keep one per-frame player-camera sampler and the gamepad logger."),
        ],
        "trace": {
            "prompt": "Use one familiar half-wall/low-cover object in a quiet area; keep the same object and location for the full trace. First stand still 2 s, then enter low cover, wait with both sticks neutral 2 s, side-walk to one edge and hold still, LT-peek/aim there with sticks neutral 2 s, release back to cover, repeat on the other edge. At each side, slowly pan the camera with the right stick left then right while remaining in the same cover action, then return the right stick to center. Finish by leaving cover and stand still 2 s. Do not sprint or press A/L3; exit normally through the in-game menu. The pad log records inputs. Avoid repeated marker shots.",
            "probes": [
                {"kind": "at", "label": "low-cover camera/player pose (single per-frame hook)", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": list(range(1, 9)) + [33, 34, 35, 36, 127, 129, 133, 134, 135, 138, 139, 140, 141, 142, 143, 144, 145, 146, 171, 172, 173],
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("mirror_2f21", 0x2F21, "u8"), ("action_state_4e68", 0x4E68, "x32"),
                     ("cam_eye_x", ("player", 0x3324), 0x50, "f32"),
                     ("cam_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("cam_eye_z", ("player", 0x3324), 0x58, "f32"),
                     ("cam_target_x", ("player", 0x3324), 0x70, "f32"),
                     ("cam_target_y", ("player", 0x3324), 0x74, "f32"),
                     ("cam_target_z", ("player", 0x3324), 0x78, "f32"),
                     ("cam_transition", ("player", 0x3324), 0x370, "f32"),
                     ("cam_override_flags", ("player", 0x3324), 0x4A04, "x32"),
                     ("cam_ctrl_vt", ("player", 0x3324, 0x1B0), 0, "x32"),
                 ]},
            ],
        },
    },
    "camera-traversal": {
        "title": "Step-up and slide/drop-to-cover camera (single per-frame sampler)",
        "steps": [
            ("note", "Focused camera trace for step-up and 81→129 slide/drop-to-cover motion. One per-frame sampler records native player position/orientation and camera eye/target; no QFPS or smoother breakpoint, so it should avoid the debugger stalls of the full cover profile."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Use s1200, Leon, and keep the camera stick neutral. Stand still 2 s before each trial. T1 STEP-UP: at a safe object with a noticeable step-up, walk onto it and back down twice (no sprint, A, or LT); note the exact object and wait 2 s after each transition. T2 SLIDE/DROP TO COVER: at the edge/object where the viewer's slide/drop-to-cover route is reproducible, perform the same sprint + cover/drop input that triggers action 81; release movement once 81 starts and wait through 129 until the camera settles. Repeat once only if clean. Exit via the in-game menu. Pad input is timestamped. If action81→129 does not occur, describe the exact object and prompt; do not substitute a different route.",
            "probes": [
                {"kind": "at", "label": "slide/drop camera and player pose", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": list(range(1, 9)) + list(range(60, 85)) + [127, 129] + list(range(411, 416)) + list(range(450, 454)),
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("cam_eye_x", ("player", 0x3324), 0x50, "f32"),
                     ("cam_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("cam_eye_z", ("player", 0x3324), 0x58, "f32"),
                     ("cam_target_x", ("player", 0x3324), 0x70, "f32"),
                     ("cam_target_y", ("player", 0x3324), 0x74, "f32"),
                     ("cam_target_z", ("player", 0x3324), 0x78, "f32"),
                     ("cam_transition", ("player", 0x3324), 0x370, "f32"),
                     ("cam_override_flags", ("player", 0x3324), 0x4A04, "x32"),
                 ]},
            ],
        },
    },
    "slide-81": {
        "title": "Native 81 slide/drop-to-cover camera (minimal, single hook)",
        "steps": [
            ("note", "The only capture that can settle the 81 camera collapse. One per-frame hook records player pose and the camera manager's eye/target; no QFPS/smoother/request hooks, so the run stays short. Action 129 rows prove the camera path works; 81 has zero camera rows in every existing trace."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "s1200, Leon, handgun. Go to the known edge where the viewer reproduces 81->129. Stand still 2 s with the camera stick neutral, then perform the same sprint + cover/drop input once. Release movement the moment action 81 starts and wait through 129 until the camera settles. Do not retry a different object. Exit via the in-game menu. The trace should be under 30 s.",
            "probes": [
                {"kind": "at", "label": "81 camera and player pose", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [81, 129, 411, 415, 453],
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("cam_eye_x", ("player", 0x3324), 0x50, "f32"),
                     ("cam_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("cam_eye_z", ("player", 0x3324), 0x58, "f32"),
                     ("cam_target_x", ("player", 0x3324), 0x70, "f32"),
                     ("cam_target_y", ("player", 0x3324), 0x74, "f32"),
                     ("cam_target_z", ("player", 0x3324), 0x78, "f32"),
                     ("cam_transition", ("player", 0x3324), 0x370, "f32"),
                     ("cam_override_flags", ("player", 0x3324), 0x4A04, "x32"),
                 ]},
            ],
        },
    },
    "cover-wall-a": {
        "title": "Full-height wall-cover A toggle (single low-overhead trace)",
        "steps": [
            ("note", "Isolate A-button behavior in full-height wall cover. One per-frame player hook records action/motion/layers; the built-in pad logger timestamps A and LT. No QFPS, requestAction, play_motion, or camera-smoother breakpoints."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet area at a familiar FULL-HEIGHT wall that allows LT cover (not a half-wall). Stand next to it and hold LT to enter cover; wait 2 s with both sticks neutral. Keep LT held: tap/release A once, wait 2 s for the pose to settle, tap/release A a second time, wait 2 s. Then release LT to leave cover and exit through the in-game menu. Do not move either stick, aim, fire, press sprint/L3, or test another object. The pad log records A/LT timing.",
            "probes": [
                {"kind": "at", "label": "full-height cover toggle frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": COVER_WALL_A_ACTIONS,
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("motion_634", 0x634, "u16"), ("l0_id", 0x3B4, "u16"),
                     ("l0_frame", 0x3FC, "f32"), ("l0_end", 0x404, "f32"), ("l2_frame", 0x67C, "f32"),
                     ("mirror_2f21", 0x2F21, "u8"),
                 ]},
            ],
        },
    },
    "standing-melee": {
        "title": "Standing melee inputs, action chain, and animation layers",
        "steps": [
            ("note", "Isolate standing melee from prompt/context actions and exhaustion. Gamepad logging timestamps RT/LT and stick input; per-frame action/layer capture plus requestAction/play_motion show the resulting chain."),
            ("bytes", "FUN_00a57490 play_motion entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame player hook", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat open area, no enemy or melee prompt. Do not use gunshots as markers: RT is the test input and the pad logger timestamps it. Hold the camera steady. T1 stand still 2 s, tap/release RT once, wait for the animation to finish and return to idle. T2 repeat, then tap/release RT again about 1 s after the first press (during the first strike). T3 make two fresh trials: second RT tap early (~0.3 s after the first) and late (~1.8 s after the first). T4 stand still and hold RT for about 2 s, then release. T5 walk slowly forward and tap/release RT once, then stop. Optional control: stand still, hold LT for a full second (so it is not a quick shot), then tap RT once while still holding LT, release both. Do not press A/L3 or trigger a contextual melee prompt. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "standing melee play_motion", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": STANDING_MELEE_ACTIONS,
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"),
                            ("motion", "esp", 8, "x32"), ("a3", "esp", 0xC, "f32"),
                            ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "standing melee requestAction", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "standing melee action/layer frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": STANDING_MELEE_ACTIONS,
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("l0_id", 0x3B4, "u16"),
                            ("l0_frame", 0x3FC, "f32"), ("l0_end", 0x404, "f32"),
                            ("l0_remaining", 0x3F4, "f32"), ("l0_weight", 0x3F8, "f32"),
                            ("l2_id", 0x634, "u16"), ("l2_frame", 0x67C, "f32"),
                            ("l2_remaining", 0x674, "f32"), ("l2_weight", 0x678, "f32"),
                            ("action_state_4e68", 0x4E68, "x32"), ("action_state_4e78", 0x4E78, "x32"),
                            ("walk_to_wait_flags_4e84", 0x4E84, "x32"), ("walk_to_wait_seed_4e88", 0x4E88, "u8"),
                            ("idle_sector_target_5028", 0x5028, "f32"), ("idle_sector_current_502c", 0x502C, "f32"),
                            ("idle_sector_5030", 0x5030, "u32"), ("idle_sector_next_5034", 0x5034, "u32"),
                            ("idle_sector_transition_count_5038", 0x5038, "u32"), ("idle_sector_angle_503c", 0x503C, "f32"),
                            ("idle_sector_transition_5040", 0x5040, "u32"), ("walk_to_wait_sync_frame_067c", 0x067C, "f32"),
                            ("action_timer_4f48", 0x4F48, "f32"), ("stamina_3b00", 0x3B00, "f32"),
                            ("status_2a08", 0x2A08, "x32"), ("stick_4e98", 0x4E98, "f32"),
                            ("camera_yaw_4e9c", 0x4E9C, "f32")]},
            ],
        },
    },
    "side-dive": {
        "title": "Session 2: sideways dive/roll (419-422) input gates, motions, and transitions",
        "steps": [
            ("note", "Static: aim + dash button + stick: fwd 411, back 420, sides 421/422 dives (FUN_00a48d80 flags "
                     "0x2/0x4/0x8; rows 419-422 FUN_00abf710 -> event31 -> FUN_00a5ae10 recovery). Viewer has prone "
                     "rolls only. Log requests, every play_motion call, and per-frame pose for actions 1-8, 411, "
                     "419-433, 446, 447; pad log gives the buttons."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat open area. One marker shot between trials, stand still 2 s after each. "
                      "T1 aim + dash + stick FORWARD, steer the stick left/right during the dive, keep aim until prone, release. "
                      "T2 forward dive, release aim about halfway through the dive (not at once, not at the end). "
                      "T3 forward dive and keep shooting (RT) during the dive. T4 left dive and shoot during it. "
                      "T5 forward dive, hold aim into prone, roll left once, release aim. "
                      "T6 forward dive, hold aim into prone, crawl forward, release aim while still crawling. "
                      "T7 like T6 but release aim right as a roll ends. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": list(range(1, 9)) + [33, 34, 35, 36, 84] + list(range(411, 450)) + [578],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "dive frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": list(range(1, 9)) + [33, 34, 35, 36, 84] + list(range(411, 450)) + [578],
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("motion_634", 0x634, "u16"), ("l0_blend_3f4", 0x3F4, "f32"), ("l0_frame_3fc", 0x3FC, "f32"),
                            ("l0_end_404", 0x404, "f32"), ("l2_frame_67c", 0x67C, "f32"),
                            ("l1_id_4f4", 0x4F4, "u16"), ("l1_weight_538", 0x538, "f32"),
                            ("l3_id_774", 0x774, "u16"), ("mirror_2f21", 0x2F21, "u8"),
                            ("action_state_4e68", 0x4E68, "x32"), ("action_state_4e78", 0x4E78, "x32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]},
            ],
        },
    },
    "dive-cam": {
        "title": "Aim+dash side/back dives 420-422: camera eye/target, actor pose, and motions through prone/get-up",
        "steps": [
            ("note", "2026-10-19: side-dive traces logged motions/pose but only cam_yaw (+0x4e9c). Viewer headless "
                     "right dive (422) loses the body from frame: eye drops/clamps to ~25-30 cm from the root in prone. "
                     "Log camera manager eye/target/transition/override (player+0x3324, as slide-flip-anim) per frame for "
                     "the ready -> dive -> 427 -> get-up chain."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat OPEN area (no walls within ~4 m to either side). Marker shot between "
                      "trials; do not touch the right stick from the dive until standing again. "
                      "T1 aim, dash + stick LEFT, release the stick, keep aim 2 s in prone, release aim. "
                      "T2 same, RIGHT. T3 same, BACK. T4 LEFT dive, release aim during the dive. "
                      "T5 RIGHT dive, keep stick held right after landing (crawl) 2 s, release aim. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": [1, 33, 34, 36, 84, 413] + list(range(419, 434)) + [446, 447],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "dive cam frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [1, 33, 34, 36, 84, 413] + list(range(419, 434)) + [446, 447],
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("motion_634", 0x634, "u16"), ("l0_frame_3fc", 0x3FC, "f32"), ("l0_end_404", 0x404, "f32"),
                            ("l2_frame_67c", 0x67C, "f32"), ("l1_id_4f4", 0x4F4, "u16"),
                            ("l3_id_774", 0x774, "u16"), ("mirror_2f21", 0x2F21, "u8"),
                            ("action_state_4e68", 0x4E68, "x32"), ("action_state_4e78", 0x4E78, "x32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("aim_pitch_4ed0", 0x4ED0, "f32"),
                            ("camera_eye_x", ("player", 0x3324), 0x50, "f32"),
                            ("camera_eye_y", ("player", 0x3324), 0x54, "f32"),
                            ("camera_eye_z", ("player", 0x3324), 0x58, "f32"),
                            ("camera_target_x", ("player", 0x3324), 0x70, "f32"),
                            ("camera_target_y", ("player", 0x3324), 0x74, "f32"),
                            ("camera_target_z", ("player", 0x3324), 0x78, "f32"),
                            ("camera_transition", ("player", 0x3324), 0x370, "f32"),
                            ("camera_override_flags", ("player", 0x3324), 0x4A04, "x32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]},
            ],
        },
    },
    "slide-steer": {
        "title": "Slide 411 hard left/right steering: all motion layers, spine joints, camera (user: directional slide looks off)",
        "steps": [
            ("note", "Static: 411 update 0xdca2a0 plays only paired body 200 (or 0xbe with flag 0x20) and steers via "
                     "FUN_00dbd490: +0x4ecc override, else (+0x4e78 bit1) stick +0x4e98 clamped to +-90 (0 if >=135) minus "
                     "deadband cfg+0x74 -> fixed +-60 deg/s (no min-to-target). No lean motion call found, so a lateral "
                     "lean must come from another layer/IK; existing traces only cover small stick angles (|a|<=28) and "
                     "never logged L1/L3/L4/L5 during hard steering."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat OPEN area. Marker shot between trials, do not touch the right stick. "
                      "T1 sprint ~2 s, slide, then hold the left stick FULL LEFT for the whole slide, keep aim into prone, release aim. "
                      "T2 same, FULL RIGHT. T3 same but without aim (let it get up by itself). "
                      "T4 slide and flick left then right during the slide. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": [7, 8, 411, 413, 415, 418, 427, 428, 446, 447, 449],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("flag_3b68", 0x3B68, "u8"), ("mirror_2f21", 0x2F21, "u8")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "slide steer frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every", "actions": [7, 8, 411, 413, 415, 418, 427, 428, 446, 447, 449],
                 "fields": LAYER_FIELDS + [
                            ("steer_override_4ecc", 0x4ECC, "f32"),
                            ("camera_eye_x", ("player", 0x3324), 0x50, "f32"),
                            ("camera_eye_y", ("player", 0x3324), 0x54, "f32"),
                            ("camera_eye_z", ("player", 0x3324), 0x58, "f32"),
                            ("camera_target_x", ("player", 0x3324), 0x70, "f32"),
                            ("camera_target_y", ("player", 0x3324), 0x74, "f32"),
                            ("camera_target_z", ("player", 0x3324), 0x78, "f32"),
                            ("camera_transition", ("player", 0x3324), 0x370, "f32")]
                 + matrix_fields("j0", ("joint", 0)) + matrix_fields("j1", ("joint", 1))
                 + matrix_fields("j2", ("joint", 2)) + matrix_fields("j3", ("joint", 3))},
            ],
        },
    },
    "exhausted-upper": {
        "title": "Session 2 (Mercenaries): exhausted state (stamina <= 450 gate): melee 391/373, exhausted locomotion, upper layers",
        "steps": [
            ("note", "Viewer status: exhausted locomotion uses the InA upper bank and Action391 plays AcA80/81, but the "
                     "reported in-game torso freeze is not matched to native state. The viewer stamina tick (sprint "
                     "drain 150/s, regen 100/s) is unsourced; native regen FUN_00a63c50 = dt * player+0x3b10 * mode "
                     "multiplier, and no sprint drain is established. Log stamina +0x3b00/+0x3b04/+0x3b08/+0x3b0c/"
                     "+0x3b10 and status +0x2a08 every frame for idle/walk/run/dash and the melee actions, plus layers "
                     "0-3 (base 0x3b0 + 0x140*i: +4 motion, +0x40 blend duration, +0x44 remaining, +0x4c frame, "
                     "+0x60 blend factor, +0x6c/+0x70 Bezier controls) and motion words of layers 4-7. Do not infer a "
                     "freeze from action ID alone."),
            ("bytes", "FUN_00a57490 entry: push esi; push edi; mov edi,[esp+0x10]; mov esi,ecx", 0x00A57490,
             bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "No Mercy Mercenaries (solo), Leon. Drain stamina with melee action prompts (shoot a zombie in "
                      "the spot that staggers it, then press melee at the prompt); slides also cost 100. Sprint and "
                      "normal melee do not drain (run 1, 2026-10-18 11:20). Frame/play_motion logging only starts once "
                      "stamina <= 450 or the exhausted bit is set, so the drain phase costs nothing extra; just play "
                      "normally. Once Leon is visibly exhausted, if you can get clear of enemies: T1 stand still 3 s; "
                      "T2 walk forward 3 s; T3 sprint 3 s; T4 press melee once without a prompt, then wait; T5 stand "
                      "until the bar refills. Do the exhausted T1-T5 sequence 1-2 times if possible. Gunshots are not "
                      "markers in this run; tell the agent roughly which steps you managed. Exit via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "play_motion exhausted/normal melee", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "gate": [(0x3B00, "f32", "<=", 450.0), (0x2A08, "x32", "&", 0x8)],
                 "fields": [("caller", "esp", 0, "x32"), ("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("a3", "esp", 0xC, "f32"), ("a4", "esp", 0x10, "f32"), ("a5", "esp", 0x14, "f32"),
                            ("a6", "esp", 0x18, "x32"), ("a7", "esp", 0x1C, "x32"),
                            ("stamina_3b00", 0x3B00, "f32")]},
                {"kind": "at", "label": "requestAction melee/exhaustion", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("stamina_3b00", 0x3B00, "f32")]},
                {"kind": "at", "label": "exhausted melee/locomotion player frame", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every", "gate": [(0x3B00, "f32", "<=", 450.0), (0x2A08, "x32", "&", 0x8)],
                 "fields": [("stamina_3b00", 0x3B00, "f32"), ("stamina_max_3b04", 0x3B04, "f32"),
                            ("stamina_inf_3b08", 0x3B08, "f32"), ("stamina_usable_3b0c", 0x3B0C, "x32"),
                            ("regen_mult_3b10", 0x3B10, "f32"),
                            ("pos_x", 0x50, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                            ("aim_pitch_4ed0", 0x4ED0, "f32"), ("stick_4e98", 0x4E98, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]
                 + [f for i in range(4) for f in (
                     ("l%d_motion" % i, 0x3B4 + 0x140 * i, "u16"), ("l%d_flags" % i, 0x3BC + 0x140 * i, "x32"),
                     ("l%d_blend_dur" % i, 0x3F0 + 0x140 * i, "f32"), ("l%d_blend_rem" % i, 0x3F4 + 0x140 * i, "f32"),
                     ("l%d_frame" % i, 0x3FC + 0x140 * i, "f32"), ("l%d_factor" % i, 0x410 + 0x140 * i, "f32"),
                     ("l%d_bez_c0" % i, 0x41C + 0x140 * i, "f32"), ("l%d_bez_c1" % i, 0x420 + 0x140 * i, "f32"))]
                 + [("l%d_motion" % i, 0x3B4 + 0x140 * i, "u16") for i in range(4, 8)]
                 + matrix_fields("j0", ("joint", 0)) + matrix_fields("j1", ("joint", 1))
                 + matrix_fields("j2", ("joint", 2)) + matrix_fields("j3", ("joint", 3))},
            ],
        },
    },
    "slide-flip-camera": {
        "title": "Slide flip 415: camera smoother inputs/flags/reference vs actor yaw",
        "steps": [
            ("note", "Viewer 415 camera turns ~30 deg ahead of native mid-flip (clip frame ~15: viewer -39, native -7) after the 2026-10-17 reference-yaw fix. Unknown: whether FUN_00600c50 runs the +0x1b3 player-local branch during 415 (rotating with the actor) or the world-space branch, its base +0x250, and the raw keyed input eye/target before smoothing. Log every smoother call (flags, dt, r, base, in/out eye/target, +0x200 matrix) and per-frame player pos/quat/frame/motion plus the active camera child pointer/vtable/timer for actions 411/415/427 (correlate by timestamp).")
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat open area, no gunshots except one marker. Per trial: stand 2 s, sprint straight ~2 s, aim to start the slide, then pull the left stick straight back once during the slide to trigger the flip, keep aim held so you go prone, wait 3 s, release aim, stand 2 s. Fire one marker shot between trials. Do 3 trials.",
            "probes": [
                {"kind": "at", "label": "FUN_00600c50 smoother entry", "pc": 0x00600C50,
                 "this": None, "log": "every",
                 "fields": [("smoother_vt", "ecx", 0, "x32"), ("smoother_flags", "ecx", 0x1B0, "x32"),
                            ("smooth_dt_arg", "esp", 4, "f32"), ("r_240", "ecx", 0x240, "f32"),
                            ("base_250", "ecx", 0x250, "f32")]
                 + [("in_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x90), ("tgt", 0xA0)) for i, c in enumerate("xyz")]
                 + [("out_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x50), ("tgt", 0x70)) for i, c in enumerate("xyz")]
                 + [("M%d%d" % (i // 4, i % 4), "ecx", 0x200 + 4 * i, "f32") for i in range(16)]},
                {"kind": "at", "label": "slide/flip/prone player frame", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every", "actions": [411, 415, 427],
                 "fields": [
                     ("follow_target", ("player", 0x3324), 0x80, "x32"),
                     ("cam_child", ("player", 0x3324), 0x1B0, "x32"),
                     ("cam_child_vt", ("player", 0x3324, 0x1B0), 0x0, "x32"),
                     ("child_timer", ("player", 0x3324, 0x1B0), 0x358, "f32"),
                     ("child_smooth_140", ("player", 0x3324, 0x1B0), 0x140, "f32"),
                     ("mgr_flags_530", ("player", 0x3324), 0x530, "x32"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("frame_3fc", 0x3FC, "f32"), ("motion_634", 0x634, "u16"),
                     ("stick_4e98", 0x4E98, "f32"), ("cam_yaw_4e9c", 0x4E9C, "f32")]}
            ],
        },
    },
    "camera-jitter": {
        "title": "Right-stick camera: per-frame stick integration, QFPS yaw/elevation, smoother, final view (jitter)",
        "steps": [
            ("note", "Native right-stick look: FUN_00615c40 (this = QFPS child, stack: player, dt, &elevation, "
                     "&yaw, aim-mode byte) reads the stick via FUN_00abc8d0 (0.3/0.3 dead zones, invert options), "
                     "then elevation += table[DAT_0186e23c+0xd88+speed*4]*dt*y, yaw -= table[+0xdb4+speed*4]*dt*x*"
                     "child+0x348 (speed = FUN_005542d0 camera-speed option); the aim path uses child+0x340/+0x344. "
                     "Elevation clamps to +-1, yaw wraps (FUN_00e4e370). The QFPS output then goes through the "
                     "camera-manager smoother FUN_00600c50 (eye/aim blended in the follow-target frame, ported as "
                     "smooth_camera in play.rs). Viewer jitter while walking: log every stage per frame so the "
                     "per-frame yaw step, dt, smoother in/out and player position can be compared against "
                     "CAM_TRACE=1 output of the viewer. Pad log adds raw stick axes (event 'axis')."),
            ("bytes", "FUN_00615c40 entry: push ebx; push esi; push edi; mov edi,[esp+0x10]", 0x00615C40,
             bytes.fromhex("5356578b7c2410")),
            ("bytes", "FUN_00600c50 entry: push ebp; mov ebp,esp; and esp,-16", 0x00600C50,
             bytes.fromhex("558bec83e4f0")),
            ("bytes", "QFPS pose blend call FUN_00616320", 0x00625099, bytes.fromhex("e88212ffff")),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat open area with something vertical to look at (pillar/wall edge). "
                      "One marker shot before each trial, then 2 s with no input. "
                      "T1 standing: right stick fully RIGHT for ~3 s, then fully LEFT ~3 s. "
                      "T2 standing: right stick HALF right ~3 s (slow pan). "
                      "T3 WALK forward (left stick partly pushed) and pan the right stick right ~3 s, then left ~3 s. "
                      "T4 RUN forward (left stick full) and pan right ~3 s, then left. "
                      "T5 walk forward and wiggle the right stick left/right quickly a few times. "
                      "T6 standing: right stick up ~2 s, then down ~2 s. "
                      "T7 hold aim (LT) and pan right/left, first standing, then walking. "
                      "Exit via the in-game menu. The game will run slower than usual under the probes; that is fine.",
            "probes": [
                {"kind": "at", "label": "right-stick look FUN_00615c40", "pc": 0x00615C40, "this": None,
                 "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("look_player", "esp", 4, "x32"),
                            ("look_dt", "esp", 8, "f32"),
                            ("elev_in", ("esp", 0xC), 0, "f32"), ("yaw_in", ("esp", 0x10), 0, "f32"),
                            ("aim_mode", "esp", 0x14, "u8"),
                            ("flags_2b8", "ecx", 0x2B8, "x32"), ("yaw_mul_348", "ecx", 0x348, "f32"),
                            ("aim_rate_elev_340", "ecx", 0x340, "f32"), ("aim_rate_yaw_344", "ecx", 0x344, "f32"),
                            ("child_elev_290", "ecx", 0x290, "f32"), ("child_yaw_294", "ecx", 0x294, "f32")]},
                {"kind": "at", "label": "QFPS pose blend FUN_00616320 call", "pc": 0x00625099, "this": None,
                 "log": "every",
                 "fields": [("selected_entry", "esi", 0x2C0, "u32"),
                            ("q_elevation", "esi", 0x290, "f32"), ("q_yaw", "esi", 0x294, "f32"),
                            ("blend_elevation", "esp", 4, "f32"), ("blend_yaw", "esp", 8, "f32"),
                            ("crossfade_remaining", "esi", 0x19F0, "f32")]},
                {"kind": "at", "label": "camera smoother FUN_00600c50", "pc": 0x00600C50, "this": None,
                 "log": "every",
                 "fields": [("smoother_vt", "ecx", 0, "x32"), ("smoother_flags", "ecx", 0x1B0, "x32"),
                            ("smooth_dt_arg", "esp", 4, "f32"), ("r_240", "ecx", 0x240, "f32")]
                 + [("in_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x90), ("tgt", 0xA0)) for i, c in enumerate("xyz")]
                 + [("prev_out_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x50), ("tgt", 0x70)) for i, c in enumerate("xyz")]
                 + [("M%d%d" % (i // 4, i % 4), "ecx", 0x200 + 4 * i, "f32") for i in (0, 2, 12, 13, 14)]},
                {"kind": "at", "label": "camera frame player+view", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "fields": [("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("motion_634", 0x634, "u16"), ("l0_frame_3fc", 0x3FC, "f32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("action_state_4e78", 0x4E78, "x32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32"),
                            ("cam_ctrl_vt", ("player", 0x3324, 0x1B0), 0, "x32")]
                           + [("m%d%d" % (i // 4, i % 4), "eax", 4 * i, "f32") for i in range(16)]},
            ],
        },
    },
    "camera-speed": {
        "title": "Camera speed option -> sBioCamera rate tables (+0xd88/+0xdb4) and effective speed index",
        "steps": [
            ("note", "Sweep 77 follow-up: camera-jitter established the free-look rates but not where the "
                     "8-entry elevation/yaw tables at sBioCamera+0xd88/+0xdb4 come from. Dump all 16 floats "
                     "plus the effective FUN_005542d0 index and sGameMan option record fields while the user "
                     "cycles OPTIONS -> CAMERA speed settings. No watchpoint needed: reading the whole table "
                     "shows every speed level, and return probes map option changes to the selected index."),
            ("bytes", "FUN_00615c40 entry: push ebx; push esi; push edi; mov edi,[esp+0x10]", 0x00615C40,
             bytes.fromhex("5356578b7c2410")),
            ("bytes", "FUN_005542d0 entry: mov eax,ecx; mov ecx,[esp+4]; cmp ecx,8; jb ...", 0x005542D0,
             bytes.fromhex("8bc18b4c240483f9087208b805000000")),
        ],
        "trace": {
            "prompt": "Any safe area (campaign start or Mercenaries s1200), no combat needed. "
                      "OPEN THE PAUSE MENU -> OPTIONS -> CAMERA and note the current Camera Speed and Aim Speed "
                      "positions (and write down the setting names/order if they are labels like Slow/Normal/Fast). "
                      "C1: leave options without changing anything, return to gameplay, look around with the right "
                      "stick ~2 s (standing, camera only), then pause again. C2: cycle Camera Speed through every "
                      "available position one step at a time; after EACH step resume gameplay and pan the right "
                      "stick ~2 s, then pause and go to the next position. C3: restore Camera Speed to its original "
                      "position, then cycle Aim Speed (if present) the same way - after each step resume gameplay, "
                      "hold Aim (LT) and pan the right stick ~2 s, then pause. C4: restore Aim Speed to default. "
                      "Aim choices are logged from FUN_00615c40; FPS is slow under GDB, so 2 s per look is plenty. "
                      "Exit via the in-game menu (do not force-kill).",
            "probes": [
                {"kind": "at", "label": "look rates + camera speed tables FUN_00615c40", "pc": 0x00615C40,
                 "this": None, "log": "changes",
                 "fields": [
                     ("caller", "esp", 0, "x32"), ("look_player", "esp", 4, "x32"),
                     ("look_dt", "esp", 8, "f32"), ("aim_mode", "esp", 0x14, "u8"),
                     ("child_yaw_mul_348", "ecx", 0x348, "f32"),
                     ("aim_rate_elev_340", "ecx", 0x340, "f32"),
                     ("aim_rate_yaw_344", "ecx", 0x344, "f32"),
                     ("cam_vt", ("abs", 0x0186E23C), 0, "x32"),
                     ("opt_enable_5a8", ("abs", 0x017CF454), 0x5A8, "x32"),
                 ]
                 + [("speed_slot%d" % i, ("abs", 0x017CF454), 0x134 + 0x90 * i, "u32") for i in range(8)]
                 + [("aim_speed_slot%d" % i, ("abs", 0x017CF454), 0x140 + 0x90 * i, "u32") for i in range(8)]
                 + [("opt_5b0_%d" % i, ("abs", 0x017CF454), 0x5B0 + 4 * i, "u32") for i in range(8)]
                 + [("elev_rate_%d" % i, ("abs", 0x0186E23C), 0xD88 + 4 * i, "f32") for i in range(8)]
                 + [("yaw_rate_%d" % i, ("abs", 0x0186E23C), 0xDB4 + 4 * i, "f32") for i in range(8)]},
                {"kind": "returns", "label": "camera speed option getter FUN_005542d0", "fn": 0x005542D0,
                 "this": None,
                 "sites": {
                     0x005F5DAA: "FUN_005f5c90 elevation", 0x005F5E17: "FUN_005f5c90 yaw",
                     0x00615E25: "FUN_00615c40 free-look elevation", 0x00615E71: "FUN_00615c40 free-look yaw",
                     0x00615EDF: "FUN_00615c40 kb/mouse elevation", 0x00615F27: "FUN_00615c40 kb/mouse yaw",
                     0x00623250: "look caller 0x62324b", 0x0062865F: "look caller 0x62865a",
                     0x006286A3: "look caller 0x62869e", 0x00ABAEE0: "recoil caller 0xabaedb",
                     0x00561DBA: "caller 0x561db5", 0x0056217C: "caller 0x562177",
                     0x00993A01: "caller 0x9939fc", 0x009FB962: "caller 0x9fb95d",
                     0x009FB991: "caller 0x9fb98c", 0x00AF596B: "caller 0xaf5966",
                 },
                 "fields": [("slot_arg", "esp", 4, "u32"),
                            ("opt_enable_5a8", "ecx", 0x5A8, "x32"),
                            ("opt_5b0_0", "ecx", 0x5B0, "u32"),
                            ("opt_5b0_1", "ecx", 0x5B4, "u32"),
                            ("speed_slot0", "ecx", 0x134, "u32"),
                            ("aim_speed_slot0", "ecx", 0x140, "u32")]},
            ],
        },
    },
    "input-source": {
        "title": "Per-frame keyboard/mouse vs pad source selection and player look output",
        "steps": [
            ("note", "Sweep81: FUN_00455770 tests the port selector at input-manager+0x364/0x368 for 0x10000 (K/M). "
                     "FUN_0045ea40 maps configured keys to left axes and mouse deltas to right axes when that selector "
                     "is active. The first capture showed port0 switching K/M→pad after right-stick activity, but no "
                     "mouse-after-pad sample; FUN_00457d90 (a port1 candidate) had zero calls. Player input/camera frame "
                     "hook is FUN_00ac1c00+0x00ac28f2; repeat T5 with right-stick, release, then mouse-only to test "
                     "whether port0 switches back to K/M."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "FUN_00457d90 auto-selector candidate entry", 0x00457D90,
             bytes.fromhex("5153568b35e8e88601")),
            ("bytes", "FUN_00455cd0 port0 source setter entry", 0x00455CD0,
             bytes.fromhex("8b15e8e88601578bf933c9")),
            ("bytes", "FUN_004555b0 input-slot reset entry", 0x004555B0,
             bytes.fromhex("8b54240485d279158b815403")),
            ("bytes", "FUN_00455530 input-selector reset entry", 0x00455530,
             bytes.fromhex("8b815403000033d289915003")),
        ],
        "trace": {
            "prompt": "Native PC game, Leon on a quiet flat area. Keep a gamepad connected but untouched during mouse/keyboard "
                      "trials; set Auto Input Switch ON if available and note its setting. Use a controller marker shot before "
                      "each trial, then wait 2 s. T1: stand, mouse only (horizontal then vertical, ~2 s each). T2: stand, tap W "
                      "only (~2 s). T3: walk with W and pan mouse (~3 s). T4: sprint with Shift+W and pan mouse (~3 s). T5: "
                      "briefly pan with the right stick, release it until neutral, then move the mouse only for ~2 s to test "
                      "switching back; do not stop after the stick taps. For a targeted follow-up you may skip T1–T4. Repeat "
                      "mouse trials with Auto Input Switch OFF only if that setting is available. Avoid other buttons; exit via the in-game menu. "
                      "The trace runs slowly under GDB.",
            "probes": [
                {"kind": "at", "label": "input source and player frame FUN_00ac1c00", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every",
                 "fields": [
                     ("look_dir_4f40", 0x4F40, "f32"), ("look_state_4f44", 0x4F44, "x32"),
                     ("move_dir_4e98", 0x4E98, "f32"), ("view_yaw_4e9c", 0x4E9C, "f32"),
                     ("qfps_yaw_294", ("player", 0x3324, 0x1B0), 0x294, "f32"),
                     ("input_src_port0", ("abs", 0x017C1384), 0x364, "x32"),
                     ("input_src_port1", ("abs", 0x017C1384), 0x368, "x32"),
                     ("input_slot_350", ("abs", 0x017C1384), 0x350, "x32"),
                     ("input_slot_354", ("abs", 0x017C1384), 0x354, "x32"),
                     ("mgr_34", ("abs", 0x017C1384), 0x34, "u8"),
                     ("mgr_35c", ("abs", 0x017C1384), 0x35C, "u8"),
                     ("mgr_35d", ("abs", 0x017C1384), 0x35D, "u8"),
                     ("mgr_35e", ("abs", 0x017C1384), 0x35E, "u8"),
                     ("mgr_35f", ("abs", 0x017C1384), 0x35F, "u8"),
                     ("mgr_360", ("abs", 0x017C1384), 0x360, "u8"),
                     ("raw_mouse_dx", ("abs", 0x0186E974), 0x3C, "x32"),
                     ("raw_mouse_dy", ("abs", 0x0186E974), 0x40, "x32"),
                     ("keyboard_bits_48", ("abs", 0x0186E974), 0x48, "x32"),
                     ("input_mask_50", ("abs", 0x0186E974), 0x50, "x32"),
                     ("input_flags_38", ("abs", 0x0186E974), 0x38, "u8"),
                     ("input_flags_39", ("abs", 0x0186E974), 0x39, "u8"),
                     ("port0_left_x", ("abs", 0x017C1384), 0x534, "x32"),
                     ("port0_left_y", ("abs", 0x017C1384), 0x538, "x32"),
                     ("port0_right_x", ("abs", 0x017C1384), 0x53C, "x32"),
                     ("port0_right_y", ("abs", 0x017C1384), 0x540, "x32"),
                     ("port1_left_x", ("abs", 0x017C1384), 0x544, "x32"),
                     ("port1_left_y", ("abs", 0x017C1384), 0x548, "x32"),
                     ("port1_right_x", ("abs", 0x017C1384), 0x54C, "x32"),
                     ("port1_right_y", ("abs", 0x017C1384), 0x550, "x32"),
                 ]},
                {"kind": "at", "label": "selector-change candidate FUN_00457d90", "pc": 0x00457D90,
                 "this": None, "log": "every",
                 "fields": [("caller", "esp", 0, "x32"),
                            ("slot_350", "ecx", 0x350, "x32"), ("switch_354", "ecx", 0x354, "x32"),
                            ("selector_364", "ecx", 0x364, "x32"), ("selector_368", "ecx", 0x368, "x32"),
                            ("mgr_35c", "ecx", 0x35C, "u8"), ("mgr_35d", "ecx", 0x35D, "u8"),
                            ("key_mask_48", ("abs", 0x0186E974), 0x48, "x32"),
                            ("input_mask_50", ("abs", 0x0186E974), 0x50, "x32")]},
                {"kind": "at", "label": "port0 source setter FUN_00455cd0", "pc": 0x00455CD0,
                 "this": "ecx", "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("selector_364_before", "ecx", 0x364, "x32"),
                            ("selector_368_before", "ecx", 0x368, "x32"), ("slot_350", "ecx", 0x350, "x32"),
                            ("slot_354", "ecx", 0x354, "x32")]},
                {"kind": "at", "label": "input-slot reset FUN_004555b0", "pc": 0x004555B0,
                 "this": "ecx", "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("new_slot", "esp", 4, "x32"),
                            ("slot_354", "ecx", 0x354, "x32"), ("selector_364_before", "ecx", 0x364, "x32"),
                            ("selector_368_before", "ecx", 0x368, "x32")]},
                {"kind": "at", "label": "input-selector reset FUN_00455530", "pc": 0x00455530,
                 "this": "ecx", "log": "every",
                 "fields": [("caller", "esp", 0, "x32"), ("slot_350", "ecx", 0x350, "x32"),
                            ("slot_354", "ecx", 0x354, "x32"), ("selector_364_before", "ecx", 0x364, "x32"),
                            ("selector_368_before", "ecx", 0x368, "x32")]},
            ],
        },
    },
    "getup-camera-smoother-frame": {
        "title": "FUN_00600c50 +0x1b3 branch reference matrices (+0x200/+0x1c0) vs player",
        "steps": [
            ("note", "FUN_00600c50 with +0x1b3 set (follow target present and QFPS child active, set by FUN_0060d380) blends eye/aim in the local space of the 4x4 matrix at smoother+0x200 (manager+0x580), previous frame matrix at +0x1c0, with rate r=+0x240 relaxing 0.9 -> 0.7 by 0.98^dt. No static writer of +0x200 was found. Log both matrices, r, and full in/out eye/target, plus the action-446 player position and the manager follow-target pointer, to identify what +0x200 is before porting the smoother to the viewer.")
        ],
        "trace": {
            "prompt": "Same as getup-camera-manager: quiet flat area, two sprint-slide/get-up trials, release all controls as soon as action 446 begins. Also turn the camera/player slowly for ~2 s while standing before each trial (gives rotation in the matrix).",
            "probes": [
                {"kind": "at", "label": "FUN_00600c50 reference matrices", "pc": 0x00600C50,
                 "this": None, "log": "every",
                 "fields": [("smoother_vt", "ecx", 0, "x32"), ("smoother_flags", "ecx", 0x1B0, "x32"),
                            ("smooth_dt_arg", "esp", 4, "f32"), ("r_240", "ecx", 0x240, "f32"),
                            ("base_250", "ecx", 0x250, "f32")]
                 + [("in_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x90), ("tgt", 0xA0)) for i, c in enumerate("xyz")]
                 + [("out_%s%s" % (v, c), "ecx", o + 4 * i, "f32")
                    for v, o in (("eye", 0x50), ("tgt", 0x70)) for i, c in enumerate("xyz")]
                 + [("M%d%d" % (i // 4, i % 4), "ecx", 0x200 + 4 * i, "f32") for i in range(16)]
                 + [("P%d%d" % (i // 4, i % 4), "ecx", 0x1C0 + 4 * i, "f32") for i in range(16)]},
                {"kind": "at", "label": "single-stop action 446 player/follow target", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every", "actions": [446],
                 "fields": [
                     ("follow_target", ("player", 0x3324), 0x80, "x32"),
                     ("child_timer", ("player", 0x3324, 0x1B0), 0x358, "f32"),
                     ("player_x", 0x50, "f32"), ("player_y", 0x54, "f32"), ("player_z", 0x58, "f32"),
                     ("player_60", 0x60, "f32"), ("player_64", 0x64, "f32"),
                     ("player_68", 0x68, "f32"), ("player_6c", 0x6C, "f32"),
                     ("frame_3fc", 0x3FC, "f32"), ("motion_634", 0x634, "u16")]}
            ],
        },
    },
    "dash-back-cam": {
        "title": "Dash(A)+stick-back camera swing vs action 21 walk-back: which QFPS yaw (+0x294) writer spins the camera",
        "steps": [
            ("note", "Native: stick toward camera = walk turn-around (body faces camera); pressing A (held 0x4000) "
                     "while stick is in the raw rear sector requests 21 (0x00ac4c8a) and the camera swings ~180 deg "
                     "behind the body before/while 21 plays. Old 25-26_73_21 trace: cam converges on body yaw at "
                     "~13-16 %/sample, also without 21. Static: QFPS child (*(player+0x3324)+0x1b0) yaw +0x294 is "
                     "written by look FUN_00615c40 (calls 0x622c80/0x622e0f/0x622f39 in FUN_00622890 mode switch), "
                     "aim path 0x622cc6, 0x622faa (fstp e4e460()+child+0x2a4), wrap 0x623053, blend "
                     "FUN_006121e0 at 0x6237c6/0x62387a (a=+0x29c prev, b=+0x294, t from +0x19e8/+0x19ec or "
                     "pow(+0x1ad8|0x151f338,dt)), reset 0x623a57/0x623a6b (FUN_006239e0), plus 0x61be7c 0x61c654 "
                     "0x622466 0x62361e 0x623922 0x62427f 0x625078 0x627eb2 0x628c93. Each probe sits on the "
                     "instruction AFTER the store and logs the new yaw, so the site that swings the camera during "
                     "the dash-back is identified. Per-frame player sample adds pad On/Trg + raw stick."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "req[21] store: mov byte [edi+0x19],1", 0x00AC4C8A, bytes.fromhex("c6471901")),
            ("bytes", "FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx (thiscall)", 0x00A45EF0, bytes.fromhex("5356578bf9")),
            ("bytes", "FUN_00615c40 entry: push ebx; push esi; push edi; mov edi,[esp+0x10]", 0x00615C40,
             bytes.fromhex("5356578b7c2410")),
            ("bytes", "FUN_00622890 mode switch: mov ecx,[ebp+0xc]", 0x00622C4A, bytes.fromhex("8b4d0c")),
        ],
        "trace": {
            "prompt": "Leon, handgun, quiet flat open area, no enemies, controller. Gunshot marker (aim, fire, release "
                      "aim) before each trial, then ~2 s no input. Do not touch the right stick or L3. "
                      "T1 stand with the camera behind Leon, hold left stick straight DOWN (he turns and walks toward "
                      "the camera), after ~1.5 s press and HOLD A ~2 s while still holding down, release all. "
                      "T2 stand, hold left stick DOWN and tap A once quickly. "
                      "T3 hold A first, then pull left stick DOWN ~2 s, release all. "
                      "T4 walk forward ~2 s, pull stick DOWN and immediately hold A ~2 s, release all. "
                      "Repeat T1-T4 a second time. Exit via the in-game menu. The game runs slower under the probes.",
            "probes": [
                {"kind": "at", "label": "dash-back frame FUN_00ac1c00", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "fields": [("pos_x", 0x50, "f32"), ("pos_z", 0x58, "f32"),
                            ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                            ("walk_sub_5048", 0x5048, "x32"), ("target_yaw_4ea0", 0x4EA0, "f32"),
                            ("stick_4e98", 0x4E98, "f32"), ("cam_yaw", 0x4E9C, "f32"),
                            ("motion_634", 0x634, "u16"), ("frame_3fc", 0x3FC, "f32"),
                            ("pad_on_24", "esp", 0x24, "x32"), ("pad_trg_20", "esp", 0x20, "x32"),
                            ("raw_stick_angle", "esp", 0x90, "f32"), ("raw_stick_mag", "esp", 0x50, "f32"),
                            ("dt", ("abs", 0x0186E1B4), 0x10234, "f32")]
                 + [(n, ("player", 0x3324, 0x1B0), o, k) for n, o, k in (
                     ("c_elev_290", 0x290, "f32"), ("c_yaw_294", 0x294, "f32"), ("c_298", 0x298, "f32"),
                     ("c_29c", 0x29C, "f32"), ("c_2a0", 0x2A0, "f32"), ("c_2a4", 0x2A4, "f32"),
                     ("c_entry_2c0", 0x2C0, "u32"), ("c_timer_358", 0x358, "f32"),
                     ("c_19e8", 0x19E8, "f32"), ("c_19ec", 0x19EC, "f32"),
                     ("c_flags_1a5c", 0x1A5C, "x32"), ("c_1a68", 0x1A68, "x32"))]},
                {"kind": "at", "label": "req[21] write FUN_00ac1c00", "pc": 0x00AC4C8A, "this": "ebx", "log": "every",
                 "fields": [("buttons_24", "esp", 0x24, "x32"), ("stick_angle", "esp", 0x90, "f32"),
                            ("stick_mag", "esp", 0x50, "f32"), ("sector", "esp", 0x30, "u32")]},
                {"kind": "at", "label": "requestAction FUN_00a45ef0", "pc": 0x00A45EF0, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32"), ("walk_sub_5048", 0x5048, "x32"),
                            ("cam_yaw", 0x4E9C, "f32")]},
                {"kind": "at", "label": "QFPS FUN_00622890 mode", "pc": 0x00622C4A, "this": None, "log": "changes",
                 "fields": [("ret", "ebp", 4, "x32"), ("player_arg", "ebp", 8, "x32"), ("mode_c", "ebp", 0xC, "u32"),
                            ("arg_10", "ebp", 0x10, "x32"), ("arg_14", "ebp", 0x14, "x32"),
                            ("arg_18", "ebp", 0x18, "f32"), ("dt_1c", "ebp", 0x1C, "f32"),
                            ("arg_20", "ebp", 0x20, "x32"),
                            ("flags_1a5c", "esi", 0x1A5C, "x32"), ("f_1a68", "esi", 0x1A68, "x32"),
                            ("yaw_294", "esi", 0x294, "f32")]},
                {"kind": "at", "label": "look FUN_00615c40", "pc": 0x00615C40, "this": None, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("dt", "esp", 8, "f32"),
                            ("yaw_in", ("esp", 0x10), 0, "f32"), ("aim_mode", "esp", 0x14, "u8")]},
            ] + [
                {"kind": "at", "label": "QFPS yaw store %s" % site, "pc": pc, "this": None, "log": "changes",
                 "fields": [("yaw_294", "esi", 0x294, "f32"), ("elev_290", "esi", 0x290, "f32"),
                            ("y_298", "esi", 0x298, "f32"), ("y_29c", "esi", 0x29C, "f32"),
                            ("y_2a4", "esi", 0x2A4, "f32"), ("t_19e8", "esi", 0x19E8, "f32"),
                            ("t_19ec", "esi", 0x19EC, "f32"), ("flags_1a5c", "esi", 0x1A5C, "x32"),
                            ("entry_2c0", "esi", 0x2C0, "u32")]}
                for site, pc in (("0x61be7c", 0x0061BE82), ("0x61c654", 0x0061C65A), ("0x622466", 0x0062246E),
                                 ("0x622cc6 aim", 0x00622CCC), ("0x622faa", 0x00622FB0),
                                 ("0x623053 wrap", 0x00623059), ("0x62361e", 0x00623624),
                                 ("0x6237c6 blend", 0x006237CC), ("0x62387a blend", 0x00623880),
                                 ("0x623922", 0x0062392A), ("0x623a57 reset", 0x00623A5D),
                                 ("0x623a6b reset", 0x00623A73), ("0x62427f", 0x00624287),
                                 ("0x625078", 0x00625080), ("0x627eb2", 0x00627EB8), ("0x628c93", 0x00628C99))
            ],
        },
    },
    "menu-baseline": {
        "title": "Boot-to-title and main-menu state baseline",
        "steps": [
            ("decompile", [("title/menu dispatcher", "FUN_00471e00"),
                           ("startup/title handler", "FUN_00469dd0"),
                           ("title transition handler", "FUN_0046a450"),
                           ("mode/selection handler", "FUN_0046a660"),
                           ("menu/game-mode handler", "FUN_00470610")]),
            ("note", "Ghidra hypothesis only: the code at 0x00471e90 reads root state, and 0x00471f2c calls the title-family dispatcher FUN_00471e00. Four live runs (2026-10-24) produced zero hits at 0x00471e90/0x00471f2c, so this class may not be on the PC title path. Added runtime anchors: FUN_00598ec0 (__thiscall setPresence(state); state 0 Getting ready, 1 Viewing title screen, 2 Selecting menu item, 3 records, 4 special content, 5 credits) and FUN_00598f10 (pushes Steam rich presence only on change). The setter return address identifies which native screen code ran; ~70 callers (0x0046xxxx title family, 0x00a02b30/0x00a02ea0/0x00a04c90, 0x00d24e40-0x00d2f100 menu family). Samples are raw state/IDs, not decoded UI labels or movie identifiers."),
        ],
        "trace": {
            "prompt": "Launch BH6 from a fresh start and use the controller only (do not move the mouse; it swaps prompt icons and input source). Do not touch controls through Loading / Capcom logo / save-load. At 'Load successful' OK press A once; at the auto-save notice OK press A once; let the movie play out without input; at the animated PRESS ANY KEY title press A once. In the main menu wait ~2 s, then press Down one item at a time, ~2 s apart, PLAY GAME -> GRAPHIC SETTINGS -> OPTIONS -> CREDITS -> RECORDS -> SPECIAL FEATURES -> STEAM STORE -> QUIT, without confirming anything else. On QUIT press A; in 'Are you sure you want to exit?' (cursor starts on No, right) wait ~2 s, press Left to Yes, wait ~1 s, press A. The trace logs rich-presence state changes with the native caller, the old root/title state probes, and pad input; GDB breakpoints may slow the game.",
            "probes": [
                {"kind": "at", "label": "presence state set", "pc": 0x00598EC0, "this": None, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("state", "esp", 4, "u32"), ("this_vtable", "ecx", 0, "x32")]},
                {"kind": "at", "label": "presence pushed", "pc": 0x00598F10, "this": None, "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("slot", "esp", 4, "u32"),
                            ("state", "esp", 8, "u32"), ("chapter", "esp", 0xC, "u32")]},
                {"kind": "at", "label": "root update state", "pc": 0x00471E90, "this": None, "log": "changes",
                 "fields": [("root_mode", "ecx", 4, "u8"), ("root_mode_word", "ecx", 4, "x32"),
                            ("root_state", "ecx", 5, "u8"), ("root_substate", "ecx", 6, "u8")]},
                {"kind": "at", "label": "title family dispatcher", "pc": 0x00471E00, "this": None, "log": "changes",
                 "fields": [("family", "ecx", 5, "u8"), ("family_state", "ecx", 6, "u8"),
                            ("mode", "ecx", 4, "x32"), ("event", "ecx", 0xC0, "x32")]},
                {"kind": "at", "label": "title/start handler", "pc": 0x00469DD0, "this": None, "log": "changes",
                 "fields": [("family", "ecx", 5, "u8"), ("state", "ecx", 6, "u8"),
                            ("substate", "ecx", 7, "u8"), ("event", "ecx", 0xC0, "x32")]},
                {"kind": "at", "label": "movie/title handler", "pc": 0x0046A9E0, "this": None, "log": "changes",
                 "fields": [("family", "ecx", 5, "u8"), ("state", "ecx", 6, "u8"),
                            ("substate", "ecx", 7, "u8"), ("event", "ecx", 0xC0, "x32"),
                            ("mode_flags", "ecx", 0xB0, "x32")]},
                {"kind": "at", "label": "title/menu mode dispatch", "pc": 0x00471F2C, "this": None, "log": "changes",
                 "fields": [("root_mode", "esi", 4, "u8"), ("root_mode_word", "esi", 4, "x32"),
                            ("menu_handler", "esi", 5, "u8"), ("menu_state", "esi", 6, "u8"),
                            ("menu_substate", "esi", 7, "u8"), ("menu_flags_b0", "esi", 0xB0, "x32"),
                            ("menu_flag_b4", "esi", 0xB4, "u8"), ("menu_flag_b5", "esi", 0xB5, "u8"),
                            ("menu_event_c0", "esi", 0xC0, "x32"), ("menu_event_c4", "esi", 0xC4, "x32"),
                            ("menu_selection_264", "esi", 0x264, "u16")]},
            ],
        },
    },
    "elevation-collision": {
        "title": "Elevation/collision baseline: three blocked-area attempts and stair-side approach",
        "steps": [
            ("decompile", [("player update caller for obstacle probe", "FUN_00ac8750"),
                           ("forward obstacle candidate probe", "FUN_00a6d200"),
                           ("obstacle side/object clearance", "FUN_00a65c10"),
                           ("nearby collider shape test", "FUN_00a45030"),
                           ("nearby obstacle geometry test", "FUN_00a66530")]),
            ("note", "The per-frame transform remains trajectory evidence, not a decoded ground/wall query. The post-probe "
                     "sample captures raw candidate state written by FUN_00a6d200; those field meanings and native body response "
                     "remain unresolved."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "requestAction FUN_00a45ef0 entry: push ebx/esi/edi; mov edi,ecx", 0x00A45EF0,
             bytes.fromhex("5356578bf9")),
        ],
        "trace": {
            "prompt": "In BH6, use the same character and stage/area as the viewer repro; note the stage and starting landmark. "
                      "Quiet area, controller preferred. Before each trial, stand still, fire ONE marker shot, release RT, "
                      "wait 1 s, then move. BLOCKED AREA: repeat the exact approach into the failing spot 3 times; hold "
                      "against it about 2 s, then release and return to the same start point. Keep the camera and route "
                      "consistent; do not jump or use traversal prompts. STAIRS: from the lower floor, fire one marker shot, "
                      "wait 1 s, then run laterally into the outside side of the stairs for about 2 s without stepping onto "
                      "a tread; release and stand still. Exit normally through the in-game menu. The pad sidecar timestamps "
                      "RT and stick input; GDB sampling slows the game. These are 4 marked trials total.",
            "probes": [
                {"kind": "at", "label": "native elevation/collision player frame", "pc": 0x00AC28F2,
                 "this": "ebx", "log": "every",
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("motion_634", 0x634, "u16"), ("stick_4e98", 0x4E98, "f32"),
                     ("dt", ("abs", 0x0186E1B4), 0x10234, "f32"),
                 ]},
                {"kind": "at", "label": "native movement/action requests", "pc": 0x00A45EF0,
                 "this": "ecx", "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("requested_action", "esp", 4, "u32"),
                            ("arg2", "esp", 8, "x32")]},
                {"kind": "at", "label": "obstacle candidate state after FUN_00a6d200", "pc": 0x00AC8809,
                 "this": "esi", "log": "changes",
                 "fields": [("candidate_flag_5074", 0x5074, "u8"),
                            ("raw_candidate_5068", 0x5068, "f32"),
                            ("raw_candidate_506c", 0x506C, "x32"),
                            ("raw_candidate_5070", 0x5070, "x32"),
                            ("raw_candidate_5080", 0x5080, "f32"),
                            ("raw_candidate_5084", 0x5084, "x32"),
                            ("raw_candidate_5088", 0x5088, "x32"),
                            ("raw_candidate_5090", 0x5090, "f32"),
                            ("raw_candidate_5094", 0x5094, "x32"),
                            ("raw_candidate_5098", 0x5098, "x32"),
                            ("raw_candidate_509c", 0x509C, "x32"),
                            ("raw_secondary_50c4", 0x50C4, "u8")]},
            ],
        },
    },
    "face": {
        "title": "Sweep 100: head class has no procedural blink (doc: ANIMATION_FORMAT.md §4.4 Blink overlay)",
        "steps": [
            ("note", "uPlHead DTI 0x17ec3e4; head vtable 0x15c4c30. Pins the negative result: update/attach "
                     "only drive joint constraints {2,3,4,5,10} and eye look-at on joints 0x76/0x75. If a "
                     "blink timer ever shows up here, drop the viewer's [INFERRED] overlay in face.rs."),
            ("struct", "head vtable 0x15c4c30 (first 48 slots)", 0x015C4C30, "<48I", 8),
            ("struct", "constraint joint ids", 0x01769918, "<5I"),
            ("needles", "FUN_00aabee0", ["FUN_00aabc30", "0x76,0x75"]),
            ("needles", "FUN_00aac6b0", ["0x31b8", "FUN_005c1770", "FUN_005913a0"]),
            ("needles", "FUN_005c1770", ["0x1541922f"]),
            ("decompile", [("head update vt+0x14", "FUN_00aabee0"), ("head attach vt+0x24", "FUN_00aac6b0"),
                           ("chain cleanup vt+0x3c", "FUN_00aabb40"), ("visibility vt+0x88", "FUN_00aabba0"),
                           ("stale ptrs", "FUN_00aac660")]),
        ],
    },
    "rowmap": {
        "title": "Sweep 106: main-menu row -> action map (doc: UI_SYSTEM.md §4, UI_TEXT_MODEL.md §9 #1)",
        "steps": [
            ("note", "Closes the last open row item of UI_TEXT_MODEL.md §9: the main menu's row index is "
                     "sGameMan+0x38 and it indexes a plain 8-entry jump table at 0x00d293d4, read by the "
                     "group-1 handler of cDemoStartUp::move (0x00d29050, dispatch at 0x00d292c6). Rows "
                     "0..7 -> 0xd28eb0 PLAY GAME, 0xd26520 uIdOption16, 0xd26be0 OPTIONS, 0xd26dc0 "
                     "CREDITS, 0xd26f00 RECORDS, 0xd28bb0 SPECIAL CONTENT, 0xd272a0 (no spawn), 0xd27360 "
                     "uIdOption17. The table is static; what this trace settles is the *live* row index "
                     "(uIdStartUp00 builds up to 10 dynamic rows at this+0x17c, stride 0x44, count "
                     "this+0x170) matched against what the label actually says on screen."),
            ("struct", "main-menu row -> group handler jump table", 0x00D293D4, "<8I", 4),
            ("disasm", [("0x00d292c6", 30), ("0x00d28eb0", 20), ("0x00d28d80", 20)]),
            ("note", "Sweep 108 addition: one probe at the per-frame label pass FUN_009c4db0 samples "
                     "uIdMenu+0x220 on EVERY screen that owns a text pool, so sub-screens whose row "
                     "handler we have not named yet (GRAPHIC SETTINGS' ten rows, OPTIONS' sub-screens, "
                     "DOG TAGS, EXTRA CONTENT) still yield their page transitions."),
        ],
        "trace": {
            "prompt": "Front end only, no combat. (1) At the main menu walk the cursor down all rows once "
                      "and back up WITHOUT confirming (logs row index vs. label). (2) Then confirm each row "
                      "in turn, and when the sub-screen opens read its rows out loud, go back to the "
                      "main menu with Cancel/Back: PLAY GAME, GRAPHIC SETTINGS, OPTIONS, CREDITS, RECORDS, "
                      "SPECIAL FEATURES, QUIT (answer the quit prompt with No). (3) PLAY GAME: walk its "
                      "three rows CAMPAIGN / DOG TAGS / EXTRA CONTENT once. Confirm DOG TAGS, read its rows "
                      "out loud, back out. Confirm EXTRA CONTENT, then confirm rows 0 AGENT HUNT, "
                      "1 MERCENARIES and 2 NO MERCY, backing out of each; skip CAMPAIGN (starts combat) and "
                      "skip the four versus modes. (4) GRAPHIC SETTINGS: walk all ten rows to the bottom "
                      "and back up, DO NOT change any value, then back out. (5) OPTIONS: walk all nine rows "
                      "and back up; then enter CONTROLS, CAMERA, GAME SETTINGS, DISPLAY and AUDIO one at a "
                      "time, read their row labels out loud and back out of each. Enter KEYBOARD BINDINGS "
                      "and CONTROLLER BINDINGS once each and back out (no key presses if it prompts). "
                      "(6) SPECIAL FEATURES: confirm COLLECTIONS and CUTSCENES and back out.",
            "probes": [
                {"kind": "at", "label": "main-menu row dispatch (sGameMan+0x38 -> group handler)",
                 "pc": 0x00D292C6, "this": None, "log": "changes",
                 "fields": [("row_38", ("abs", 0x017CF454), 0x38, "u32"),
                            ("play_40", ("abs", 0x017CF454), 0x40, "u32"),
                            ("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
                            ("merc_50", ("abs", 0x017CF454), 0x50, "u32"),
                            ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
                            ("ret_5c", ("abs", 0x017CF454), 0x5C, "u32"),
                            ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32")]},
                *({"kind": "at", "label": "row %d handler %s" % (row, name), "pc": pc,
                   "this": None, "log": "changes",
                   "fields": [("row_38", ("abs", 0x017CF454), 0x38, "u32"),
                              ("play_40", ("abs", 0x017CF454), 0x40, "u32"),
                              ("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
                              ("merc_50", ("abs", 0x017CF454), 0x50, "u32"),
                              ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
                              ("ret_5c", ("abs", 0x017CF454), 0x5C, "u32"),
                              ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32")],
                   "tag": {"menu_row": row}}
                  for row, pc, name in ((0, 0x00D28EB0, "PLAY GAME"), (1, 0x00D26520, "uIdOption16"),
                                        (2, 0x00D26BE0, "OPTIONS"), (3, 0x00D26DC0, "CREDITS"),
                                        (4, 0x00D26F00, "RECORDS"), (5, 0x00D28BB0, "SPECIAL CONTENT"),
                                        (6, 0x00D272A0, "row6 no-spawn"), (7, 0x00D27360, "uIdOption17"))),
                *({"kind": "at", "label": "play-game row %d handler %s" % (row, name), "pc": pc,
                   "this": None, "log": "changes",
                   "fields": [("row_38", ("abs", 0x017CF454), 0x38, "u32"),
                              ("play_40", ("abs", 0x017CF454), 0x40, "u32"),
                              ("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
                              ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
                              ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32")],
                   "tag": {"play_row": row}}
                  for row, pc, name in ((0, 0x00D28D80, "CAMPAIGN"), (1, 0x00D26A70, "row1"),
                                        (2, 0x00D28A20, "EXTRA CONTENT"))),
                {"kind": "at", "label": "extra-content row dispatch (sGameMan+0x48 -> mode driver)",
                 "pc": 0x00D26AE0, "this": None, "log": "changes",
                 "fields": [("row_38", ("abs", 0x017CF454), 0x38, "u32"),
                            ("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
                            ("merc_50", ("abs", 0x017CF454), 0x50, "u32"),
                            ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
                            ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32")]},
                {"kind": "at", "label": "extra-content 0 AGENT HUNT 0xd29910", "pc": 0x00D29910,
                 "this": None, "log": "changes",
                 "fields": [("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
                            ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32")]},
                {"kind": "at", "label": "extra-content 1/2 MERC/NO MERCY 0xd2b120(arg1)", "pc": 0x00D2B120,
                 "this": None, "log": "changes",
                 "fields": [("no_mercy", "esp", 0x4, "u32"),
                            ("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
                            ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32")]},
                # Sweep 108: page sampler. The label pass runs every frame for any screen that forwarded a
                # text pool, so its entry is the cheapest place to watch uIdMenu+0x220 move — it catches the
                # sub-screens whose row handlers are still unnamed. log=changes keeps the file tiny.
                {"kind": "at", "label": "label pass (page sampler, every pool-owning screen)",
                 "pc": 0x009C4DB0, "this": None, "log": "changes",
                 "fields": [("row_38", ("abs", 0x017CF454), 0x38, "u32"),
                            ("play_40", ("abs", 0x017CF454), 0x40, "u32"),
                            ("extra_48", ("abs", 0x017CF454), 0x48, "u32"),
                            ("merc_50", ("abs", 0x017CF454), 0x50, "u32"),
                            ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
                            ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32")]},
            ],
        },
    },
    # ---- Sweep 93/94: traversal traces, solved statically 2026-11-05 -----------------------------
    # Both questions are answered from the binary (PLAYER_CONTROLLER.md "Sweep 93/94 resolved
    # statically"). What is left is an optional one-minute confirmation each; the old probes
    # (0x006daed2 = uEm1000Intel's 4-way scan, an enemy-AI function) could never fire for the player.
    "93": {
        "title": "Sweep 93: traversal prompt confirm - ledge block + wall-probe flags at the moment a prompt is used",
        "steps": [
            ("note", "Player prompt = FUN_00ac8a70 descriptor: condition reads ledge block +0x3240/+0x3241/"
                     "+0x3254/+0x3260/+0x3264 (FUN_006341f0 from FUN_00638c10, once per frame, ray "
                     "(0,50,0)->(0,50,140) local, mask 0x3d3fffff) and the wall-probe triangle flags +0x45c4 "
                     "(FUN_00a65330, 40 cm up, -40..+140 cm, mask 0x3dbfffff). Probes sit on the requestAction "
                     "call inside each execute thunk (esi = player), so they fire only when a prompt is used. "
                     "Expect: 63/65 -> F&0x200, 63 iff ledgeY-posY <= 110, 65 <= 210; 64/66 -> F&0x400 "
                     "(64 iff posY-ledgeY <= 110); 62 -> F&0x2000 and h62_f == 100; 69 -> F&0x800."),
        ] + [("bytes", "thunk %d: CALL EAX (requestAction)" % row, pc, b"\xff\xd0") for row, pc in
             ((69, 0x00A58332), (62, 0x00A58372), (63, 0x00A583B2), (64, 0x00A583F2),
              (65, 0x00A58432), (66, 0x00A58472))],
        "trace": {
            "prompt": "Mercenaries or any campaign area. Walk up to anything that shows a climb / step-down / "
                      "vault / jump prompt, press the prompt button, let the move finish. Do 3-5 different "
                      "obstacles (a waist-high ledge, a tall ledge, a fence, a drop). Nothing else; menu exit.",
            "probes": [
                {"kind": "at", "label": "prompt %d requested" % row, "pc": pc, "this": "esi", "log": "every",
                 "fields": [("pos_y", 0x54, "f32"), ("hit_3214", 0x3214, "u8"),
                            ("up_3240", 0x3240, "u8"), ("down_3241", 0x3241, "u8"),
                            ("ledge_y_3254", 0x3254, "f32"), ("h62_3260", 0x3260, "u8"),
                            ("h62_f_3264", 0x3264, "f32"), ("ledge_attr_326c", 0x326C, "x32"),
                            ("wall_attr_45c4", 0x45C4, "x32"), ("wall_ok_459c", 0x459C, "u8"),
                            ("wall_same_459d", 0x459D, "u8"), ("wall_d2_4598", 0x4598, "f32")]}
                for row, pc in ((69, 0x00A58332), (62, 0x00A58372), (63, 0x00A583B2), (64, 0x00A583F2),
                                (65, 0x00A58432), (66, 0x00A58472))
            ],
        },
    },
    "94": {
        "title": "Sweep 94: dash wall bump confirm - stop row from wall-probe flags, move row from stick side",
        "steps": [
            ("note", "Solved statically. Stop: pl_act_dash update FUN_00db28a0 requests it when the wall "
                     "probe has all 3 rays hit (+0x459e), horiz dist <= 80 cm (+0x4598 <= 6400) and the wall "
                     "faces within 37 deg; row = +0x45c4 & 0x30000: 0 -> 12, 0x10000 -> 15, 0x20000 -> 18. "
                     "Move: callback 0x00ab0ff0 after the stop's +0x4f4c window, req16 (stick 30..120 deg "
                     "off the wall normal) / req17 (-120..-30) -> FUN_00a596c0 flags (stop tflags & 0xc) | 1|2 "
                     "-> 13/14 (12), 16/17 (15), 19/20 (18). Probes confirm both selectors once."),
            ("bytes", "stop selector: mov eax,[ecx+0x45c4]", 0x00DB2C32, b"\x8b\x81\xc4\x45\x00\x00"),
            ("bytes", "move selector: mov al,[esp+0x10]", 0x00A596DE, b"\x8a\x44\x24\x10"),
        ],
        "trace": {
            "prompt": "Any area with flat walls. Sprint straight into a wall and stop against it; then push the "
                      "stick left along the wall, sprint into it again and push right. Repeat on 2-3 different "
                      "walls (different materials/stages if handy). Menu exit.",
            # Entry probes only: mid-function registers read null under this winedbg stub
            # (ghidra-scripts.md). Stop init / move init+update: ecx = action, player = [ecx+0x18];
            # FUN_00a596c0 (cdecl): [esp+4] player, [esp+0xc] flags (|1 = req16, |2 = req17).
            # Sign check: req16 (flags&1) must coincide with the pad stick pushed LEFT if the
            # viewer's toward-the-stick mapping is right (move 13/16/19 targets wall yaw - 90 deg).
            "probes": [
                {"kind": "at", "label": "wall stop init (FUN_00dc0b20)", "pc": 0x00DC0B20, "this": None,
                 "log": "every",
                 "fields": [("tflags", "ecx", 0x10, "u32"), ("action_f58", ("ecx", 0x18), 0xF58, "u32"),
                            ("wall_attr_45c4", ("ecx", 0x18), 0x45C4, "x32"),
                            ("wall_d2_4598", ("ecx", 0x18), 0x4598, "f32"),
                            ("n_x", ("ecx", 0x18), 0x4570, "f32"), ("n_z", ("ecx", 0x18), 0x4578, "f32"),
                            ("wall_yaw_4ec0", ("ecx", 0x18), 0x4EC0, "f32")]},
                {"kind": "at", "label": "wall move chosen (FUN_00a596c0)", "pc": 0x00A596C0, "this": None,
                 "log": "every",
                 "fields": [("flags", "esp", 0xC, "u8"), ("action_f58", ("esp", 4), 0xF58, "u32"),
                            ("stick_4e98", ("esp", 4), 0x4E98, "f32"), ("cam_yaw_4e9c", ("esp", 4), 0x4E9C, "f32"),
                            ("wall_yaw_4ec0", ("esp", 4), 0x4EC0, "f32"), ("stance_2f21", ("esp", 4), 0x2F21, "u8"),
                            ("stop_frame_3fc", ("esp", 4), 0x3FC, "f32")]},
                {"kind": "at", "label": "wall move update (FUN_00db2f20)", "pc": 0x00DB2F20, "this": None,
                 "log": "changes",
                 "fields": [("tflags", "ecx", 0x10, "u32"), ("state", "ecx", 0x14, "u8"),
                            ("target_yaw", "ecx", 0x1C, "f32"), ("yaw_delta", "ecx", 0x20, "f32"),
                            ("action_f58", ("ecx", 0x18), 0xF58, "u32")]},
            ],
        },
    },
    "dying_qs": {
        "title": "Dying/Recovery/YOU DIED backbone + Quick-Shot (Picador & Hydra) camera/motion trace",
        "steps": [
            ("note", "Captures (1) Quick-Shot actions 45-51 motions, camera list entries, and FUN_00616170 sling "
                     "targets for both handgun and Hydra (facing + turning 90/180 deg), and (2) Dying/Downed "
                     "backbone (lethal hit -> dying fall/loop 688, crawl 689, turn 690, downed fire/kick 392, "
                     "self-revive FUN_00a63340, and dying -> death 692/693 -> YOU DIED menu page)."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "paired body motion FUN_00a458e0 entry", 0x00A458E0, bytes.fromhex("f30f10442410")),
            ("bytes", "camera entry request FUN_00611d40 entry", 0x00611D40, bytes.fromhex("568bf18b8eb00100")),
            ("bytes", "Quick-Shot camera sling FUN_00616170 entry", 0x00616170, bytes.fromhex("f681601a00000174")),
            ("bytes", "Quick-Shot init FUN_00dc3a20 entry", 0x00DC3A20, bytes.fromhex("558bec83e4f081ec")),
            ("bytes", "Dying loop init FUN_00dcfac0 entry", 0x00DCFAC0, bytes.fromhex("568bf1e888f8feff")),
            ("bytes", "Self-revive FUN_00a63340 entry", 0x00A63340, bytes.fromhex("568bf1e8f8fbfeff")),
        ],
        "trace": {
            "prompt": "Helena in Mercenaries (s1200). "
                      "PART 1 (Quick-Shot): with Picador, do 2-3 Quick-Shots (facing an enemy, then turned 90-180 deg away); "
                      "switch to Hydra and do 2-3 Quick-Shots (facing + turned away, including an empty-mag Quick-Shot). "
                      "PART 2 (Dying -> Recovery): let enemies knock you into Dying; crawl/turn/shoot from the ground and "
                      "survive until you stand back up (self-revive). "
                      "PART 3 (Dying -> YOU DIED): let enemies knock you down again and finish you off until the YOU DIED "
                      "screen appears. Then exit via menu.",
            "probes": [
                {"kind": "at", "label": "frame: player+camera+dying", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "actions": list(range(45, 52)) + [33, 34, 35, 36, 392, 446, 447, 448, 449, 456]
                            + list(range(580, 598)) + [601, 605, 606, 630, 663, 670]
                            + list(range(688, 697)),
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("hp_f10", 0xF10, "i16"), ("hp_max_f12", 0xF12, "i16"),
                     ("status_2a08", 0x2A08, "x32"), ("state_4e68", 0x4E68, "x32"), ("flags_4e6c", 0x4E6C, "x32"),
                     ("bleed_3b00", 0x3B00, "f32"), ("bleed_max_3b04", 0x3B04, "f32"),
                     ("l0_mot_3b4", 0x3B4, "u16"), ("l0_frame_3fc", 0x3FC, "f32"),
                     ("l2_mot_634", 0x634, "u16"),
                     ("cam_eye_x", ("player", 0x3324), 0x50, "f32"),
                     ("cam_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("cam_eye_z", ("player", 0x3324), 0x58, "f32"),
                     ("cam_tgt_x", ("player", 0x3324), 0x70, "f32"),
                     ("cam_tgt_y", ("player", 0x3324), 0x74, "f32"),
                     ("cam_tgt_z", ("player", 0x3324), 0x78, "f32"),
                     ("cam_sling_flags", ("player", 0x3324), 0x1A5C, "x32"),
                     ("cam_sling_w", ("player", 0x3324), 0x1AD8, "f32"),
                 ]},
                {"kind": "at", "label": "paired_body_motion FUN_00a458e0", "pc": 0x00A458E0, "this": "ecx",
                 "log": "every",
                 "actions": list(range(45, 52)) + [392, 446, 447, 448, 449, 456]
                            + list(range(580, 598)) + [601, 605, 606, 630, 663, 670]
                            + list(range(688, 697)),
                 "fields": [("motion", "esp", 4, "x32"), ("blend", "esp", 8, "f32"),
                            ("start_f", "esp", 0xC, "f32"), ("rate", "esp", 0x10, "f32"),
                            ("flags", "esp", 0x14, "x32"), ("action_f58", 0xF58, "u32")]},
                {"kind": "at", "label": "camera_request FUN_00611d40", "pc": 0x00611D40, "this": None,
                 "log": "changes",
                 "fields": [("caller", "esp", 0, "x32"), ("cam_entry", "esp", 4, "u16"),
                            ("layer", "esp", 8, "u32"), ("q_entry_2c0", "ecx", 0x2C0, "u32")]},
                {"kind": "at", "label": "quick_shot_cam_sling FUN_00616170", "pc": 0x00616170, "this": None,
                 "log": "every",
                 "fields": [("tgt_x", ("esp", 4), 0, "f32"), ("tgt_y", ("esp", 4), 4, "f32"),
                            ("tgt_z", ("esp", 4), 8, "f32"), ("prio", "esp", 8, "u32"),
                            ("arg4", "esp", 0xC, "x32"), ("weight", "esp", 0x10, "f32")]},
                {"kind": "at", "label": "quick_shot_init FUN_00dc3a20", "pc": 0x00DC3A20, "this": None,
                 "log": "every",
                 "fields": [("tflags", "ecx", 0x10, "u32"), ("action_f58", ("ecx", 0x18), 0xF58, "u32"),
                            ("combo_4e4c", ("ecx", 0x18), 0x4E4C, "u8"),
                            ("mirror_2f21", ("ecx", 0x18), 0x2F21, "u8")]},
                {"kind": "at", "label": "dying_init FUN_00dcfac0", "pc": 0x00DCFAC0, "this": None,
                 "log": "every",
                 "fields": [("tflags", "ecx", 0x10, "u32"), ("hp_f10", ("ecx", 0x18), 0xF10, "i16"),
                            ("bleed_3b00", ("ecx", 0x18), 0x3B00, "f32"),
                            ("bleed_max_3b04", ("ecx", 0x18), 0x3B04, "f32"),
                            ("status_2a08", ("ecx", 0x18), 0x2A08, "x32")]},
                {"kind": "at", "label": "self_revive FUN_00a63340", "pc": 0x00A63340, "this": "ecx",
                 "log": "every",
                 "fields": [("hp_f10", 0xF10, "i16"), ("status_2a08", 0x2A08, "x32"),
                            ("bleed_3b00", 0x3B00, "f32"), ("action_f58", 0xF58, "u32")]},
                {"kind": "at", "label": "menu_page (YOU DIED / Game Over)", "pc": 0x009C4DB0, "this": None,
                 "log": "changes",
                 "fields": [("play_40", ("abs", 0x017CF454), 0x40, "u32"),
                            ("merc_50", ("abs", 0x017CF454), 0x50, "u32"),
                            ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
                            ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32")]},
            ],
        },
    },
    "hydra_back": {
        "title": "Hydra backwards Quick-Shot: player turn/pos + camera eye/target/entry + recovery",
        "steps": [
            ("note", "Focused single-purpose trace for backwards Hydra Quick-Shot (close <300 cm 0x1e2->0x1e6 "
                     "and mid-range 0x1cc->0x1d8). Records every frame of player pos/quat, camera eye/target, "
                     "FUN_00a458e0 paired motions, FUN_00611d40 camera entries, and FUN_00616170 sling targets."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "paired body motion FUN_00a458e0 entry", 0x00A458E0, bytes.fromhex("f30f10442410")),
            ("bytes", "camera entry request FUN_00611d40 entry", 0x00611D40, bytes.fromhex("568bf18b8eb00100")),
            ("bytes", "Quick-Shot camera sling FUN_00616170 entry", 0x00616170, bytes.fromhex("f681601a00000174")),
        ],
        "trace": {
            "prompt": "Helena in Mercenaries (s1200) with Hydra equipped. Turn your back to an enemy (try both "
                      "close <3m and slightly further) and do 2-3 backwards Hydra Quick-Shots, letting each "
                      "finish its recovery cleanly. Exit via menu.",
            "probes": [
                {"kind": "at", "label": "frame: hydra_back player+cam", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "actions": [33, 34, 35, 36, 45, 46, 47, 48, 49, 50, 51],
                 "fields": [
                     ("action_f58", 0xF58, "u32"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("l0_mot_3b4", 0x3B4, "u16"), ("l0_frame_3fc", 0x3FC, "f32"),
                     ("l2_mot_634", 0x634, "u16"), ("state_4e68", 0x4E68, "x32"),
                     ("cam_eye_x", ("player", 0x3324), 0x50, "f32"),
                     ("cam_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("cam_eye_z", ("player", 0x3324), 0x58, "f32"),
                     ("cam_tgt_x", ("player", 0x3324), 0x70, "f32"),
                     ("cam_tgt_y", ("player", 0x3324), 0x74, "f32"),
                     ("cam_tgt_z", ("player", 0x3324), 0x78, "f32"),
                     ("cam_transition", ("player", 0x3324), 0x370, "f32"),
                     ("cam_sling_flags", ("player", 0x3324), 0x1A5C, "x32"),
                     ("cam_sling_w", ("player", 0x3324), 0x1AD8, "f32"),
                 ]},
                {"kind": "at", "label": "paired_body_motion FUN_00a458e0", "pc": 0x00A458E0, "this": "ecx",
                 "log": "every", "actions": [45, 46, 47, 48, 49, 50, 51],
                 "fields": [("motion", "esp", 4, "x32"), ("blend", "esp", 8, "f32"),
                            ("start_f", "esp", 0xC, "f32"), ("rate", "esp", 0x10, "f32"),
                            ("action_f58", 0xF58, "u32")]},
                {"kind": "at", "label": "camera_request FUN_00611d40", "pc": 0x00611D40, "this": None,
                 "log": "changes",
                 "fields": [("cam_entry", "esp", 4, "u16"), ("layer", "esp", 8, "u32"),
                            ("q_entry_2c0", "ecx", 0x2C0, "u32")]},
                {"kind": "at", "label": "quick_shot_cam_sling FUN_00616170", "pc": 0x00616170, "this": None,
                 "log": "changes",
                 "fields": [("tgt_x", ("esp", 4), 0, "f32"), ("tgt_y", ("esp", 4), 4, "f32"),
                            ("tgt_z", ("esp", 4), 8, "f32"), ("weight", "esp", 0x10, "f32")]},
            ],
        },
    },
    "downed_death": {
        "title": "Downed (Dying) -> Perish (Death animation + camera + YOU ARE DEAD / CONTINUE ?)",
        "steps": [
            ("note", "Focused trace for being downed and perishing to the YOU ARE DEAD / CONTINUE ? screen. "
                     "Records both FUN_00a458e0 paired motions AND FUN_00a57490 playMotion for all damage/dying/"
                     "death actions (580-705), plus per-frame player/camera pose, HP/bleedout, camera entries, "
                     "and uIdMenu page transitions."),
            ("bytes", "per-frame hook: mov ecx,eax after camera vt+0x48", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "paired body motion FUN_00a458e0 entry", 0x00A458E0, bytes.fromhex("f30f10442410")),
            ("bytes", "playMotion FUN_00a57490 entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "camera entry request FUN_00611d40 entry", 0x00611D40, bytes.fromhex("568bf18b8eb00100")),
        ],
        "trace": {
            "prompt": "Helena in Mercenaries (s1200). Let enemies knock you into Dying/Downed, stay down a few "
                      "seconds, and let them finish you off all the way to the YOU ARE DEAD / CONTINUE ? screen "
                      "(toggle YES/NO once if you like, then select NO or exit via menu).",
            "probes": [
                {"kind": "at", "label": "frame: downed_death player+cam", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "actions": [392, 446, 447, 448, 449, 456] + list(range(580, 706)),
                 "fields": [
                     ("action_f58", 0xF58, "u32"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_x", 0x60, "f32"), ("q_y", 0x64, "f32"), ("q_z", 0x68, "f32"), ("q_w", 0x6C, "f32"),
                     ("hp_f10", 0xF10, "i16"), ("status_2a08", 0x2A08, "x32"),
                     ("state_4e68", 0x4E68, "x32"), ("flags_4e6c", 0x4E6C, "x32"),
                     ("bleed_3b00", 0x3B00, "f32"), ("bleed_max_3b04", 0x3B04, "f32"),
                     ("l0_mot_3b4", 0x3B4, "u16"), ("l0_frame_3fc", 0x3FC, "f32"),
                     ("l2_mot_634", 0x634, "u16"),
                     ("cam_eye_x", ("player", 0x3324), 0x50, "f32"),
                     ("cam_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("cam_eye_z", ("player", 0x3324), 0x58, "f32"),
                     ("cam_tgt_x", ("player", 0x3324), 0x70, "f32"),
                     ("cam_tgt_y", ("player", 0x3324), 0x74, "f32"),
                     ("cam_tgt_z", ("player", 0x3324), 0x78, "f32"),
                 ]},
                {"kind": "at", "label": "paired_body_motion FUN_00a458e0", "pc": 0x00A458E0, "this": "ecx",
                 "log": "every", "actions": [392, 446, 447, 448, 449, 456] + list(range(580, 706)),
                 "fields": [("motion", "esp", 4, "x32"), ("blend", "esp", 8, "f32"),
                            ("start_f", "esp", 0xC, "f32"), ("rate", "esp", 0x10, "f32"),
                            ("action_f58", 0xF58, "u32"), ("hp_f10", 0xF10, "i16")]},
                {"kind": "at", "label": "play_motion FUN_00a57490", "pc": 0x00A57490, "this": "ecx",
                 "log": "every", "actions": [392, 446, 447, 448, 449, 456] + list(range(580, 706)),
                 "fields": [("layer", "esp", 4, "u32"), ("motion", "esp", 8, "x32"),
                            ("blend", "esp", 0xC, "f32"), ("action_f58", 0xF58, "u32"),
                            ("hp_f10", 0xF10, "i16")]},
                {"kind": "at", "label": "camera_request FUN_00611d40", "pc": 0x00611D40, "this": None,
                 "log": "changes",
                 "fields": [("cam_entry", "esp", 4, "u16"), ("layer", "esp", 8, "u32"),
                            ("q_entry_2c0", "ecx", 0x2C0, "u32")]},
                {"kind": "at", "label": "menu_page (YOU ARE DEAD / CONTINUE ?)", "pc": 0x009C4DB0, "this": None,
                 "log": "changes",
                 "fields": [("play_40", ("abs", 0x017CF454), 0x40, "u32"),
                            ("merc_50", ("abs", 0x017CF454), 0x50, "u32"),
                            ("gm_ac", ("abs", 0x017CF454), 0xAC, "u32"),
                            ("page", ("abs", 0x017CF478, 0x4550), 0x220, "u32")]},
            ],
        },
    },
    "enemy_s1200": {
        "title": "s1200 Rail Yard Mercenaries (No Mercy) uEm1000 spawns, pacing, motions, weapons & player hits",
        "steps": [
            ("note", "Hands-off s1200 Rail Yard Mercenaries / No Mercy enemy trace. Samples every live uEm1000 "
                     "at 0x006C9090 (uEm1000::move vt+0x14: spawn + every motion/action change + ~3 Hz trajectory), "
                     "logs weapon pointer/vtable/parent-joint/local-transform, player pos/hp/action, "
                     "and every player::processHit (0x00ACC1A0) impact."),
            ("bytes", "uEm1000::move FUN_006c9090 entry", 0x006C9090, bytes.fromhex("558bec83e4f083ec")),
            ("bytes", "player::processHit FUN_00acc1a0 entry", 0x00ACC1A0, bytes.fromhex("558bec83e4f083ec")),
            ("bytes", "per-frame player hook at 0x00AC28F2", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) Mercenaries No Mercy as Helena. Stand still for ~15-20 seconds "
                      "(let J'avo spawn, approach, taunt, and hit you a couple times), then exit "
                      "normally via the in-game menu.",
            "probes": [
                {"kind": "at", "label": "uEm1000_move", "pc": 0x006C9090, "this": None,
                 "log": "every",
                 "per_entity": {"reg": "ecx", "stride": 20, "change_fields": [(0x3B4, "u16"), (0xF58, "u32")]},
                 "fields": [
                     ("pos_x", "ecx", 0x50, "f32"), ("pos_y", "ecx", 0x54, "f32"), ("pos_z", "ecx", 0x58, "f32"),
                     ("q_y", "ecx", 0x64, "f32"), ("q_w", "ecx", 0x6C, "f32"),
                     ("l0_mot", "ecx", 0x3B4, "u16"), ("l0_frame", "ecx", 0x3FC, "f32"),
                     ("l2_mot", "ecx", 0x634, "u16"),
                     ("hp", "ecx", 0xF10, "i16"), ("action", "ecx", 0xF58, "u32"),
                     ("wp_ptr", "ecx", 0x3A5C, "x32"),
                     ("wp_vtable", ("ecx", 0x3A5C), 0x0, "x32"),
                     ("wp_joint", ("ecx", 0x3A5C), 0x44, "u32"),
                     ("wp_lx", ("ecx", 0x3A5C), 0x50, "f32"),
                     ("wp_ly", ("ecx", 0x3A5C), 0x54, "f32"),
                     ("wp_lz", ("ecx", 0x3A5C), 0x58, "f32"),
                     ("wp_qx", ("ecx", 0x3A5C), 0x60, "f32"),
                     ("wp_qy", ("ecx", 0x3A5C), 0x64, "f32"),
                     ("wp_qz", ("ecx", 0x3A5C), 0x68, "f32"),
                     ("wp_qw", ("ecx", 0x3A5C), 0x6C, "f32"),
                 ]},
                {"kind": "at", "label": "player_frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "per_entity": {"reg": "ebx", "stride": 20, "change_fields": [(0xF10, "i16"), (0xF58, "u32")]},
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                     ("l0_mot", 0x3B4, "u16"), ("l0_frame", 0x3FC, "f32"),
                 ]},
                {"kind": "at", "label": "player_processHit", "pc": 0x00ACC1A0, "this": "ecx",
                 "log": "every",
                 "fields": [
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("hit_arg", "esp", 4, "x32"),
                     ("l0_mot", 0x3B4, "u16"),
                 ]},
            ],
        },
    },
    "traversal_exit": {
        "title": "Traversal exit transitions (climb over, ladder climb, step up -> idle/locomotion)",
        "steps": [
            ("note", "Logs every player play_motion (0x00A57490: layer, motion, blend, caller) and per-frame "
                     "layer-0/layer-2 motion, frame, blend, and action across climb-over, ladder-climb, and step-up exits."),
            ("bytes", "play_motion FUN_00a57490 entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "per-frame player hook at 0x00AC28F2", 0x00AC28F2, bytes.fromhex("8bc8")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) as Helena. Perform (1) one climb-over (box/rail), "
                      "(2) one step-up (1m ledge), and (3) one ladder climb up — pausing hands-off "
                      "for ~2 seconds after each exit so the full idle transition is captured — "
                      "then exit normally.",
            "probes": [
                {"kind": "at", "label": "play_motion", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "fields": [
                     ("ret", "esp", 0, "x32"),
                     ("layer", "esp", 4, "u32"),
                     ("mot", "esp", 8, "x32"),
                     ("blend", "esp", 12, "f32"),
                     ("arg4", "esp", 16, "f32"),
                     ("arg5", "esp", 20, "f32"),
                     ("action", 0xF58, "u32"),
                     ("l0_mot", 0x3B4, "u16"),
                     ("l2_mot", 0x634, "u16"),
                 ]},
                {"kind": "at", "label": "frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "per_entity": {"reg": "ebx", "stride": 3, "change_fields": [(0x3B4, "u16"), (0x634, "u16"), (0xF58, "u32")]},
                 "fields": [
                     ("action", 0xF58, "u32"),
                     ("l0_mot", 0x3B4, "u16"), ("l0_frame", 0x3FC, "f32"), ("l0_fade", 0x40C, "f32"),
                     ("l2_mot", 0x634, "u16"), ("l2_frame", 0x67C, "f32"), ("l2_fade", 0x68C, "f32"),
                     ("st_4e68", 0x4E68, "x32"),
                 ]},
            ],
        },
    },
    "tap_a_tracks": {
        "title": "Rapid A-tap reactions + train-track ledge jump-down / jump-up placement & camera",
        "steps": [
            ("note", "Captures rapid A-tap behavior (actions, flags_4e68/4e78, play_motion) as markers and "
                     "full player pos/quat + camera eye/target/entry during train-track ledge jump-down and jump-up."),
            ("bytes", "per-frame player hook at 0x00AC28F2", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "play_motion FUN_00a57490 entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
            ("bytes", "camera entry request FUN_00611d40 entry", 0x00611D40, bytes.fromhex("568bf18b8eb00100")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) as Helena. Run to the train-track ledge: "
                      "rapidly tap A (tap-tap-tap-tap-tap), jump down onto the tracks, "
                      "rapidly tap A again, jump back up onto the platform, and tap A again. "
                      "Exit normally via the menu.",
            "probes": [
                {"kind": "at", "label": "frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "per_entity": {"reg": "ebx", "stride": 2,
                                "change_fields": [(0x3B4, "u16"), (0x634, "u16"), (0xF58, "u32"), (0x4E78, "u32")]},
                 "fields": [
                     ("action", 0xF58, "u32"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                     ("l0_mot", 0x3B4, "u16"), ("l0_frame", 0x3FC, "f32"),
                     ("l2_mot", 0x634, "u16"), ("l2_frame", 0x67C, "f32"),
                     ("st_4e68", 0x4E68, "x32"), ("st_4e78", 0x4E78, "x32"),
                     ("cam_eye_x", ("player", 0x3324), 0x50, "f32"),
                     ("cam_eye_y", ("player", 0x3324), 0x54, "f32"),
                     ("cam_eye_z", ("player", 0x3324), 0x58, "f32"),
                     ("cam_tgt_x", ("player", 0x3324), 0x70, "f32"),
                     ("cam_tgt_y", ("player", 0x3324), 0x74, "f32"),
                     ("cam_tgt_z", ("player", 0x3324), 0x78, "f32"),
                     ("cam_trans", ("player", 0x3324), 0x370, "f32"),
                 ]},
                {"kind": "at", "label": "play_motion", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "fields": [
                     ("ret", "esp", 0, "x32"),
                     ("layer", "esp", 4, "u32"),
                     ("mot", "esp", 8, "x32"),
                     ("blend", "esp", 12, "f32"),
                     ("action", 0xF58, "u32"),
                 ]},
                {"kind": "at", "label": "camera_request", "pc": 0x00611D40, "this": None,
                 "log": "changes",
                 "fields": [
                     ("cam_entry", "esp", 4, "u16"),
                     ("layer", "esp", 8, "u32"),
                     ("q_entry_2c0", "ecx", 0x2C0, "u32"),
                 ]},
            ],
        },
    },
    "ledge_pivot": {
        "title": "Ledge drop-down / step-up native ledge probe (+0x3210) & post-landing pivot/turn-start",
        "steps": [
            ("note", "Logs native LedgeBlock (+0x3210: hit, contact, normal, flags), locomotion phase (+0x5048), "
                     "player pos/quat, and every play_motion across ledge drop-down, step-up, off-angle/parallel A-taps, "
                     "and immediate 90/180-deg pivots after landing."),
            ("bytes", "per-frame player hook at 0x00AC28F2", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "play_motion FUN_00a57490 entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) as Helena. At the train-track ledge: "
                      "(1) try pressing A facing parallel/angled to the ledge (verify it rejects or turns), "
                      "(2) drop down onto the tracks and immediately turn 180 deg / run back toward the ledge, "
                      "(3) step back up onto the platform and immediately pivot 90/180 deg. "
                      "Repeat once more if convenient, then exit via menu.",
            "probes": [
                {"kind": "at", "label": "frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "per_entity": {"reg": "ebx", "stride": 2,
                                "change_fields": [(0x3B4, "u16"), (0x634, "u16"), (0xF58, "u32"), (0x5048, "u32"), (0x327C, "u32")]},
                 "fields": [
                     ("action", 0xF58, "u32"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                     ("l0_mot", 0x3B4, "u16"), ("l0_frame", 0x3FC, "f32"),
                     ("l2_mot", 0x634, "u16"), ("l2_frame", 0x67C, "f32"),
                     ("st_4e68", 0x4E68, "x32"), ("st_4e78", 0x4E78, "x32"),
                     ("phase_5048", 0x5048, "u32"),
                     ("ledge_hit", 0x3214, "u32"),
                     ("ledge_cx", 0x3220, "f32"), ("ledge_cy", 0x3224, "f32"), ("ledge_cz", 0x3228, "f32"),
                     ("ledge_nx", 0x3230, "f32"), ("ledge_nz", 0x3238, "f32"),
                     ("ledge_up", 0x3250, "u8"), ("ledge_dn", 0x3251, "u8"),
                     ("ledge_flags", 0x327C, "x32"),
                 ]},
                {"kind": "at", "label": "play_motion", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "fields": [
                     ("ret", "esp", 0, "x32"),
                     ("layer", "esp", 4, "u32"),
                     ("mot", "esp", 8, "x32"),
                     ("blend", "esp", 12, "f32"),
                     ("action", 0xF58, "u32"),
                     ("phase_5048", 0x5048, "u32"),
                 ]},
            ],
        },
    },
    "stick_pivot": {
        "title": "Left-stick pivot & locomotion placement vs animation (L0+L1, pos/quat, target yaw, phase)",
        "steps": [
            ("note", "Records every frame (stride 1) of player world pos/quat, stick angle (+0x4e98), "
                     "target yaw (+0x4ea0), locomotion phase (+0x5048), stance (+0x2f21), AND both L0 & L1 "
                     "motion/weight/frame/flags, plus every play_motion call, to match native pivot placement "
                     "against root motion and eliminate ice-skating."),
            ("bytes", "per-frame player hook at 0x00AC28F2", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "play_motion FUN_00a57490 entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) as Helena. In open space (and once after a ledge drop/climb if convenient), "
                      "attempt to 'ice skate' with the left stick: rapid left/right/back pivots from idle, "
                      "tight circles/reversals while walking & running, and 90/135/180-deg starts. Then exit via menu.",
            "probes": [
                {"kind": "at", "label": "frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "per_entity": {"reg": "ebx", "stride": 1,
                                "change_fields": [(0x3B4, "u16"), (0x4F4, "u16"), (0xF58, "u32"), (0x5048, "u32")]},
                 "fields": [
                     ("action", 0xF58, "u32"),
                     ("phase_5048", 0x5048, "u32"),
                     ("stance_2f21", 0x2F21, "u8"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                     ("stick_4e98", 0x4E98, "f32"), ("target_yaw_4ea0", 0x4EA0, "f32"),
                     ("st_4e68", 0x4E68, "x32"), ("st_4e78", 0x4E78, "x32"),
                     ("l0_mot", 0x3B4, "u16"), ("l0_w", 0x3F8, "f32"), ("l0_frame", 0x3FC, "f32"), ("l0_flags", 0x3BC, "x32"),
                     ("l1_mot", 0x4F4, "u16"), ("l1_w", 0x538, "f32"), ("l1_frame", 0x53C, "f32"), ("l1_flags", 0x4FC, "x32"),
                 ]},
                {"kind": "at", "label": "play_motion", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "fields": [
                     ("ret", "esp", 0, "x32"),
                     ("layer", "esp", 4, "u32"),
                     ("mot", "esp", 8, "x32"),
                     ("blend", "esp", 12, "f32"),
                     ("action", 0xF58, "u32"),
                     ("phase_5048", 0x5048, "u32"),
                 ]},
            ],
        },
    },
    "sprint_climb": {
        "title": "Sprint step-up (act=71) & sprint drop-down (act=72) ledge placement, root trajectory, and motion timing",
        "steps": [
            ("note", "Records every frame (stride 1) of player pos/quat, action, L0/L2 motion+frame, and LedgeBlock "
                     "(+0x3214..+0x327C) across sprint step-ups from the tracks onto the platform (and sprint drop-downs "
                     "if convenient) to match exact start distance, ease-in placement, and foot clearance over the ledge."),
            ("bytes", "per-frame player hook at 0x00AC28F2", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "play_motion FUN_00a57490 entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) as Helena. Drop down onto the train tracks, then hold Sprint (A) and "
                      "run straight into the platform ledge to do the sprint step-up (2-3 times; sprint drop-down back "
                      "onto the tracks is a bonus!). Then exit via menu.",
            "probes": [
                {"kind": "at", "label": "frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "per_entity": {"reg": "ebx", "stride": 1,
                                "change_fields": [(0x3B4, "u16"), (0x634, "u16"), (0xF58, "u32"), (0x5048, "u32"), (0x327C, "u32")]},
                 "fields": [
                     ("action", 0xF58, "u32"),
                     ("phase_5048", 0x5048, "u32"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                     ("l0_mot", 0x3B4, "u16"), ("l0_frame", 0x3FC, "f32"),
                     ("l2_mot", 0x634, "u16"), ("l2_frame", 0x67C, "f32"),
                     ("ledge_hit", 0x3214, "u32"),
                     ("ledge_cx", 0x3220, "f32"), ("ledge_cy", 0x3224, "f32"), ("ledge_cz", 0x3228, "f32"),
                     ("ledge_nx", 0x3230, "f32"), ("ledge_nz", 0x3238, "f32"),
                     ("ledge_up", 0x3250, "u8"), ("ledge_dn", 0x3251, "u8"),
                     ("ledge_flags", 0x327C, "x32"),
                 ]},
                {"kind": "at", "label": "play_motion", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "fields": [
                     ("ret", "esp", 0, "x32"),
                     ("layer", "esp", 4, "u32"),
                     ("mot", "esp", 8, "x32"),
                     ("blend", "esp", 12, "f32"),
                     ("action", 0xF58, "u32"),
                     ("phase_5048", 0x5048, "u32"),
                 ]},
            ],
        },
    },
    "roof_roll": {
        "title": "Subway roof-hole sprint leap & combat roll (act=74, 0xf2->0xf4->exit) stride-1 animation & placement",
        "steps": [
            ("note", "Records every frame (stride 1) of player pos/quat, L0/L2 motion+frame, flags_4e68, "
                     "phase_5048, and every play_motion across subway roof-hole sprint leaps (both holding "
                     "Sprint through the roll and releasing Sprint/stick out of the roll)."),
            ("bytes", "per-frame player hook at 0x00AC28F2", 0x00AC28F2, bytes.fromhex("8bc8")),
            ("bytes", "play_motion FUN_00a57490 entry", 0x00A57490, bytes.fromhex("56578b7c24108bf1")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) as Helena, climb up to the subway roof, and sprint-leap across the roof "
                      "holes 2-3 times: once keeping Sprint held through the roll, once releasing A (keep running), "
                      "and once releasing both A & stick to stop out of the roll. Then exit via menu.",
            "probes": [
                {"kind": "at", "label": "frame", "pc": 0x00AC28F2, "this": "ebx",
                 "log": "every",
                 "per_entity": {"reg": "ebx", "stride": 1,
                                "change_fields": [(0x3B4, "u16"), (0x634, "u16"), (0xF58, "u32"), (0x5048, "u32")]},
                 "fields": [
                     ("action", 0xF58, "u32"),
                     ("phase_5048", 0x5048, "u32"),
                     ("pos_x", 0x50, "f32"), ("pos_y", 0x54, "f32"), ("pos_z", 0x58, "f32"),
                     ("q_y", 0x64, "f32"), ("q_w", 0x6C, "f32"),
                     ("l0_mot", 0x3B4, "u16"), ("l0_frame", 0x3FC, "f32"),
                     ("l2_mot", 0x634, "u16"), ("l2_frame", 0x67C, "f32"),
                     ("st_4e68", 0x4E68, "x32"), ("st_4e78", 0x4E78, "x32"),
                 ]},
                {"kind": "at", "label": "play_motion", "pc": 0x00A57490, "this": "ecx",
                 "log": "every",
                 "fields": [
                     ("ret", "esp", 0, "x32"),
                     ("layer", "esp", 4, "u32"),
                     ("mot", "esp", 8, "x32"),
                     ("blend", "esp", 12, "f32"),
                     ("action", 0xF58, "u32"),
                     ("phase_5048", 0x5048, "u32"),
                 ]},
            ],
        },
    },
    "hud_ui": {
        "title": "In-game HUD cross-selector (uIdArmSelector00) & PDA (uIdGadget00) live state trace",
        "steps": [
            ("note", "Logs live uIdArmSelector00 (weapon/item cross-selector carousel: selected weapon/item, "
                     "scroll, active carousel 0=weapons 1=items, fade) and uIdGadget00 (PDA open/close state) "
                     "when pressing D-pad Left/Right/Up/Down and opening the PDA."),
            ("bytes", "uIdArmSelector00 weapon draw FUN_0096d930", 0x0096D930, bytes.fromhex("558bec83e4f8")),
            ("bytes", "uIdGadget00 FSM FUN_00996360", 0x00996360, bytes.fromhex("568bf18b4638")),
        ],
        "trace": {
            "prompt": "Load Rail Yard (s1200) as Helena. Press D-pad Left/Right a few times to cycle weapons, "
                      "D-pad Up/Down to cycle support items (herbs/spray/grenades) on the cross overlay, "
                      "aim briefly, open and close the PDA once, then exit via menu.",
            "probes": [
                {"kind": "at", "label": "arm_selector", "pc": 0x0096D930, "this": "ecx",
                 "log": "changes",
                 "fields": [
                     ("wp_count", 0x258, "u32"),
                     ("item_count", 0x25C, "u32"),
                     ("wp_scroll", 0x298, "f32"),
                     ("item_scroll", 0x29C, "f32"),
                     ("fade", 0x2A0, "f32"),
                     ("sel_wp", 0x2AC, "u32"),
                     ("sel_item", 0x2B0, "u32"),
                     ("active_axis", 0x2B4, "u32"),
                 ]},
                {"kind": "at", "label": "pda_fsm", "pc": 0x00996360, "this": "ecx",
                 "log": "changes",
                 "fields": [
                     ("pda_state", 0x38, "u32"),
                     ("pda_timer", 0x344, "f32"),
                     ("pda_page", 0x274, "u32"),
                 ]},
            ],
        },
    },
}
