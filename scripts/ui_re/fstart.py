from re6dis import *
import sys
def fstart(a):
    while True:
        b=rd(a-1,1)[0]; c=rd(a,1)[0]
        if b==0xcc and c!=0xcc: return a
        a-=1
for x in sys.argv[1:]:
    print(x, hex(fstart(int(x,16))))
