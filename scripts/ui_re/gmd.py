#!/usr/bin/env python3
"""GMD message-file reader (RE6 PC / MT Framework v2).

Format (verified on all 19 Msg_eng/*.gmd, Sweep 102):
  0x00  char[4]  'GMD\\0'
  0x04  u32      version 0x00010202
  0x08  u32      language (1 = English)
  0x0C  u32      per-file hash (e.g. 0x31dcea3a mes_system, 0x31eaaa21 mes_file)
  0x10  u32      0
  0x14  u32      count
  0x18  u32      0
  0x1C  u32[count]  offset into the string pool; 0xFFFFFFFF = unused slot
  pool  = 0x1C + 4*count, NUL-separated UTF-8 strings
Message id = index + 1 (id 0 = pool offset 0, referenced by nobody but returned on lookup miss).

usage:  gmd.py <file.gmd>            dump id<TAB>string for every message
        gmd.py <file.gmd> 25 0x1a   look up specific ids
        gmd.py --self               run the built-in check
"""
import os
import struct
import sys

DEFAULT_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)),
                           '..', '..', 'extracted_assets', 'Msg_eng', 'soft', 'message')


def load(path):
    d = open(path, 'rb').read()
    assert d[:4] == b'GMD\0', 'not a GMD: %s' % path
    n = struct.unpack_from('<I', d, 0x14)[0]
    tab = struct.unpack_from('<%dI' % n, d, 0x1c)
    pool = 0x1c + 4 * n
    out = {}
    for i, o in enumerate(tab):
        if o == 0xFFFFFFFF:
            continue
        p = pool + o
        e = d.find(b'\0', p)          # last entry may point at EOF
        out[i + 1] = d[p:e if e >= 0 else len(d)].decode('utf-8', 'replace')
    return out


def self_check():
    m = load(os.path.join(DEFAULT_DIR, 'mes_system_eng.gmd'))
    assert len(m) == 1643, len(m)
    assert m[19] == 'Ada' and m[25] == 'Jake' and m[26] == 'Sherry'
    assert m[155] == '<ICON BTN_A>'
    f = load(os.path.join(DEFAULT_DIR, 'mes_file_eng.gmd'))
    assert f[64] == 'Combo Bonus +' and f[65] == 'Limit Breaker'
    print('gmd self-check OK')


if __name__ == '__main__':
    if len(sys.argv) < 2 or sys.argv[1] == '--self':
        self_check()
    elif len(sys.argv) == 2:
        for k, v in load(sys.argv[1]).items():
            print('%d\t%s' % (k, v.replace('\r\n', '\\n')))
    else:
        m = load(sys.argv[1])
        for a in sys.argv[2:]:
            q = int(a, 0)
            print('%d\t%r' % (q, m.get(q)))
