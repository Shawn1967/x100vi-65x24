"""Draw 65:24 badges from the camera's own 5:4, 3:2 and 16:9 badges."""
import icons,struct; X=icons.X; D=icons.D
# style: badge ids {L,M,S} x {32,169,54}, text area
STY={'menu':{'L':(0xc01,0xc02,0xc05),'M':(0xbfc,0xbfd,0xc00),'S':(0xc06,0xc07,0xc0a)},
     'quick':{'L':(0xa91,0xa92,0xa95),'M':(0xa8c,0xa8d,0xa90),'S':(0xa96,0xa97,0xa9a)},
     'direct':{'L':(0x9ac,0x9ad,0x9b0),'M':(0x9a7,0x9a8,0x9ab),'S':(0x9b1,0x9b2,0x9b5)}}
def paths(i):
    o=[]
    for _,c,v in X.blocks(D,icons.ent(i)[3])[1:]: o+=X.split(c,v)
    return [[s for s in p if s[1]] for p in o]
def glyphs(i):
    """contours grouped into glyphs by overlapping x range, left to right"""
    g=[]
    for p in sorted(paths(i),key=lambda p:X.bounds(p)[0]):
        b=X.bounds(p)
        if g and b[0]<g[-1][1]-0.3: g[-1][1]=max(g[-1][1],b[1]); g[-1][2].append(p)
        else: g.append([b[0],b[1],[p]])
    return g
def wide(size):
    """badge for the menu list, whose cell stretches the picture sideways"""
    blob,(w,h)=build('menu',size); a=X.blocks(blob+bytes(64)+b'GVFF',0); q=[]
    for _,c,v in a[1:]: q+=X.split(c,v)
    pos=a[-1][0]; out=[]
    for p in q: 
        m,dx=(.41,-.4) if X.bounds(p)[0]<49 else (.42,12); out.append([(c,tuple(t if k%2 else t*m+dx for k,t in enumerate(z))) for c,z in p])
    cmds=bytes(c for p in out for c,_ in p); vals=[v for p in out for _,z in p for v in z]
    r=bytearray(blob[:pos+32]); struct.pack_into('<2I',r,pos+24,len(cmds),4*len(vals)); r=bytes(r)+cmds+bytes(4-len(cmds)%4)+struct.pack(f'<{len(vals)}f',*vals)
    return r+bytes(-len(r)%16),(w,h)
def moved(ps,x0,x1,l,r): 
    s=(r-l)/(x1-x0); return [[(c,tuple(v if k%2 else (v-x0)*s+l for k,v in enumerate(t))) for c,t in p] for p in ps]
def build(style,size):
    a,b=(glyphs(i) for i in STY[style][size][:2]); t=STY[style]['L'][1]
    c=glyphs(0xc05)          # 5:4 in the smaller styles is stored differently: scale the menu one
    if style!='menu':
        bb=lambda g:(min(X.bounds(p)[2] for p in g[2]),max(X.bounds(p)[3] for p in g[2]))
        (y0,y1),(z0,z1)=bb(c[3]),bb(b[2]); k=(z1-z0)/(y1-y0)
        fit=(b[2][1]-b[2][0])/(c[1][1]-c[1][0])
        c=[[g[0]*fit,g[1]*fit,[[(m,tuple((v-y0)*k+z0 if n%2 else v*fit for n,v in enumerate(q))) for m,q in p] for p in g[2]]] for g in c]
    # badge, then 3 : 2 | 1 6 : 9 | 5 : 4
    assert len(a)==4 and len(b)==5 and len(c)==4,(style,size,[len(z) for z in (a,b,c)])
    order=[b[2],c[1],b[3],a[3],c[3]]; gap=min(b[3][0]-b[2][1],1.6)
    w=[g[1]-g[0] for g in order]; left=b[1][0]; right=icons.ent(t)[0]-1.5
    total=sum(w)+gap*4; k=min(1,(right-left)/total); x=left; out=list(b[0][2])
    for g,wi in zip(order,w): out+=moved(g[2],g[0],g[1],x,x+wi*k); x+=(wi+gap)*k
    # closed contours again end with command 0 as in the originals
    pos=X.blocks(D,icons.ent(t)[3])[-1][0]; a0=icons.ent(t)[3]
    raw=X.blocks(D,a0)[-1][1]
    cmds=b''.join(bytes(c for c,_ in p)+(b'\0' if 0 in raw else b'') for p in out); vals=[v for p in out for _,s in p for v in s]
    h=bytearray(D[a0:pos+32]); struct.pack_into('<2I',h,pos-a0+24,len(cmds),4*len(vals))
    r=bytes(h)+cmds+bytes(4-len(cmds)%4)+struct.pack(f'<{len(vals)}f',*vals); return r+bytes(-len(r)%16), icons.ent(t)[:2]
