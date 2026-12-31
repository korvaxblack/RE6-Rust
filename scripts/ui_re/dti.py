import os
from re6dis import *
import re
data=img
text=[s for s in pe.sections if s.Name.startswith(b'.text')][0]
t0=text.VirtualAddress; tb=img[t0:t0+text.Misc_VirtualSize]
names={}
# all DTI registrations: push size(68 imm32) push parent(68) push name(68) mov ecx,dti(B9) call e67920
res=[]
for m in re.finditer(rb'\x68(....)\x68(....)\x68(....)\xB9(....)\xE8(....)',tb,re.S):
    size,parent,name,dti=[struct.unpack('<I',g)[0] for g in m.groups()[:4]]
    va=base+t0+m.start()
    try: s=rd(name,64).split(b'\0')[0].decode()
    except: continue
    if not re.fullmatch(r'[A-Za-z_][\w:]*',s): continue
    # find mov [dti], vtbl after
    post=tb[m.end():m.end()+40]
    mm=re.search(rb'\xC7\x05'+re.escape(struct.pack('<I',dti))+rb'(....)',post,re.S)
    vt=struct.unpack('<I',mm.group(1))[0] if mm else 0
    res.append((s,dti,size,parent,vt))
dmap={r[1]:r[0] for r in res}
import json
out=[]
for s,dti,size,parent,vt in res:
    ctor=0; objvt=0
    if vt:
        ni=u32(vt+4)
        ins=dis(ni,25)
        for l in ins:
            p=l.split()
            if p[1]=='call' and p[2].startswith('0x') and 'e67c50' not in l: ctor=int(p[2],16)
        if ctor:
            for l in dis(ctor,60,False):
                mm=re.search(r'mov dword ptr \[(e[a-z]{2})\], (0x1[45][0-9a-f]{5})$',l)
                if mm: objvt=int(mm.group(2),16); break
    out.append(dict(name=s,dti=hex(dti),size=hex(size),parent=dmap.get(parent,hex(parent)),dtivt=hex(vt),ctor=hex(ctor),vtable=hex(objvt)))
json.dump(out,open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'dti_all.json'),'w'),indent=0)
print(len(out))
