# -*- coding: utf-8 -*-
#@category Resident Evil 6/Animation
#@description Inventory action-table evaluator callbacks, identify undocumented candidates, and save prioritized decompilations.
# RE6 BH6.exe callback-table triage. Run inside Ghidra's Script Manager with the
# BH6 program open; this uses Ghidra's live Program/Decompiler APIs, not an MCP URL.
# The defaults come from the current specs and are configurable through script args.
# Args: [spec_dir] [report_path] [table_base] [action_count] [max_decompiles]

from ghidra.app.decompiler import DecompInterface
import codecs
import os
import re

DEFAULT_TABLE_BASE = 0x01769db8
PLAYER_ACTION_COUNT = 705  # Rows 0–704; rows 705–716 are enemy metadata, not callback pointers.
DEFAULT_ACTION_COUNT = PLAYER_ACTION_COUNT
DEFAULT_MAX_DECOMPILES = 32
MAX_REPORTED_PSEUDOCODES = 32
MAX_PSEUDOCODE_CHARS = 18000
DECOMPILE_TIMEOUT_SECONDS = 15
SPEC_NAMES = [
    "AGENT_HANDOFF.md",
    "PLAYER_CONTROLLER.md",
    "ACTION_TABLE.md",
    "ANIMATION_FORMAT.md",
    "COMBAT_MECHANICS.md",
]
INTEREST_FIELDS = ["0x4e68", "0x4e78", "0x4e88", "0xf58", "0x4a6", "0x4a8"]
DISPATCH_HELPERS = [
    "0xa47700", "0xa480b0", "0xa49020", "0xa45ef0",
    "0xa5ae90", "0xa45d60", "0xa47a50", "0xa47840",
]


def parse_int(value, default):
    if value is None or str(value).strip() == "":
        return default
    return int(str(value), 0)


def address_text(address):
    return "0x%08x" % (int(address.getOffset()) & 0xffffffff)


def read_spec_text(spec_dir):
    parts = []
    found = []
    for name in SPEC_NAMES:
        path = os.path.join(spec_dir, name)
        if os.path.isfile(path):
            try:
                with codecs.open(path, "r", "utf-8") as source:
                    text = source.read()
                if name == "ACTION_TABLE.md":
                    # Keep narrative sweep notes but exclude raw rows, whose callback
                    # addresses alone must not make every evaluator look documented.
                    text = "\n".join(line for line in text.splitlines() if not re.match(r"^\s*\|\s*\d+\s*\|", line))
                parts.append(text.lower())
                found.append(name)
            except Exception as error:
                println("Warning: could not read %s: %s" % (path, error))
    return "\n".join(parts), found


def read_action_metadata(spec_dir):
    metadata = {}
    path = os.path.join(spec_dir, "ACTION_TABLE.md")
    if not os.path.isfile(path):
        return metadata
    try:
        with codecs.open(path, "r", "utf-8") as source:
            for line in source:
                columns = line.split("|")
                if len(columns) < 6:
                    continue
                try:
                    action_id = int(columns[1].strip())
                except Exception:
                    continue
                metadata[action_id] = (columns[2].strip(), columns[3].strip(), columns[4].strip())
    except Exception as error:
        println("Warning: could not parse action rows from %s: %s" % (path, error))
    return metadata


def action_label(action_id, metadata):
    row = metadata.get(action_id)
    if row is None:
        return str(action_id)
    return "%d %s (flags %s, eval %s)" % (action_id, row[0], row[1], row[2])


def is_documented(group, spec_text):
    if not spec_text:
        return None
    fn = group["function"]
    entry = fn.getEntryPoint()
    name = str(fn.getName()).lower()
    value = int(entry.getOffset()) & 0xffffffff
    digits = "%08x" % value
    # Specs often omit leading zeroes (e.g. 0xabfc40 for 0x00abfc40).
    forms = [name, "0x" + digits, digits]
    min_width = max(6, len(digits.lstrip("0")))
    for width in range(min_width, 9):
        short = digits[-width:]
        forms.extend(("0x" + short, short))
    for form in forms:
        if re.search(r"(?<![0-9a-f])" + re.escape(form) + r"(?![0-9a-f])", spec_text):
            return True
    return False


