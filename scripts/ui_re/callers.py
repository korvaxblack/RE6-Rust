from re6dis import *
import re,sys,collections
tgt=int(sys.argv[1],16)
text=[s for s in pe.sections if s.Name.startswith(b'.text')][0]
t0=base+text.VirtualAddress; tb=rd(t0,text.Misc_VirtualSize)
out=collections.defaultdict(list)
for m in re.finditer(rb'\xE8',tb):
    va=t0+m.start()
    if (va+5+struct.unpack('<i',tb[m.start()+1:m.start()+5])[0])&0xffffffff!=tgt: continue
    # find preceding push imm
    pre=tb[m.start()-12:m.start()]
    arg='?'
    for k in range(len(pre)-2,-1,-1):
        if pre[k]==0x6a: arg=pre[k+1]; break
        if pre[k]==0x68 and k+5<=len(pre): arg=struct.unpack('<I',pre[k+1:k+5])[0]; break
    out[arg if isinstance(arg,str) else hex(arg)].append(hex(va))
for k,v in sorted(out.items()): print(k,len(v),v[:6])
