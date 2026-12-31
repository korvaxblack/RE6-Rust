import os
from re6dis import *
import sys,re,json,bisect
text=[s for s in pe.sections if s.Name.startswith(b'.text')][0]
t0=base+text.VirtualAddress; tb=rd(t0,text.Misc_VirtualSize)
full=img if 'img' in globals() else None
d=json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'dti_all.json')))
pat=sys.argv[1].encode()
# find all string occurrences in rdata
data=b''.join([])
for s in pe.sections:
    if s.Name.startswith(b'.rdata') or s.Name.startswith(b'.data'):
        sb=rd(base+s.VirtualAddress,s.Misc_VirtualSize)
        for m in re.finditer(re.escape(pat),sb):
            # back to string start
            st=m.start()
            while st>0 and sb[st-1]!=0: st-=1
            va=base+s.VirtualAddress+st
            en=sb.index(0,st); name=sb[st:en].decode('latin1')
            p=struct.pack('<I',va); refs=[]
            i=tb.find(p)
            while i>=0: refs.append(hex(t0+i)); i=tb.find(p,i+1)
            # data refs (pointer tables)
            drefs=[]
            for s2 in pe.sections:
                if s2.Name.startswith(b'.rdata') or s2.Name.startswith(b'.data'):
                    b2=rd(base+s2.VirtualAddress,s2.Misc_VirtualSize); j=b2.find(p)
                    while j>=0: drefs.append(hex(base+s2.VirtualAddress+j)); j=b2.find(p,j+1)
            print(hex(va),name,'code',refs[:6],'data',drefs[:6])
