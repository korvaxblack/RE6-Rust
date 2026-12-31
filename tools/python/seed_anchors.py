#!/usr/bin/env python3
"""Seed known anchors + decompiled resource-manager functions into the index."""
import sqlite3
con = sqlite3.connect("mt_framework_index.db")

strings = [
    ("0150d98c", "sResource::RemoteInfo"),
    ("016e48fc", "sResource::DecompressStream"),
    ("016e4918", "sResource::TypeInfo"),
    ("016e492c", "sResource"),
    ("016f3c90", "rArchive::CompressStream"),
    ("016f3cac", "rArchive::DecompressStream"),
    ("016f3cc8", "rArchive"),
    ("016e4770", "nativePC"),
    ("0152290c", "nativePC_dlc"),
    ("016e5514", r"%s\nativePC\sa\DX9\root.cache"),
    ("0150e894", r"\nativePC_dlc\arc\DX9\Siege.arc"),
    ("0150e8b4", r"\nativePC_dlc\arc\DX9\Ustanak.arc"),
    ("0150e8d8", r"\nativePC_dlc\arc\DX9\Slayers.arc"),
    ("0150e8fc", r"\nativePC_dlc\arc\DX9\Stand.arc"),
]
con.executemany("INSERT OR REPLACE INTO strings(addr,value) VALUES(?,?)", strings)

xrefs = [
    ("00f39a1c", "016e5514", "root.cache path in FUN_00f399c0 (writer)"),
    ("00f39ba2", "016e5514", "root.cache path in FUN_00f39b70 (reader)"),
    ("014d7dfd", "016f3cac", "rArchive::DecompressStream class-name data ref"),
    ("014d7dc0", "016f3c90", "rArchive::CompressStream class-name data ref"),
    ("014d302d", "016e48fc", "sResource::DecompressStream class-name data ref"),
]
con.executemany("INSERT INTO xrefs(from_addr,to_addr,note) VALUES(?,?,?)", xrefs)

fns = [
    ("00f399c0", "FUN_00f399c0",
     "void __fastcall FUN_00f399c0(int param_1)",
     "resource/cache",
     "root.cache WRITER. Builds '%s\\nativePC\\sa\\DX9\\root.cache', fopen wb, "
     "writes u16 count (iVar2+0x72) then per-entry 8-byte key from FUN_00f383b0; "
     "if matching rf/rf%016llX.skey exists marks entry 0. DLC entitlement cache."),
    ("00f39b70", "FUN_00f39b70",
     "void __fastcall FUN_00f39b70(int param_1)",
     "resource/cache",
     "root.cache READER. Opens same path rb, fread u16 count into (param_1+0x38), "
     "allocs count*8, reads key table into (param_1+0x34). Counterpart of FUN_00f399c0."),
    ("00f383b0", "FUN_00f383b0", None, "resource/cache",
     "Returns 8-byte (u64) key per resource index; used by root.cache writer."),
]
for addr, name, sig, sub, notes in fns:
    con.execute(
        "UPDATE functions SET signature=?, subsystem=?, notes=?, decompiled=? "
        "WHERE addr=?",
        (sig, sub, notes, 1 if sig else 0, addr))

con.commit()
print("strings:", con.execute("SELECT COUNT(*) FROM strings").fetchone()[0])
print("xrefs:", con.execute("SELECT COUNT(*) FROM xrefs").fetchone()[0])
print("tagged fns:", con.execute(
    "SELECT COUNT(*) FROM functions WHERE subsystem IS NOT NULL").fetchone()[0])
con.close()
