# Sweep 27: targeted, unbuffered audit of .fsm/.sce/.lot XFS for mAttr bit 0x40000.
# Usage: python3 -u scripts/sweep-27_attr_scan.py <dir-or-.arc>... [HASHES=dti_names.pkl]  (tail -f the redirected log)
import os,sys,struct,zlib,collections
TYPES={0x66B45610:'.fsm',0x65B275E5:'.sce',0x15302EF4:'.lot'}
def cstr(d,o):
    e=d.index(b'\0',o); return d[o:e].decode('latin1')
class P:
    def __init__(s,d):
        s.d=d; n=struct.unpack_from('<I',d,0x10)[0]; s.data=0x18+struct.unpack_from('<I',d,0x14)[0]
        s.defs=[]
        for i in range(n):
            b=0x18+struct.unpack_from('<I',d,0x18+4*i)[0]
            h,pc=struct.unpack_from('<II',d,b)
            props=[]
            for k in range(pc):
                p=b+8+k*24; no,ty,at,sz=struct.unpack_from('<IBBH',d,p)
                props.append((cstr(d,0x18+no),ty,at,sz))
            s.defs.append((h,props))
        s.p=s.data
    def obj(s,cb,path):
        d=s.d; tag,oid=struct.unpack_from('<HH',d,s.p); s.p+=4
        if not tag&1: return
        h,props=s.defs[tag>>1]; size=struct.unpack_from('<I',d,s.p)[0]; end=s.p+size; s.p+=4
        vals={}
        for name,ty,at,sz in props:
            c=struct.unpack_from('<I',d,s.p)[0]; s.p+=4; vs=[]
            for _ in range(c):
                if ty in(1,2): s.obj(cb,path); vs.append('obj')
                elif ty in(3,4,8): vs.append(d[s.p]); s.p+=1
                elif ty in(5,9): vs.append(struct.unpack_from('<H',d,s.p)[0]); s.p+=2
                elif ty in(6,0xa): vs.append(struct.unpack_from('<I',d,s.p)[0]); s.p+=4
                elif ty==0xc: vs.append(struct.unpack_from('<f',d,s.p)[0]); s.p+=4
                elif ty in(7,0xb,0xd): vs.append(struct.unpack_from('<Q',d,s.p)[0]); s.p+=8
                elif ty in(0xe,0xf,0x20): e=d.index(b'\0',s.p); vs.append(d[s.p:e].decode('latin1')); s.p=e+1
                else: vs.append(d[s.p:s.p+sz]); s.p+=sz
            vals[name]=vs
        assert s.p==end,(hex(h),s.p,end)
        cb(h,props,vals,path)

import os,sys,struct,zlib,collections,traceback,time
ROOTS=sys.argv[1:]
MOT={0x4f997dad,0x76de7b2b,0x11e60bb3,0x78f40e32}
hist=collections.defaultdict(collections.Counter); hits=[]; errs=[]; nf=0; na=0; t0=time.time()
def cb(h,props,vals,path):
    for v in vals.get('mAttr',[]):
        hist[hex(h)][v]+=1
        if v&0x40000: hits.append((path,hex(h),v)); print('HIT',path,hex(h),hex(v),flush=True)
for root in ROOTS:
  arcs=[root] if root.endswith('.arc') else sorted(os.path.join(dp,f) for dp,_,fs in os.walk(root) for f in fs if f.endswith('.arc'))
  for fp in arcs:
    na+=1
    try: data=open(fp,'rb').read()
    except OSError as e: errs.append((fp,repr(e))); continue
    if data[:4]!=b'ARC\0': continue
    cnt=struct.unpack_from('<H',data,6)[0]
    for i in range(cnt):
        b=8+i*80; name=data[b:b+64].split(b'\0')[0].decode('latin1')
        th,cs,fl,off=struct.unpack_from('<IIII',data,b+64)
        if th not in TYPES: continue
        path=f'{fp}:{name}{TYPES[th]}'
        try:
            blob=data[off:off+cs]
            if cs!=fl&0x1FFFFFFF: blob=zlib.decompress(blob)
            if blob[:4]!=b'XFS\0': continue
            nf+=1; P(blob).obj(cb,path)
        except Exception as e:
            tb=traceback.extract_tb(e.__traceback__)[-1]
            errs.append((path,f'{e!r} @line {tb.lineno}')); print('ERR',path,repr(e)[:100],'line',tb.lineno,flush=True)
    if na%100==0: print(f'.. {na} arcs, {nf} xfs, {len(hits)} hits, {len(errs)} errs, {time.time()-t0:.0f}s',flush=True)
import pickle
H=pickle.load(open(os.environ['HASHES'],'rb')) if 'HASHES' in os.environ else {}
print(f'DONE arcs {na} xfs {nf} errs {len(errs)} hits {len(hits)}',flush=True)
for k,c in hist.items(): print(k,H.get(int(k,16)),sorted(c.items()),flush=True)
