import os
from re6dis import *
import json,re,sys
d=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'dti_all.json')))
iv=lambda x:int(x,16) if isinstance(x,str) else (x or 0)
dti={iv(c['dti']):c['name'] for c in d if c.get('dti')}
sec=[s for s in pe.sections if s.Name.startswith(b'.text')][0]
s0=sec.VirtualAddress; n=sec.Misc_VirtualSize
data=img[s0:s0+n]
# find E8 calls; collect target set
calls={}
for m in re.finditer(b'\xe8',data):
    i=m.start(); t=(base+s0+i+5+struct.unpack('<i',data[i+1:i+5])[0])&0xffffffff
    if base+s0<=t<base+s0+n: calls.setdefault(t,[]).append(base+s0+i)
# spawner: function whose first 30 insns mention exactly one DTI address
sp={}
for t in calls:
    if not (0x960000<=t<0xa40000): continue
    ins=dis(t,30)
    ds=set()
    for l in ins:
        for tok in re.findall(r'0x[0-9a-f]+',l):
            v=int(tok,16)
            if v in dti: ds.add(dti[v])
    if len(ds)==1 and len(ins)<32: sp[t]=ds.pop()
json.dump({hex(k):v for k,v in sp.items()},open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'spawners.json'),'w'),indent=0)
lo,hi=0xd24000,0xd30000
for t,nm in sorted(sp.items(),key=lambda x:x[1]):
    cs=[hex(c) for c in calls[t] if lo<=c<hi]
    if cs: print(nm,hex(t),cs)
if len(sys.argv)>1:
  for t,nm in sp.items():
    if re.search(sys.argv[1],nm): print(nm,hex(t),[hex(c) for c in calls[t]])
