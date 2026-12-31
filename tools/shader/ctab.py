import struct,sys
b=open(sys.argv[1],'rb').read()
assert b[8:12]==b'CTAB'
c=b[12:]
sz,creator,ver,n,off=struct.unpack_from('<5I',c,0)
def s(o): return c[o:c.index(b'\0',o)].decode()
for i in range(n):
    name,rs,ri,rc,_,ti,dv=struct.unpack_from('<IHHHHII',c,off+i*20)
    print(['b','i','c','s'][rs]+str(ri), rc, s(name))
