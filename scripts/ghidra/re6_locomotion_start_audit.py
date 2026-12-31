# -*- coding: utf-8 -*-
#@category Resident Evil 6/Animation
#@description Decompile the native locomotion start-phase and motion-loader path.
# Read-only Ghidra Script Manager audit for reported sprint/run start replays.
# Run with BH6.exe open. Writes only the requested report file; does not edit program data.
# Args: [report_path]

from ghidra.app.decompiler import DecompInterface
import codecs

DECOMPILE_TIMEOUT_SECONDS = 30
MAX_CODE_CHARS = 50000

# These addresses follow the native locomotion phase -> selector -> layer-load path.
TARGETS = [
    (0x00a68e30, "master locomotion FSM; phase transitions and per-frame selector calls"),
    (0x00a57580, "action-to-locomotion intent mapping"),
    (0x00ab0e30, "action-8 evaluator callback address; may lack a Ghidra function boundary"),
    (0x00fa8170, "motion-state completion predicate"),
    (0x00a49ad0, "locomotion phase reset helper"),
    (0x00a5c6d0, "one-shot locomotion mode selector"),
    (0x00a5ce50, "loop locomotion mode selector"),
    (0x00a4a420, "paired layer motion request helper"),
    (0x0062f120, "base playMotion vtable target"),
    (0x00facf00, "animation-layer state initialization / clip load"),
]


def addr_text(address):
    return "0x%08x" % (int(address.getOffset()) & 0xffffffff)


def callers(program, function):
    refs = program.getReferenceManager().getReferencesTo(function.getEntryPoint())
    seen = set()
    result = []
    for ref in refs:
        try:
            if not ref.getReferenceType().isCall():
                continue
        except Exception:
            continue
        source = ref.getFromAddress()
        caller = program.getFunctionManager().getFunctionContaining(source)
        item = (addr_text(source), str(caller.getName()) if caller is not None else "<no function>")
        if item not in seen:
            seen.add(item)
            result.append(item)
    result.sort(key=lambda item: item[0])
    return result


def main():
    args = getScriptArgs()
    output = args[0] if len(args) > 0 else str(askFile("Save locomotion audit report", "Save"))
    program = currentProgram
    if program is None:
        raise RuntimeError("Open BH6.exe before running this script")

    decompiler = DecompInterface()
    if not decompiler.openProgram(program):
        raise RuntimeError("Decompiler could not open current program")

    lines = [
        "# RE6 locomotion start / replay audit",
        "",
        "- Program: `%s`" % str(program.getName()),
        "- Scope: native static decompilation only; this report does not prove runtime cursor behavior or identify an authored clip without asset corroboration.",
        "- Ghidra version/project: `%s` / `%s`" % (str(currentProgram.getLanguage().getLanguageID()), str(currentProgram.getDomainFile().getPathname())),
        "",
        "## Target path",
        "",
    ]
    function_manager = program.getFunctionManager()
    for address_value, purpose in TARGETS:
        address = toAddr(address_value)
        function = function_manager.getFunctionAt(address)
        if function is None:
            function = function_manager.getFunctionContaining(address)
        lines.append("### `%s` — %s" % (addr_text(address), purpose))
        lines.append("")
        if function is None:
            lines.append("No containing Ghidra function was found at this address.")
            lines.append("")
            continue
        lines.append("- Function: `%s` at `%s`" % (str(function.getName()), addr_text(function.getEntryPoint())))
        refs = callers(program, function)
        if refs:
            lines.append("- Direct call references: " + ", ".join("`%s` (%s)" % item for item in refs))
        else:
            lines.append("- Direct call references: none identified by Ghidra")
        lines.append("")
        try:
            result = decompiler.decompileFunction(function, DECOMPILE_TIMEOUT_SECONDS, monitor)
            if result is None or not result.decompileCompleted():
                lines.append("Decompilation failed: `%s`" % (str(result.getErrorMessage()) if result is not None else "no result"))
            else:
                code = str(result.getDecompiledFunction().getC())
                if len(code) > MAX_CODE_CHARS:
                    code = code[:MAX_CODE_CHARS] + "\n/* truncated by script at %d characters */\n" % MAX_CODE_CHARS
                lines.extend(["```c", code, "```"])
        except Exception as error:
            lines.append("Decompilation error: `%s`" % str(error))
        lines.append("")
        if monitor.isCancelled():
            lines.append("Audit stopped because the Ghidra task was cancelled.")
            break

    try:
        decompiler.dispose()
    except Exception:
        pass
    with codecs.open(output, "w", "utf-8") as report:
        report.write("\n".join(lines) + "\n")
    println("Wrote read-only locomotion audit: %s" % output)


main()
