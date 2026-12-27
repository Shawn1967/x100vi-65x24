"""Replacement for the four icon lookup functions at 0x5e96f70 (20 instructions each)."""
import struct
import subprocess,re,tempfile
def code(base,pt):
    f=[[] for _ in range(4)]
    src=f"""
 mov w2,#0
 b look
look:
 mov x1,#-0x10000
 movk x1,#0x100,lsl #16
 add x1,x0,x1
 mov x0,#0x1149
 cmp x1,x0
 b.hi zero
 b.eq special
 sub x0,x1,#0xcf0
 cmp x0,#6
 b.lo mine
 b more
zero:
 mov x0,#0
 ret
 .fill 5
f1:
 mov w2,#1
 b look
more:
 sub x0,x1,#0xe8e
 cmp x0,#3
 b.lo grp2
 sub x0,x1,#0xc6c
 cmp x0,#3
 b.lo grp3
 adrp x0,#0x68c000
 add x0,x0,#0xfb0
 add x1,x0,x1,lsl #4
 b load
grp2:
 add x0,x0,#6
 b mine
grp3:
 add x0,x0,#9
 b mine
 .fill 4
f2:
 mov w2,#2
 b look
special:
 adrp x1,#0xd01000
 add x1,x1,#0xbd8
 b load
mine:
 adrp x1,#{pt&~0xfff:#x}
 add x1,x1,#{pt&0xfff:#x}
 add x1,x1,x0,lsl #4
 b load
 .fill 11
f3:
 mov w2,#3
 b look
load:
 tbnz w2,#1,two
 tbnz w2,#0,one
 ldrh w0,[x1]
 ret
one:
 ldrh w0,[x1,#2]
 ret
two:
 tbnz w2,#0,three
 ldr w0,[x1,#4]
 ret
three:
 ldr x0,[x1,#8]
 ret
 .fill 7
"""
    # resolve labels ourselves so padding and sizes are explicit
    L={};ins=[]
    for l in src.split('\n'):
        l=l.strip()
        if not l: continue
        if l.endswith(':'): L[l[:-1]]=base+4*len(ins); continue
        if l.startswith('.fill'): ins+=['nop']*int(l.split()[1]); continue
        ins.append(l)
    assert len(ins)==80 and L['f1']==base+0x50 and L['f2']==base+0xa0 and L['f3']==base+0xf0,(len(ins),{k:hex(v-base) for k,v in L.items()})
    t=[]
    for i,l in enumerate(ins):
        pc=base+4*i; t+=[k+':' for k,v in L.items() if v==pc]
        m=re.match(r'adrp (x\d+),#(0x[0-9a-f]+)$',l)
        t.append(f'adrp {m[1]}, #{(int(m[2],16)&~0xfff)-(pc&~0xfff)}' if m else l)
    with tempfile.TemporaryDirectory() as d:
        subprocess.run(['llvm-mc','-triple=aarch64','-filetype=obj','-o',d+'/lk.o'],input='\n'.join(t)+'\n',text=True,check=True)
        subprocess.run(['llvm-objcopy','-O','binary','-j','.text',d+'/lk.o',d+'/lk.bin'],check=True)
        b=open(d+'/lk.bin','rb').read(); assert len(b)==320
    out=list(struct.unpack('<80I',b))
    return out
