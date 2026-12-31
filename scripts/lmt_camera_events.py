import struct,sys,glob,os
def u16(d,o):return struct.unpack_from('<H',d,o)[0]
def u32(d,o):return struct.unpack_from('<I',d,o)[0]
def events(path,coll=2,bits=(0,1)):
    d=open(path,'rb').read(); n=u16(d,6); out={}
    for i in range(n):
        off=u32(d,8+i*4)
        if not off: continue
        fc=u32(d,off+8); ep=u32(d,off+0x34)
        if not ep or ep+4*0x48>len(d): continue
        c=ep+coll*0x48; remap=[u16(d,c+2*k) for k in range(32)]
        cnt=u32(d,c+0x40); ro=u32(d,c+0x44); runs=[]; f=0
        for r in range(cnt):
            b,dur=struct.unpack_from('<II',d,ro+8*r); runs.append((f,f+dur,b)); f+=dur
        hit=[(a,e,b) for a,e,b in runs if any(b>>k&1 for k in bits)]
        if hit or any(remap[k] for k in bits): out[i]=(fc,remap[:2],[(a,e,hex(b)) for a,e,b in hit])
    return out
if __name__=='__main__':
    for p in sorted(glob.glob(sys.argv[1])):
        for i,v in events(p).items(): print(os.path.basename(p),i,v)
