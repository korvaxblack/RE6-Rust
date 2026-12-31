import struct,zlib,os
d=open(os.environ.get("RE6_MFX",os.path.join(os.path.dirname(os.path.abspath(__file__)),"../../../nativePC/system/app_shader/AppShaderPackage.mfx")),"rb").read()
cnt=struct.unpack_from('<I',d,12)[0]; st=struct.unpack_from('<I',d,16)[0]
offs=struct.unpack_from('<%dI'%cnt,d,24)
def s(o):
    try:
        e=d.index(b"\0",st+o); return d[st+o:e].decode("latin1")
    except Exception: return "<bad>"
E=[]
for i,o in enumerate(offs):
    nm=s(struct.unpack_from('<I',d,o)[0]); w2,w3=struct.unpack_from('<II',d,o+8)
    idx=(w3>>16)&0xfff; h=struct.unpack_from('<I',d,o+16)[0]
    E.append((i,nm,w2,w3,idx,h,o))
ID={}
for e in E: ID[e[4]]=e
def members(k):
    e=ID[k]; o=e[6]; nxt=offs[e[0]+1]
    w=struct.unpack_from('<%dI'%((nxt-o)//4),d,o)
    out=[];i=10
    while i+7<=len(w):
        m=w[i:i+7]; nm=s(m[0])
        if nm=='<bad>' or not nm.isidentifier(): break
        if nm[0] in 'fb' and nm[1:2].isupper():
            rows=(m[2]>>8)&0xf; cols=(m[2]>>4)&0xf
            out.append((nm,(m[4]>>8)&0xffff,rows*cols))
        i+=7
    return out