def resolve_function(function_manager, address):
    function = function_manager.getFunctionAt(address)
    if function is None:
        function = function_manager.getFunctionContaining(address)
    return function


def read_callback_table(program, table_base, action_count, monitor):
    memory = program.getMemory()
    function_manager = program.getFunctionManager()
    base = toAddr(table_base)
    groups = {}
    unresolved = []
    read_count = 0
    for action_id in range(action_count):
        if monitor.isCancelled():
            break
        slot = base.add(action_id * 4)
        if not memory.contains(slot):
            unresolved.append((action_id, "table slot outside memory: " + address_text(slot)))
            break
        try:
            callback_value = int(memory.getInt(slot)) & 0xffffffff
        except Exception as error:
            unresolved.append((action_id, "cannot read slot %s: %s" % (address_text(slot), error)))
            continue
        read_count += 1
        if callback_value == 0:
            continue
        # The table word is an unsigned 32-bit value; use the String overload so
        # PyGhidra doesn't try to coerce values above 0x7fffffff to Java int.
        callback_address = toAddr("0x%08x" % callback_value)
        function = resolve_function(function_manager, callback_address)
        if function is None:
            unresolved.append((action_id, "callback %s has no containing Ghidra function" % address_text(callback_address)))
            continue
        entry = function.getEntryPoint()
        key = address_text(entry)
        if key not in groups:
            groups[key] = {
                "function": function,
                "actions": [],
                "callback_slots": [],
                "callback_addresses": [],
                "pseudocode": None,
                "decompile_error": None,
                "callers": [],
                "documented": None,
                "score": 0,
                "signals": [],
            }
        groups[key]["actions"].append(action_id)
        slot_text = address_text(slot)
        if slot_text not in groups[key]["callback_slots"]:
            groups[key]["callback_slots"].append(slot_text)
        callback_text = address_text(callback_address)
        if callback_text not in groups[key]["callback_addresses"]:
            groups[key]["callback_addresses"].append(callback_text)
    return base, groups, unresolved, read_count


def collect_callers(program, group):
    refs = program.getReferenceManager().getReferencesTo(group["function"].getEntryPoint())
    seen = set()
    callers = []
    for ref in refs:
        try:
            if not ref.getReferenceType().isCall():
                continue
        except Exception:
            continue
        from_address = ref.getFromAddress()
        caller = program.getFunctionManager().getFunctionContaining(from_address)
        caller_name = str(caller.getName()) if caller is not None else "<no containing function>"
        item = (address_text(from_address), caller_name)
        if item not in seen:
            seen.add(item)
            callers.append(item)
    callers.sort(key=lambda item: item[0])
    return callers


def decompile_candidates(program, groups, spec_text, max_decompiles, monitor):
    for group in groups.values():
        group["documented"] = is_documented(group, spec_text)
        group["callers"] = collect_callers(program, group)

    candidates = [group for group in groups.values() if group["documented"] is not True]
    candidates.sort(key=lambda group: (-len(group["actions"]), address_text(group["function"].getEntryPoint())))
    selected = candidates[:max_decompiles]

    decompiler = DecompInterface()
    if not decompiler.openProgram(program):
        for group in selected:
            group["decompile_error"] = "Decompiler could not open the current program"
        return candidates, 0

    completed = 0
    for index, group in enumerate(selected):
        if monitor.isCancelled():
            break
        fn = group["function"]
        monitor.setMessage("Decompiling callback %s (%d/%d)" % (address_text(fn.getEntryPoint()), index + 1, len(selected)))
        try:
            result = decompiler.decompileFunction(fn, DECOMPILE_TIMEOUT_SECONDS, monitor)
            if result is not None and result.decompileCompleted():
                group["pseudocode"] = str(result.getDecompiledFunction().getC())
                completed += 1
            else:
                group["decompile_error"] = str(result.getErrorMessage()) if result is not None else "No decompiler result"
        except Exception as error:
            group["decompile_error"] = str(error)

        text = (group["pseudocode"] or "").lower()
        field_hits = [marker for marker in INTEREST_FIELDS if marker in text]
        helper_hits = [marker for marker in DISPATCH_HELPERS if marker in text]
        group["signals"] = field_hits + helper_hits
        group["score"] = 10 + max(0, len(group["actions"]) - 1) * 2 + min(6, len(field_hits)) + min(8, len(helper_hits) * 2)
    try:
        decompiler.dispose()
    except Exception:
        pass
    candidates.sort(key=lambda group: (-group["score"], -len(group["actions"]), address_text(group["function"].getEntryPoint())))
    return candidates, completed


