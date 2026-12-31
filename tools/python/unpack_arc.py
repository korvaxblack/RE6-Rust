#!/usr/bin/env python3
"""MT Framework .arc unpacker (RE6 PC). Stdlib-only replica of Gibbed ArchiveFile.cs.

Header: 'ARC\\0'(4) version(u16) count(u16), then count*80-byte entries:
  name[64] asciiz, typeHash(u32), compressedSize(u32), flags(u32), offset(u32)
  flags(LE): uncompressedSize = flags & 0x1FFFFFFF ; quality = (flags>>29)&7
Blocks are zlib; stored raw when compressedSize == uncompressedSize.
"""
import os, sys, struct, zlib, json

def load_type_map(cfg):
    m = {}
    if not cfg or not os.path.exists(cfg):
        return m
    for line in open(cfg, encoding="utf-8", errors="replace"):
        line = line.split("#", 1)[0].strip()
        if not line:
            continue
        parts = line.split(None, 2)
        if len(parts) >= 2:
            m[int(parts[0], 16)] = parts[1]  # hash -> ".ext"
    return m

def unpack(arc_path, out_dir, type_map, unknown):
    with open(arc_path, "rb") as f:
        data = f.read()
    if data[:4] != b"ARC\x00":
        raise ValueError(f"bad magic in {arc_path}: {data[:4]!r}")
    version, count = struct.unpack_from("<HH", data, 4)
    entries = []
    for i in range(count):
        base = 8 + i * 80
        name = data[base:base+64].split(b"\x00", 1)[0].decode("ascii", "replace")
        type_hash, csize, flags, offset = struct.unpack_from("<IIII", data, base+64)
        usize = flags & 0x1FFFFFFF
        entries.append((name, type_hash, csize, usize, offset))
    written = 0
    for name, type_hash, csize, usize, offset in entries:
        ext = type_map.get(type_hash)
        if ext is None:
            ext = ".UNK#%08X" % type_hash
            unknown[type_hash] = unknown.get(type_hash, 0) + 1
        rel = name.replace("\\", "/") + ext
        dst = os.path.join(out_dir, rel)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        blob = data[offset:offset+csize]
        out = blob if csize == usize else zlib.decompress(blob)
        with open(dst, "wb") as o:
            o.write(out)
        written += 1
    return version, count, written

def main():
    if len(sys.argv) < 3:
        print("usage: unpack_arc.py <out_dir> <type_cfg> <arc> [arc...]")
        sys.exit(1)
    out_root, cfg = sys.argv[1], sys.argv[2]
    arcs = sys.argv[3:]
    type_map = load_type_map(cfg)
    unknown = {}
    log = []
    for arc in arcs:
        stem = os.path.splitext(os.path.basename(arc))[0]
        out_dir = os.path.join(out_root, stem)
        try:
            v, c, w = unpack(arc, out_dir, type_map, unknown)
            log.append({"arc": arc, "version": v, "entries": c, "written": w})
            print(f"OK  {arc}  v{v} entries={c} written={w}")
        except Exception as e:
            log.append({"arc": arc, "error": str(e)})
            print(f"ERR {arc}  {e}", file=sys.stderr)
    # dump unknown type-hash catalogue (sorted by frequency)
    cat = sorted(unknown.items(), key=lambda kv: -kv[1])
    with open(os.path.join(out_root, "_unknown_type_hashes.json"), "w") as o:
        json.dump([{"hash": "%08X" % h, "count": n} for h, n in cat], o, indent=2)
    with open(os.path.join(out_root, "_unpack_log.json"), "w") as o:
        json.dump(log, o, indent=2)
    print(f"\nunknown type hashes: {len(unknown)}  (see _unknown_type_hashes.json)")

if __name__ == "__main__":
    main()
