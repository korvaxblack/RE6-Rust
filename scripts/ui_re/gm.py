from re6dis import *
import re,sys
def gmrefs(f,n=1500):
    ins=dis(f,n,False); regs={}; out=set()
    for l in ins:
        if ' int3' in l: break
        m=re.match(r'\S+ mov (e\w\w), dword ptr \[0x17cf454\]',l)
        if m: regs[m.group(1)]=1; continue
        for r in list(regs):
            mm=re.search(r'\[%s \+ (0x[0-9a-f]+)\]'%r,l)
            if mm: out.add(mm.group(1)+('W' if re.match(r'\S+ (mov|inc|dec|add|sub|or|and) (dword|byte|word) ptr \[%s'%r,l) else ''))
        m=re.match(r'\S+ \w+ (e\w\w), ',l)
        if m and m.group(1) in regs and '0x17cf454' not in l: regs.pop(m.group(1))
    return sorted(out,key=lambda x:int(x.rstrip('W'),16))
for a in sys.argv[1:]: print(a,gmrefs(int(a,16)))
