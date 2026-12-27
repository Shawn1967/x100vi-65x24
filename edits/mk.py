"""Word edits that switch on 65:24 in X100VI 1.31 (stock RAM image in, edits out).
usage: mk.py OUT [L-height M-height S-height]
Writes OUT.json (every word, old and new), OUT.toml (the same as emulator patches), OUT-menu.bin and OUT-icons.bin.
These files hold parts of Fuji's firmware, so don't share them."""
import sys,json,struct
import stock; D=stock.IMAGE
# Options: --sleep leaves AUTO POWER OFF working; --performance=normal|economy|boost starts in that PERFORMANCE mode.
OPT=[a for a in sys.argv[1:] if a.startswith('--')]; sys.argv=[a for a in sys.argv if a not in OPT]
SLEEP='--sleep' in OPT; PERF=next(({'normal':0,'economy':1,'boost':2}[a[14:]] for a in OPT if a.startswith('--performance=')),None)
assert len(OPT)==SLEEP+(PERF is not None),OPT
out=sys.argv[1]; H=[int(x) for x in sys.argv[2:5]] or [2856,2024,1440]
E={}
def put(a,new,why,old=None):
    assert a%4==0 and a not in E,hex(a)
    cur=struct.unpack_from('<I',D,a)[0]
    if old is not None: assert cur==old&0xffffffff,(hex(a),hex(cur),why)
    if cur!=new&0xffffffff: E[a]=(cur,new&0xffffffff,why)
def many(a,news,why,old=0):
    for k,n in enumerate(news): put(a+4*k,n,why,old)
S={0:(7728,H[0]),1:(5472,H[1]),2:(3888,H[2])}
# 1. availability of aspect 4: copy 1:1's row
A=0x170bfd8; r=struct.unpack_from('<10i',D,A+0x78); assert r[0]==3
assert struct.unpack_from('<i',D,A+0xa0)[0]==4; many(A+0xa4,r[1:],'allow 65:24')
# 2. IMAGE SIZE rows
for s,a in ((0,0x19b3744),(1,0x19b37b4),(2,0x19b36d4)):
    assert struct.unpack_from('<5i',D,a)==(7*s+4,s,4,0,0); many(a+12,S[s],'image size')
# 3. recording sizes
n=0
for i in range(169):
    a=0x1b799a8+20*i; r=struct.unpack_from('<4I2H',D,a)
    if r[2]==4 and r[0] in S and not r[4]: put(a+16,S[r[0]][0]|S[r[0]][1]<<16,'recording size',0); n+=1
assert n==18
# 3b. width and height by [size][aspect] used by the develop step
for k in S: put(0x1b7ec88+44*k+16,S[k][0],'develop width',0); put(0x1b7f1e0+44*k+16,S[k][1],'develop height',0)
# 3c. JPEG encoder size list. Rows 46.. : the scan stops at the first zero width, so rows 48-53 (sizes this camera
#     lacks, codes 22-24) are never reached; move the stop row down and use those codes with the 16:9 quality values.
def f32(a,vals,why): 
    for k,v in enumerate(vals): put(a+4*k,v,why)
for k,code in ((0,22),(1,23),(2,24)): f32(0x635d668+12*(46+k),(S[k][0]|S[k][1]<<16,1,code),'encoder size')
f32(0x635d668+12*49,(0,4,54),'encoder size stop')
for base,p in ((80,60),(100,80)):
    for i in range(6):
        a=0x635d900+16*(base+i); r=struct.unpack_from('<4I',D,a); assert r[3]==p+i and r[2]==22+i//2,r
        put(a+12,(24 if base==80 else 30)+i,'encoder quality value')
# 3d. largest-file sizes used to reserve memory ({size, quality, aspect, bytes, bytes}); 16:9's are safe upper limits
n=0
B=0x1b7af40; T={}
for i in range(84):
    r=struct.unpack_from('<5I',D,B+20*i); T[r[:3]]=(B+20*i,r[3:])
for sz in S:
    for q in (0,1): 
        a,z=T[(sz,q,4)]; assert z==(0,0); many(a+12,T[(sz,q,2)][1],'file size limit'); n+=1
