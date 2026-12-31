import struct,sys,re
d=open(sys.argv[1],'rb').read()
def blob(s):
    i=s+4
    while i<len(d):
        t=struct.unpack_from('<I',d,i)[0]
        if t==0xFFFF: return d[s:i+4]
        op=t&0xffff
        if op==0xFFFE: i+=4+4*((t>>16)&0x7fff); continue
        i+=4+4*((t>>24)&0xf)
    return None
def find(name,kind=b'\x00\x03\xff\xff\xfe\xff'):
    res=[]
    for m in re.finditer(name,d):
        s=d.rfind(kind,0,m.start())
        if s>=0 and m.start()-s<4000: res.append(s)
    return sorted(set(res))
if __name__=='__main__':
    ss=find(sys.argv[2].encode())
    bl=[(s,blob(s)) for s in ss]
    bl=[(s,b) for s,b in bl if b]
    print(len(bl))
    bl.sort(key=lambda x:len(x[1]))
    for k in sys.argv[3:]:
        s,b=bl[int(k)]; open(f'out_{k}.bin','wb').write(b); print(k,s,len(b))