def documented_text(group):
    if group["documented"] is None:
        return "not checked (spec folder unavailable)"
    return "yes" if group["documented"] else "no name/address match found"


def write_report(path, program, table_base, action_count, read_count, groups, unresolved, spec_files, action_metadata, candidates, completed, max_decompiles):
    lines = []
    lines.append("# RE6 action-callback animation triage")
    lines.append("")
    lines.append("- Program: `%s`" % str(program.getName()))
    lines.append("- Callback table: `%s`, scanned entries: `%d` (read `%d` slots)" % (address_text(table_base), action_count, read_count))
    lines.append("- Unique callback functions: `%d`; invalid/unresolved nonzero entries: `%d`" % (len(groups), len(unresolved)))
    lines.append("- Spec files found: %s" % (", ".join(spec_files) if spec_files else "none; documentation comparison was skipped"))
    lines.append("- Candidate decompilation limit: `%d`; decompiled successfully: `%d`" % (max_decompiles, completed))
    lines.append("")
    lines.append("> Triage aid only: table references identify native action evaluators, not clip IDs or viewer bindings. A missing text match is not proof a behavior is new; verify every candidate against the specs, callback context, animation data, and viewer source before documenting it.")
    lines.append("")
    lines.append("## Callback inventory")
    lines.append("")
    lines.append("| Action rows (class / flags / evaluator) | Table slot(s) | Callback pointer(s) | Function entry / name | Spec mention | Heuristic score |")
    lines.append("|---|---|---|---|---|---:|")
    for key in sorted(groups.keys(), key=lambda item: int(item, 16)):
        group = groups[key]
        fn = group["function"]
        score = str(group["score"]) if group["pseudocode"] is not None else "not scored"
        lines.append("| %s | %s | %s | `%s` `%s` | %s | %s |" % (
            "; ".join(action_label(value, action_metadata) for value in sorted(group["actions"])),
            ", ".join("`%s`" % value for value in sorted(group["callback_slots"])),
            ", ".join("`%s`" % value for value in sorted(group["callback_addresses"])),
            address_text(fn.getEntryPoint()), str(fn.getName()), documented_text(group), score))
    if unresolved:
        lines.append("")
        lines.append("## Nonzero pointers without a function")
        lines.append("")
        for action_id, message in unresolved[:100]:
            lines.append("- Action %d: %s" % (action_id, message))
        if len(unresolved) > 100:
            lines.append("- ... and %d more" % (len(unresolved) - 100))
    lines.append("")
    lines.append("## Prioritized candidate decompilations")
    lines.append("")
    emitted = 0
    for group in candidates:
        if emitted >= MAX_REPORTED_PSEUDOCODES:
            break
        if group["pseudocode"] is None and group["decompile_error"] is None:
            continue
        fn = group["function"]
        lines.append("### Score %d — %s `%s` (actions %s)" % (
            group["score"], address_text(fn.getEntryPoint()), str(fn.getName()), "; ".join(action_label(value, action_metadata) for value in sorted(group["actions"]))))
        lines.append("")
        callers = group["callers"][:12]
        if callers:
            lines.append("Call references: " + "; ".join("`%s` %s" % (address, name) for address, name in callers))
        else:
            lines.append("Call references: none identified")
        lines.append("Matched indicators: " + (", ".join("`%s`" % value for value in group["signals"]) if group["signals"] else "none of the simple field/helper indicators"))
        lines.append("")
        if group["pseudocode"] is not None:
            body = group["pseudocode"]
            if len(body) > MAX_PSEUDOCODE_CHARS:
                body = body[:MAX_PSEUDOCODE_CHARS] + "\n/* truncated by report limit */"
            lines.append("```c")
            lines.append(body)
            lines.append("```")
        else:
            lines.append("Decompilation unavailable: `%s`" % group["decompile_error"])
        lines.append("")
        emitted += 1
    if len(candidates) > max_decompiles:
        lines.append("Candidate decompilations were capped; increase `max_decompiles` (script argument 5) to inspect more undocumented callbacks.")
        lines.append("")
    lines.append("## Recommended manual follow-up")
    lines.append("")
    lines.append("1. Check action IDs and callback slots against `ACTION_TABLE.md`.")
    lines.append("2. Verify novelty in `AGENT_HANDOFF.md`, `PLAYER_CONTROLLER.md`, `ANIMATION_FORMAT.md`, and `COMBAT_MECHANICS.md`.")
    lines.append("3. Trace request producers and shared helpers in Ghidra; do not infer clip identity from action IDs.")
    lines.append("4. Search `re6_archive/src/` and `re6_archive/examples/play.rs` for an actual viewer binding before changing status tags.")
    with codecs.open(path, "w", "utf-8") as output:
        output.write("\n".join(lines) + "\n")