assert n==6
# 4. preview sizes and layouts
many(0x1b7b618,(1920,712),'playback preview size')
many(0x1b7a8e0,(0,122,640,236),'640 layout')
for a,box in ((0x3600b50,(0,134,900,332)),(0x3600c00,(0,244,1280,472)),(0x3600cb0,(100,280,1080,400))): many(a,box,'live view box')
for a,(x,y,w,h) in ((0x4062720,(0,134,900,332)),(0x4062870,(0,244,1280,472))): many(a,(x,y,x,y,w,h),'live view box 2')
def half(a,v,why):
    for k in range(0,len(v),2): put(a+2*k,v[k]|v[k+1]<<16,why)
def rows(base,src,new):   # 32-byte layout rows; start = 12 halfwords before the w,h pair of the dump
    a=base+32*4; assert struct.unpack_from('<2H',D,a+16)==(0,0),hex(a); half(a,new,'stream layout')
# 6. 65:24 badges: point icon entries that nothing in the firmware refers to (HS 80/150/250, 7.0, SHORT, 1-15 s) at new art in the gap.
import badge
TAB=0xdc8000; PT=TAB; TAB0=TAB; TAB+=0xc0; PRIV={}; FREE=[0xe8e,0xe8f,0xe90,0xcf0,0xcf1,0xcf2,0xcf3,0xcf4,0xcf5]; art=b''; swap={}
for st in badge.STY:
    for z in 'LMS':
        b_,(w_,h_)=badge.build(st,z); k=FREE[len(swap)]; swap[0xff000000|badge.STY[st][z][1]]=0xff000000|k
        a_=0x68cfb0+16*k; assert struct.unpack_from('<I',D,a_+4)[0]==1
        PRIV[k]=struct.pack('<2HIQ',w_,h_,1,TAB+len(art)); art+=b_
WIDE={}      # three more for the menu list: pixel shift icons (this camera has no pixel shift)
for z,k,t in (('L',0xc6c,0x3df),('M',0xc6d,0x3e2),('S',0xc6e,0x3e5)):
    b_,(w_,h_)=badge.wide(z); a_=0x68cfb0+16*k; cw=struct.unpack_from('<I',D,a_+4)[0]; assert cw==1
    PRIV[k]=struct.pack('<2HIQ',w_,h_,1,TAB+len(art)); art+=b_; WIDE[t]=0xff000000|k
ORDER=[0xcf0,0xcf1,0xcf2,0xcf3,0xcf4,0xcf5,0xe8e,0xe8f,0xe90,0xc6c,0xc6d,0xc6e]; assert sorted(ORDER)==sorted(PRIV)
icons_blob=b''.join(PRIV[k] for k in ORDER)+art; TAB=TAB0
# 6b. The camera reloads the stock icon table (section 3) from its own memory at start, so keep our 12 entries in the gap
#     and answer for them in the four icon lookup functions (width, height, count, address). Only x0-x2 are used, as in the originals.
from lookup import code
LK=0x5e96f70
for i_,w_ in enumerate(code(LK,PT)):
    if struct.unpack_from('<I',D,LK+4*i_)[0]!=w_: put(LK+4*i_,w_,'icon lookup')
# 7. the "7728x 2856( 22M)" line under the menu: a switch in code. The branch for a size this camera lacks (24 MP) is never taken; use its space.
def asm(a,words,why): 
    for k,n_ in enumerate(words): put(a+4*k,n_,why)
