#!/usr/bin/env python3
"""Seed the zlib decompression functions = the concrete .arc decompress path (res vtable +0x28)."""
import sqlite3
con = sqlite3.connect("mt_framework_index.db")

meta = [
    ("013e49a0", "zlib_inflateInit2_", "int inflateInit2_(z_streamp strm, int windowBits, char* version, int stream_size)",
     "resource/zlib",
     "zlib inflateInit2_. Checks version[0]=='1' and stream_size==0x38(56) else Z_VERSION_ERROR(-6); "
     "allocs 0x1ba8-byte inflate_state via zcalloc; windowBits=15 -> wrapper flag (iVar+8)=(15>>4)+1=1 "
     "(expect zlib header + Adler-32), window=2^15 32K; calls inflateReset FUN_013e4950. "
     "CONFIRMS standard zlib stream (not raw/gzip)."),
    ("013e4a70", "zlib_inflateInit_", "int inflateInit_(z_streamp strm, char* version, int stream_size)",
     "resource/zlib",
     "zlib inflateInit_. Tail-calls inflateInit2_(strm, windowBits=0xf, version, size). Called by sResource "
     "loader worker FUN_00f2c750 on the stack z_stream with version '1.2.1', size 0x38."),
    ("013e4b90", "zlib_inflate", "int inflate(z_streamp strm, int flush)", "resource/zlib",
     "zlib inflate() - the actual DEFLATE decompressor. References error strings 'incorrect header check' "
     "@01701ec0, 'incorrect length check', 'incorrect data check'. Called (indirectly, vtable) from the "
     "sResource decompress-stream glue at 00f2bbff and from 0118d533."),
    ("013e4950", "zlib_inflateReset", None, "resource/zlib", "zlib inflateReset (called by inflateInit2_)."),
    ("013e5ed0", "zlib_inflateEnd", "int inflateEnd(z_streamp strm)", "resource/zlib",
     "zlib inflateEnd. Called as the loader stream-ctx dtor in worker FUN_00f2c750 (frees inflate_state)."),
    ("013e7520", "zlib_zcalloc", None, "resource/zlib", "zlib default zcalloc (z_stream alloc hook)."),
    ("013e7540", "zlib_zcfree", None, "resource/zlib", "zlib default zcfree (z_stream free hook)."),
]
for addr,name,sig,sub,notes in meta:
    con.execute("UPDATE functions SET name=?, signature=?, subsystem=?, notes=?, decompiled=? WHERE addr=?",
                (name, sig, sub, notes, 1, addr))

strings = [
    ("01701ec0", '"incorrect header check" (zlib inflate)'),
    ("01701d48", '"incorrect length check" (zlib inflate)'),
    ("01701d60", '"incorrect data check" (zlib inflate)'),
    ("01702068", '" inflate 1.2.1 Copyright 1995-2003 Mark Adler " (zlib banner)'),
]
for addr,val in strings:
    con.execute("INSERT OR REPLACE INTO strings(addr,value) VALUES(?,?)", (addr,val))

xrefs = [
    ("013e4a70","013e49a0","inflateInit_ -> inflateInit2_(windowBits=15)"),
    ("013e49a0","013e4950","inflateInit2_ -> inflateReset"),
    ("00f2c750","013e4a70","worker inits stack z_stream via inflateInit_"),
    ("00f2c750","013e5ed0","worker ctx dtor = inflateEnd"),
    ("00f2bbff","013e4b90","sResource decompress glue -> zlib inflate (vtable-only, fn undefined in Ghidra)"),
    ("0118d533","013e4b90","2nd inflate call site"),
]
con.executemany("INSERT INTO xrefs(from_addr,to_addr,note) VALUES(?,?,?)", xrefs)
con.commit()
print("decompiled:", con.execute("SELECT COUNT(*) FROM functions WHERE decompiled=1").fetchone()[0])
print("zlib subsystem:", con.execute("SELECT COUNT(*) FROM functions WHERE subsystem='resource/zlib'").fetchone()[0])
print("strings:", con.execute("SELECT COUNT(*) FROM strings").fetchone()[0])
print("xrefs:", con.execute("SELECT COUNT(*) FROM xrefs").fetchone()[0])
con.close()
