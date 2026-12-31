import os
from re6dis import *
import sys,json
sp={int(k,16):v for k,v in json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)),'spawners.json'))).items()}
def summ(f,maxn=3000):
    ins=dis(f,maxn,False); out=[];prev=[]
    for l in ins:
        if ' int3' in l: break
        if 'call' in l:
            t=l.split()[-1]
            try: tv=int(t,16)
            except: tv=None
            p=[x.split()[-1] for x in prev[-3:] if ' push ' in x]
            nm=sp.get(tv,t) if tv else t
            out.append(f"{l.split()[0][-5:]}:{nm}"+('('+','.join(p)+')' if p else ''))
        prev.append(l)
    return out
for a in sys.argv[1:]: print(a,' '.join(summ(int(a,16))));print()
