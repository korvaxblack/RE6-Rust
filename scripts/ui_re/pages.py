#!/usr/bin/env python3
"""Extract uIdMenu page-handler label tables (msgId, slot) via 0x97d5e0 call sites.

usage: pages.py [fnaddr...]   (default = the 13 handlers from the dispatcher 0x9c4db0)
"""
import sys, struct
from re6dis import rd, base, pe
import capstone
md = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
md.detail = True

TEXT = [s for s in pe.sections if s.Name.startswith(b'.text')][0]
T0 = base + TEXT.VirtualAddress
TB = rd(T0, TEXT.Misc_VirtualSize)


def insns(va, n=4000):
    for i in md.disasm(rd(va, min(n * 8, 0x8000)), va):
        yield i
        pass


def calls_in(start, end, target):
    out = []
    for i in insns(start, (end - start) // 4 + 8):
        if i.address >= end:
            break
        if i.mnemonic == 'call' and i.operands and i.operands[0].type == 2:
            if (i.operands[0].imm & 0xffffffff) == target:
                out.append(i.address)
    return out


def pushes_before(va, limit=24):
    """collect push imm going backwards from va (disasm a window)"""
    win = rd(va - limit, limit)
    got = []
    for i in md.disasm(win, va - limit):
        if i.mnemonic.startswith('push') and i.operands and i.operands[0].type == 2:
            got.append(i.operands[0].imm & 0xffffffff)
        elif i.mnemonic == 'call':
            got = got  # keep
    return got[-3:]


def labels(start, end):
    res = []
    for c in calls_in(start, end, 0x0097d5e0):
        p = pushes_before(c)
        if len(p) >= 2:
            res.append((p[-2], p[-1]))          # (msgId, slot)
    return res


if __name__ == '__main__':
    import gmd, os
    msg = {}
    d = os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', '..',
                     'extracted_assets', 'Msg_eng', 'soft', 'message')
    for f in sorted(os.listdir(d)):
        if f.endswith('.gmd'):
            msg[f[4:-8]] = gmd.load(os.path.join(d, f))
    fns = [(int(a, 16), None) for a in sys.argv[1:]]
    if not fns:
        fns = [(0x9c42a0, 3), (0x9c0e50, 4), (0x9c44a0, 7), (0x9bd220, 0x14),
               (0x9be100, 0x18), (0x9be530, 0x19), (0x9c1cf0, 0x1b),
               (0x9c46d0, 0x1f), (0x9c4950, 0x21), (0x9bee60, 0x24),
               (0x9c4ac0, 0x25), (0x9bf8d0, 0x27), (0x9c3d10, None)]
    for va, page in fns:
        end = va
        while True:                       # next 0xCC padding = end of function
            end += 1
            if rd(end, 1)[0] == 0xcc and rd(end + 1, 1)[0] == 0xcc:
                break
        print('== fn %#010x page %s  size %#x' % (va, page, end - va))
        for mid, slot in sorted(labels(va, end)):
            s = None
            for k, m in msg.items():
                if m.get(mid):
                    s = m[mid]
                    break
            print('   slot %#04x msg %#06x %r' % (slot, mid, s))
