#!/usr/bin/env python3
"""Seed mt_framework_index.db from a Ghidra list_functions dump.
Loads name+address skeleton cheaply; pseudocode/signature filled incrementally.
"""
import re, sqlite3, sys

DB = "mt_framework_index.db"
LIST = sys.argv[1] if len(sys.argv) > 1 else "function_list.txt"

schema = """
CREATE TABLE IF NOT EXISTS functions (
  addr        TEXT PRIMARY KEY,   -- '00401000'
  name        TEXT NOT NULL,      -- 'FUN_00401000' or renamed
  signature   TEXT,              -- decompiled prototype
  pseudocode  TEXT,              -- full C pseudocode
  subsystem   TEXT,              -- 'resource','archive',... (manual tag)
  decompiled  INTEGER DEFAULT 0,  -- 1 once pseudocode stored
  notes       TEXT
);
CREATE INDEX IF NOT EXISTS idx_fn_name ON functions(name);
CREATE INDEX IF NOT EXISTS idx_fn_sub  ON functions(subsystem);

CREATE TABLE IF NOT EXISTS strings (
  addr  TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS xrefs (
  from_addr TEXT, to_addr TEXT, note TEXT
);
"""

line_re = re.compile(r'^(\S+) at ([0-9a-fA-F]+)\s*$')

def main():
    con = sqlite3.connect(DB)
    con.executescript(schema)
    rows = []
    with open(LIST, encoding="utf-8", errors="replace") as fh:
        for ln in fh:
            m = line_re.match(ln)
            if m:
                rows.append((m.group(2).lower(), m.group(1)))
    con.executemany(
        "INSERT OR IGNORE INTO functions(addr,name) VALUES(?,?)", rows)
    con.commit()
    n = con.execute("SELECT COUNT(*) FROM functions").fetchone()[0]
    print(f"loaded {len(rows)} parsed lines; functions table now {n} rows")
    con.close()

if __name__ == "__main__":
    main()
