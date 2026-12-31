import sys, pefile, capstone, struct
pe=pefile.PE('/media/montel/Extreme SSD/Games/Resident Evil 6/BH6.exe', fast_load=True)
base=pe.OPTIONAL_HEADER.ImageBase
img=pe.get_memory_mapped_image()
def rd(va,n): return img[va-base:va-base+n]
def u32(va): return struct.unpack('<I',rd(va,4))[0]
md=capstone.Cs(capstone.CS_ARCH_X86,capstone.CS_MODE_32)
def dis(va,n=40,stop_ret=True):
    out=[]
    for i in md.disasm(rd(va,n*8),va):
        out.append(f"{i.address:08x} {i.mnemonic} {i.op_str}")
        if len(out)>=n or (stop_ret and i.mnemonic=='ret'): break
    return out
if __name__=='__main__':
    cmd=sys.argv[1]
    if cmd=='d': print('\n'.join(dis(int(sys.argv[2],16),int(sys.argv[3]) if len(sys.argv)>3 else 40)))
    if cmd=='w': va=int(sys.argv[2],16); print(' '.join(f"{u32(va+4*k):08x}" for k in range(int(sys.argv[3]))))
    if cmd=='s': va=int(sys.argv[2],16); print(rd(va,80).split(b'\0')[0])
