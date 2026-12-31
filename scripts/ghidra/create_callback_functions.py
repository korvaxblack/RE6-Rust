# -*- coding: utf-8 -*-
#@category Resident Evil 6/Animation
#@description Create missing Ghidra function boundaries for player action callbacks.
# Append new (address, label) rows to TARGETS when a sweep finds an unlabelled callback.
# Idempotent: existing functions are reported, not recreated. Run with BH6.exe open. This modifies function metadata only; it does not clear code units.
# Save the Ghidra project after verifying the created functions.

TARGETS = (
    # Sweep68
    (0x00ab78e0, "pl_act_weapon_fire callback group"),
    (0x00ab4250, "damage/bound recovery callback group"),
    # Sweep69-72
    (0x00ab4da0, "water-action callbacks for rows 520/521"),
    (0x00ab4e10, "water-action callbacks for rows 523/524"),
    (0x00ab5250, "water-action callback for rows 540/541"),
    (0x00ab5350, "water-action callback for rows 542/543"),
    (0x00ab8eb0, "weapon-reload callback for rows 106/149/199/238"),
    (0x00ab0ff0, "dash-wall-stop callback for rows 12/15/18"),
    (0x00ab5610, "climb-action callback for rows 560/563/564"),
    # Sweep73
    (0x00ab0fb0, "dash-turn hold callback for rows 9/10"),
    (0x00ab76d0, "back-step callback for rows 21/22/23"),
    # Sweep74
    (0x00ab1310, "weapon-tame-loop callback for rows 276/282/292/298"),
    (0x00ab14e0, "cover-wall ready-begin callback for rows 277/283/293/299"),
    # Sweep75
    (0x00ab4d00, "water request-arbiter callback for rows 518/532/550"),
    (0x00abeaa0, "cover-wall walk callback for rows 92/93/134/135"),
    # Sweep76
    (0x00ab1150, "gadget request-hold callback for rows 24/466"),
    (0x00ab15b0, "weapon-tame-loop fire-pair callback for rows 273/308"),
    # Sweep77
    (0x00ab18f0, "weapon-ready-loop callback for rows 309/313"),
    (0x00abdbd0, "weapon/wepmode-change callback for rows 39/41"),
    (0x00ab19c0, "weapon-ready-begin callback for row 317"),
    (0x00ab3bb0, "lying-down motion_ex callback for row 481"),
    (0x00ab4a10, "gunemp-cover motion_ex callback for row 493"),
)


def main():
    program = currentProgram
    if program is None:
        raise RuntimeError("Open BH6.exe before running this script")

    manager = program.getFunctionManager()
    tx = program.startTransaction("Create player callback boundaries")
    commit = False
    try:
        for offset, label in TARGETS:
            entry = toAddr(offset)
            function = manager.getFunctionAt(entry)
            if function is None:
                containing = manager.getFunctionContaining(entry)
                if containing is not None:
                    raise RuntimeError(
                        "0x%08x is inside existing function %s at %s" %
                        (offset, containing.getName(), containing.getEntryPoint())
                    )
                function = createFunction(entry, None)
                if function is None:
                    raise RuntimeError("Could not create function at 0x%08x" % offset)

            body = function.getBody()
            if not body.contains(entry):
                raise RuntimeError("Created function body omits 0x%08x" % offset)
            print("%s: %s entry=%s body=%s..%s" % (
                label, function.getName(), function.getEntryPoint(),
                body.getMinAddress(), body.getMaxAddress()
            ))
        commit = True
    finally:
        program.endTransaction(tx, commit)


main()
