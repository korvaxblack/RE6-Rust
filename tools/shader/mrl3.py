import sys
import os; exec(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'mfx.py')).read())
def R(v):
    e=ID.get(v&0xfff); return e[1] if e else '?%x'%v
dd=open(sys.argv[1],'rb').read()
_,ver,mc,tc,sh,to,mo=struct.unpack_from('<4s6I',dd,0)
tex=[dd[to+i*76+12:to+i*76+76].split(b'\0')[0].decode().split('\\')[-1] for i in range(tc)]
want=[int(x) for x in sys.argv[2:]] if len(sys.argv)>2 else range(mc)
for i in want:
    h=struct.unpack_from('<15I',dd,mo+i*0x3c)
    po=h[13]; n=h[6]&0xff
    feats=[];texs=[];cbs=[]
    for k in range(n):
        a,b,c=struct.unpack_from('<3I',dd,po+k*12); t=a&0xff
        if t==0xc3: texs.append('%s=%s'%(R(c),tex[b-1] if b else '-'))
        elif t==0xc1: cbs.append((c&0xfff,b))
        elif t==0xc0 and (b&0xfff)!=(c&0xfff): feats.append('%s=%s'%(R(c),R(b)))
    print('mat',i,hex(h[1]),R(h[3]),R(h[4]),R(h[5]))
    print('  feats',' '.join(feats)); print('  tex',' '.join(texs))
    for cid,off in cbs:
        vals=[]
        for nm,fo,sz in members(cid):
            fl=struct.unpack_from('<%df'%sz,dd,po+off+fo*4)
            vals.append('%s=%s'%(nm,','.join('%g'%x for x in fl)))
        print('  ',R(cid),' '.join(vals))