def br(a,t): return 0x14000000|((t-a)//4&0x3ffffff)
def bcond(a,t,c): return 0x54000000|((t-a)//4&0x7ffff)<<5|c
END=0x5ad9258; DO=0x5ad919c
assert struct.unpack_from('<I',D,0x5ad9134)[0]==bcond(0x5ad9134,END,1); put(0x5ad9134,br(0x5ad9134,END),'size line')
for sz,src,a in ((0,0x5ad9178,0x5ad9138),(1,0x5ad9120,0x5ad914c),(2,0x5ad9298,0x5ad92c0)):
    assert struct.unpack_from('<I',D,src)[0]==bcond(src,END,1); put(src,bcond(src,a,1),'size line')
    asm(a,(0x7100101f,bcond(a+4,END,1),0x52800000|S[sz][1]<<5|21,0x52800000|S[sz][0]<<5|19,br(a+16,DO)),'size line')
# 8. RAW tags. Lightroom ignores the 65:24 ratio tag on this model but follows the image area, so give the area too:
#    first row 21+1146 (same colour pattern phase as the stock 21) and 2856 rows. The unused 7:6 case makes the room.
def strh(off): return 0x79000000|(off//2)<<10|20<<5
def movw(n_): return 0x52800000|n_<<5
C=0x306cc64
assert struct.unpack_from('<2I',D,C)==(0x7100181f,bcond(C+4,0x306cc80,1)) and struct.unpack_from('<I',D,0x306cc88)[0]==movw(24)
asm(C,(0x7100101f,bcond(C+4,0x306cc58,1),movw(24),0x72a00000|65<<5,0xb9000000|(0x14//4)<<10|20<<5,
   movw(21+1146),strh(4),movw(S[0][1]),strh(8),strh(0xe),strh(0x10),br(C+44,0x306cbe4),0xd503201f,0xd503201f,0xd503201f),'RAW image area')
# 9. optical finder frame. Every corner calculation goes through 0x2f9e3d8; when the ratio is 65:24, scale the height there.
#    The helper sits in the free words of the icon lookup rewrite (0x5e97034, 11 words).
H=0x5e97034; assert all(E[H+4*i][1]==0xd503201f for i in range(11))
def adrp(rd,pc,t): v=((t>>12)-(pc>>12))&0x1fffff; return 0x90000000|(v&3)<<29|(v>>2)<<5|rd
hw=(0x1e20404e,adrp(0,H+4,0x43c3000),0xf9400000|(0x870//8)<<10,0xb9400000|(0x11c//4)<<10,0x7100101f,bcond(H+20,H+36,1),0x52a00000|0x3f0e<<5,0x1e270000,0x1e2009ce,0xd65f03c0)
for i_,w_ in enumerate(hw): E[H+4*i_]=(E[H+4*i_][0],w_,'finder height')
assert struct.unpack_from('<I',D,0x2f9e400)[0]==0x1e20404e; put(0x2f9e400,0x94000000|((H-0x2f9e400)//4&0x3ffffff),'finder height')
# 10. optical finder with the wide adapter: the frame is wider than the finder, so the camera draws four corner marks at the screen edge.
#     For 65:24 move the marks to the frame's top and bottom (already computed: [sp+0x12c], [sp+0x13c]). Same calls, same order otherwise.
R=0x5e96fac; assert all(E[R+4*i][1]==0xd503201f for i in range(5))
for i_,w_ in enumerate((adrp(3,R,0x43c3000),0xf9400000|(0x870//8)<<10|3<<5|3,0xb9400000|(0x11c//4)<<10|3<<5|3,0x7100107f,0xd65f03c0)): E[R+4*i_]=(E[R+4*i_][0],w_,'wide marks')
MB=0x5ace1e8; ME=0x5ace298; mw=[]
def bl(t): mw.append(0x94000000|((t-(MB+4*len(mw)))//4&0x3ffffff))
def mov(d,s_): mw.append(0x2a0003e0|s_<<16|d)      # 32-bit
def movx(d,s_): mw.append(0xaa0003e0|s_<<16|d)
def addx(d,n_,i): mw.append(0x91000000|i<<10|n_<<5|d)
def subw(d,n_,m): mw.append(0x4b000000|m<<16|n_<<5|d)
def sxtb(d): mw.append(0x13001c00|d<<5|d)
WID,HEI,IW,IH,DRAW=0x5e90250,0x5e90278,0x5a7ed0c,0x5a7ed20,0x5a802b8
bl(WID); mov(19,0)
bl(HEI); bl(R)                                       # flags: ratio == 4
mw.append(0xb9400000|(0x12c//4)<<10|31<<5|22)        # ldr w22,[sp,#0x12c]
mw.append(0x1a800000|31<<16|0<<12|22<<5|22)          # csel w22,w22,wzr,eq
mw.append(0x0a200000|2<<22|22<<16|31<<10|22<<5|22)   # bic w22,w22,w22,asr #31
mw.append(0xb9400000|(0x13c//4)<<10|31<<5|1)         # ldr w1,[sp,#0x13c]
mw.append(0x7a400000|0<<16|0<<12|1<<5|0)             # ccmp w1,w0,#0,eq
mw.append(0x1a800000|0<<16|0xb<<12|1<<5|23)          # csel w23,w1,w0,lt
mw+=[0x52800000|0xe4e<<5|20,0xf2a00000|0xff00<<5|20] # x20 = 0xff000e4e
addx(2,20,2); mov(1,22); mw.append(0x52800000); bl(DRAW)
addx(0,20,3); bl(IW); sxtb(0); subw(0,19,0); addx(2,20,3); mov(1,22); bl(DRAW)
movx(0,20); bl(IH); sxtb(0); subw(1,23,0); movx(2,20); mw.append(0x52800020); bl(DRAW)
addx(21,20,1); movx(0,21); bl(IW); sxtb(0); subw(24,19,0); movx(0,21); bl(IH); sxtb(0); subw(1,23,0); mov(0,24); movx(2,21); bl(DRAW)
print('marks words',len(mw),'of',(ME-MB)//4); assert len(mw)<=(ME-MB)//4
mw+=[0xd503201f]*((ME-MB)//4-len(mw))
for i_,w_ in enumerate(mw): 
    a_=MB+4*i_
    if struct.unpack_from('<I',D,a_)[0]!=w_: put(a_,w_,'wide marks')
# 11. lines between the marks (65:24 with the wide adapter only). Room: this function repeats one 10-word call three times
#     (0x5ace2c0, 0x5ace334, 0x5ace35c are the same); send all three to the first and use the space.
import os
LX,LY1,LY2,LD,LT=[int(v) for v in os.environ.get('LINE','28,3,5,2,2').split(',')]
def words(a,n_): return list(struct.unpack_from(f'<{n_}I',D,a))
def same(a,b,n_):
    x,y=words(a,n_),words(b,n_)
    for i,(p_,q_) in enumerate(zip(x,y)):
        if p_==q_: continue
        ta,tb=[z+4*i+4*((v&0x3ffffff)-((v&0x2000000)<<1)) for z,v in((a,p_),(b,q_))]
        assert p_>>26==q_>>26 and p_>>26 in(5,37) and ta==tb,(hex(a+4*i),hex(p_),hex(q_))
assert words(0x5ace31c,1)
same(0x5ace2c0,0x5ace334,10); same(0x5ace2c0,0x5ace35c,10)
assert words(0x5ace310,1)[0]==bcond(0x5ace310,0x5ace35c,0) and words(0x5ace330,1)[0]&0xff00001f==0x35000000
put(0x5ace310,bcond(0x5ace310,0x5ace2c0,0),'wide lines'); put(0x5ace334,br(0x5ace334,0x5ace2c0),'wide lines')
same(0x5ace388,0x5ace3b0,10); assert words(0x5ace0bc,1)[0]==bcond(0x5ace0bc,0x5ace3b0,1); put(0x5ace0bc,bcond(0x5ace0bc,0x5ace388,1),'wide lines')
LN=0x5ace338; SP=[LN+4*i for i in range(19)]+[0x5ace3b0+4*i for i in range(10)]   # two freed stretches; word 18 jumps to the second
ln=[]
def emit(f): 
    if len(ln)==18: ln.append(br(SP[18],SP[19]))
    ln.append(f(SP[len(ln)]) if callable(f) else f)
COL=0x5ed6000+3*8                                             # the marks' own colour
emit(lambda a:adrp(24,a,COL)); emit(0x91000000|(COL&0xfff)<<10|24<<5|24); emit(0x52800000|0x11<<5|8); emit(0x390003e8)   # strb w8,[sp]
for y in (0x11000000|LY1<<10|22<<5|2, 0x51000000|LY2<<10|23<<5|2):   # w2: just inside the frame's top, then bottom
    for f in (0x52800000|1<<5, 0x52800000|LX<<5|1, y, 0x51000000|LX<<10|19<<5|3, 0x11000000|LD<<10|2<<5|4, 0x52800000|LT<<5|5, 0xaa1803e6, 0x12800007): emit(f)
    emit(lambda a:0x94000000|((0x5a7e75c-a)//4&0x3ffffff))
emit(lambda a:br(a,ME))
for i_,a_ in enumerate(SP): put(a_,ln[i_] if i_<len(ln) else 0xd503201f,'wide lines')
c_=ME-4; assert E[c_][1]==0xd503201f; E[c_]=(E[c_][0],0x35000000|((LN-c_)//4&0x7ffff)<<5|22,'wide lines')   # cbnz w22: 65:24 moved the marks
# 12. never leave 65:24 in the camera's saved settings: stock firmware loads it but cannot take a photo with it (0x0 JPEG).
#     Two routines copy the settings to the buffers that are written to flash (0x156f558 current, 0x1572590 C1-C7). After each copy,
#     replace shape 4 in that buffer by the shape flash already holds (the routines keep a copy of it to compare with), or by 16:9 when
#     that is 65:24 too or not a shape. The settings in use keep 65:24. Code goes in 0x14ae0cc, which nothing calls.
KS=0x14ae0cc; ks=[]
def kb(t): ks.append(0x94000000|((t-(KS+4*len(ks)))//4&0x3ffffff))
def kadr(r_,t): ks.append(adrp(r_,KS+4*len(ks),t)); ks.append(0x91000000|(t&0xfff)<<10|r_<<5|r_)
MEMCPY=0x159e6c0; SHM=0x222fcd4+(0x278d768-0x278d198)-8; SHC=0x224fcdc+0xb5; OLDM=SHM+0x10000; OLDC=SHC+0x2000
STP,LDP,RET=0xa9bf7bfd,0xa8c17bfd,0xd65f03c0
PF=0x589-0x5d0      # the PERFORMANCE byte, counted from the shape byte in the same settings
def near(op,rt,rn): return op|(PF&0x1ff)<<12|rn<<5|rt
def keep(adr,old_,n_):
    ks.append(STP); kb(MEMCPY); kadr(3,adr); kadr(5,old_)
    if n_==1 and PERF is not None:              # a chosen PERFORMANCE mode is not saved: put back what flash holds
        ks.append(near(0x38400000,1,5)); ks.append(near(0x38000000,1,3))    # ldurb w1,[x5,#PF]; sturb w1,[x3,#PF]
    ks.append(movw(n_)|4); ks.append(movw(2)|6); L_=len(ks)
    ks.append(0x39400061)                       # ldrb w1,[x3]
    ks.append(0x7100103f)                       # cmp w1,#4
    ks.append(0x54000001|7<<5)                  # b.ne +7
    ks.append(0x394000a2)                       # ldrb w2,[x5]
    ks.append(0x7100105f)                       # cmp w2,#4
    ks.append(0x1a861042)                       # csel w2,w2,w6,ne
    ks.append(0x7100185f)                       # cmp w2,#6
    ks.append(0x1a869042)                       # csel w2,w2,w6,ls
    ks.append(0x39000062)                       # strb w2,[x3]
    ks.append(0x91100063)                       # add x3,x3,#0x400
    ks.append(0x911000a5)                       # add x5,x5,#0x400
    ks.append(0x71000484)                       # subs w4,w4,#1
    ks.append(0x54000001|((L_-len(ks))&0x7ffff)<<5)   # b.ne loop
    ks.append(LDP); ks.append(RET)
K1=KS; keep(SHM,OLDM,1); K2=KS+4*len(ks); keep(SHC,OLDC,7)
# 13. always start in 65:24: after the saved settings are loaded (0x15721c8 is the last copy on every path), set the current shape to 4.
K3=KS+4*len(ks); CUR=0x26a2e70+(0x278d768-0x278d198)
ks.append(STP); kb(MEMCPY); kadr(3,CUR); ks.append(movw(4)|1); ks.append(0x39000061)
if PERF is not None: ks.append(movw(PERF)|1); ks.append(near(0x38000000,1,3))   # sturb w1,[x3,#PF]
ks.append(LDP); ks.append(RET)
for site,k_ in((0x156f58c,K1),(0x15725ac,K2),(0x15721c8,K3)):
    o_=0x94000000|((MEMCPY-site)//4&0x3ffffff); put(site,0x94000000|((k_-site)//4&0x3ffffff),'keep 65:24 out of saved settings / start in 65:24',o_)
for i_,w_ in enumerate(ks): put(KS+4*i_,w_,'keep 65:24 out of saved settings / start in 65:24')
assert len(ks)<=117
# 14. never sleep: a wake-up starts the internal firmware. The routine that starts the AUTO POWER OFF timer sees OFF (5); the setting stays.
if not SLEEP: put(0x2da8448,movw(5),'no auto power off',0x94000000|((0x11f36e8-0x2da8448)//4&0x3ffffff))
# 15. in-camera RAW conversion: this step turns the chosen ratio (0 4:3, 1 3:2, 2 16:9, 4 1:1, 5 5:4, 7 65:24) into the shape number and
#     treats 65:24 as unknown, which gives 3:2. Store 5 as 5 and 7 as 4; the 4:3 case (0) shares the store.
RC=0x63bb400
assert struct.unpack_from('<8I',D,RC-4)==(0x7100141f,bcond(RC,0x63bb460,1),adrp(0,RC+4,0x5a58000),movw(5)|1,0xb9000000|(0xfd4//4)<<10|1,br(RC+16,0x63bb41c),adrp(0,RC+20,0x5a58000),0xb9000000|(0xfd4//4)<<10|31)
for i_,w_ in enumerate((bcond(RC,RC+20,0),0x7100001f|7<<10,bcond(RC+8,0x63bb460,1),movw(4),0xd503201f,adrp(1,RC+20,0x5a58000),0xb9000000|(0xfd4//4)<<10|1<<5)): put(RC+4*i_,w_,'RAW conversion ratio')
RAWDEV={0x7f8:0xff000e8e,0x978:0xff000e8f,0x7fd:0xff000e90}
def label(L,c):
    q=[swap.get(x,x) for x in struct.unpack('<12Q',L)]
    if q[2] in (0x3df,0x3e2,0x3e5): q[2]=WIDE[q[2]]
    if q[1] in RAWDEV: q[1]=RAWDEV[q[1]]      # RAW conversion list: text labels, use the menu badges
    return struct.pack('<12Q',*q)
if __name__=='__main__':
    # x,y pad then full box, picture box, second size, pitch (copied from 16:9 with 65:24 numbers)
    many(0x1ba2a48,(900,600,900,600,0,0,134,134,0,0,900,332,0,134),'framing 900',None)
    many(0x1ba2c78,(1280,960,1280,852,0,54,190,190,0,0,1280,472,0,244),'framing 1280',None)
    for t in (0x3600d1c,0x3600dfc,0x3600edc):
        s=list(struct.unpack_from('<16H',D,t+64)); print(hex(t),'16:9 row',s)
        v=s[:]; W=s[8]; h={900:332,1280:472}[W]; full={900:600,1280:960}[W]; v[9]=h; v[7]=(full-h)//2
        rows(t,None,v); print('   new',v)
    # 5. menu lists. Each list is {value,0,0,0} rows plus a separate label table (0x60 bytes per row, +0x20/+0x28 of the list struct).
    gap=0xdbe000; pos=gap; blob=b''
    for b,e,ptrs in ((0x18d5be8,0x18d5d38,(0x18d6538,)),(0x18f73d0,0x18f74d0,(0x18f7af0,)),(0x190e4d8,0x190e628,(0x190ee28,)),(0x1961898,0x19619e8,(0x19621e8,0x1962220))):
        n=(e-b)//16-1; new=[]; lab=[]
        assert struct.unpack_from('<i',D,b+16*n)[0]==0x7ffffffe and D[e+96*n:e+96*n+96]==b'\xff'*96
        for i in range(n):
            it=D[b+16*i:b+16*i+16]; L=D[e+96*i:e+96*i+96]; new.append(it); lab.append(L); c=struct.unpack_from('<i',it)[0]
            if c in(2,9,16): new.append(struct.pack('<4i',c+2,0,0,0)); lab.append(label(L,c))
        assert len(new)==n+3
        r=b''.join(new)+D[b+16*n:b+16*n+16]; l=b''.join(lab)+b'\xff'*96
        nb=pos; nl=pos+len(r); blob+=r+l; pos+=len(r)+len(l)
        for p in ptrs:
            assert struct.unpack_from('<2Q',D,p)==(b,e); put(p,nb,'menu rows'); put(p+8,nl,'menu labels')
    assert len(blob)<TAB-gap and not any(D[gap:TAB+len(icons_blob)])
    open(out+'-icons.bin','wb').write(icons_blob); open(out+'-menu.bin','wb').write(blob)
    import hashlib
    json.dump({'words':[{'address':a,'old':o,'new':n} for a,(o,n,_) in sorted(E.items())]},open(out+'.json','w'),indent=1)
    t=''
    for a,(o,n,w) in sorted(E.items()): t+=f'[[patch]]\naddress={a:#x}\noriginal_hex="{struct.pack("<I",o).hex()}"\npatched_hex="{struct.pack("<I",n).hex()}"\nat_ms=0\nreason="{w}"\n'
    t+=f'[[patch]]\naddress={gap:#x}\noriginal_hex="{"00"*len(blob)}"\npatched_hex="{blob.hex()}"\nat_ms=0\nreason="menu lists"\n'
    t+=f'[[patch]]\naddress={TAB:#x}\noriginal_hex="{"00"*len(icons_blob)}"\npatched_hex="{icons_blob.hex()}"\nat_ms=0\nreason="icons"\n'
    open(out+'.toml','w').write(t); print('icons',len(icons_blob)); print(len(E),'words, blob',len(blob))
