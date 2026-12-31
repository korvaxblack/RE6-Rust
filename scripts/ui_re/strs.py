from re6dis import *
import sys,re
def fend(a):
    b=a+1
    while not (rd(b,1)[0]==0xcc and rd(b-1,1)[0] in (0xc3,0xc2,0xcc,0xe9)) : b+=1
    return b
def cstr(va):
    try:
        s=rd(va,80); s=s[:s.index(0)]
        if len(s)>=4 and all(32<=c<127 for c in s): return s.decode()
    except Exception: pass
for x in sys.argv[1:]:
    a=int(x,16); e=fend(a); code=rd(a,e-a); out=[]
    for i in range(len(code)-4):
        v=struct.unpack_from('<I',code,i)[0]
        if 0x1400000<=v<0x1900000:
            s=cstr(v)
            if s and s not in out: out.append(s)
    print(x,hex(e-a),out)