def main():
    args = [str(value) for value in getScriptArgs()]
    spec_dir = args[0] if len(args) > 0 else ""
    report_path = args[1] if len(args) > 1 else ""
    table_base = parse_int(args[2], DEFAULT_TABLE_BASE) if len(args) > 2 else DEFAULT_TABLE_BASE
    action_count = parse_int(args[3], DEFAULT_ACTION_COUNT) if len(args) > 3 else DEFAULT_ACTION_COUNT
    max_decompiles = parse_int(args[4], DEFAULT_MAX_DECOMPILES) if len(args) > 4 else DEFAULT_MAX_DECOMPILES

    if action_count < 1 or action_count > PLAYER_ACTION_COUNT:
        raise ValueError(
            "action_count must be between 1 and %d player callback rows; rows 705–716 are enemy metadata, not callback pointers" % PLAYER_ACTION_COUNT
        )
    if max_decompiles < 0:
        raise ValueError("max_decompiles cannot be negative")
    if currentProgram.getDefaultPointerSize() != 4:
        raise RuntimeError("This table scanner expects the 32-bit BH6 program")
    if not spec_dir:
        spec_dir = str(askDirectory("Choose the Resident Evil 6 spec folder", "Select folder").getAbsolutePath())
    if not os.path.isdir(spec_dir):
        raise ValueError("spec_dir must be the Resident Evil 6 folder containing the five spec markdowns")
    if not report_path:
        report_path = str(askFile("Save callback triage report", "Save report").getAbsolutePath())

    spec_text, spec_files = read_spec_text(spec_dir)
    if not spec_files:
        raise RuntimeError("No spec markdown files found in the selected folder")
    action_metadata = read_action_metadata(spec_dir)
    table_base_addr, groups, unresolved, read_count = read_callback_table(currentProgram, table_base, action_count, monitor)
    if not groups and read_count == 0:
        raise RuntimeError("No callback entries could be read; confirm the BH6 program and table base")
    candidates, completed = decompile_candidates(currentProgram, groups, spec_text, max_decompiles, monitor)
    write_report(report_path, currentProgram, table_base_addr, action_count, read_count, groups, unresolved, spec_files, action_metadata, candidates, completed, max_decompiles)
    println("Wrote RE6 callback triage report: " + report_path)
    println("Unique callback functions: %d; prioritized candidates decompiled: %d" % (len(groups), completed))
    println("Review the report manually; it does not establish animation clips or viewer bindings.")


main()
