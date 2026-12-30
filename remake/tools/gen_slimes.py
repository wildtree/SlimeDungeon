"""スライムのドット絵。戦闘用 80x72 / ボス 176x144 / マップ用 24x24。
輪郭の式→擬似的な立体→段階塗り+ベイヤーディザ、の順で描く。PNGは手で描き直してもよい(gen_slimesは再実行しないこと)。"""
import numpy as np, pathlib, math
from palette import *
OUT = pathlib.Path(__file__).resolve().parent.parent/"art/slime"
BAYER = (np.array([[0,8,2,10],[12,4,14,6],[3,11,1,9],[15,7,13,5]])+.5)/16

class C:
    """0..W の作業座標(設計サイズ80x72)で描き、実寸へ写すキャンバス"""
    def __init__(s,w,h,dw=80,dh=72):
        s.w,s.h=w,h; s.k=w/dw; s.a=np.full((h,w),CLEAR); y,x=np.mgrid[0:h,0:w]
        s.x=(x+.5)/s.k; s.y=(y+.5)/s.k-(h/s.k-dh); s.by=np.tile(BAYER,(h//4+1,w//4+1))[:h,:w]
    def put(s,m,c): s.a[m]=c
    def ell(s,cx,cy,rx,ry): return ((s.x-cx)/rx)**2+((s.y-cy)/ry)**2<=1
    def poly(s,pts):
        m=np.zeros_like(s.a,bool); n=len(pts)
        for i in range(n):
            (x1,y1),(x2,y2)=pts[i],pts[(i+1)%n]
            if y1==y2: continue
            m^=((s.y>=min(y1,y2))&(s.y<max(y1,y2))&(s.x<(x2-x1)*(s.y-y1)/(y2-y1)+x1))
        return m
    def line(s,pts,w=1.2):
        m=np.zeros_like(s.a,bool)
        for (x1,y1),(x2,y2) in zip(pts,pts[1:]):
            dx,dy=x2-x1,y2-y1; t=np.clip(((s.x-x1)*dx+(s.y-y1)*dy)/(dx*dx+dy*dy+1e-9),0,1)
            m|=(s.x-x1-t*dx)**2+(s.y-y1-t*dy)**2<=(w/2)**2
        return m
    def ramp(s,m,v,r):
        """v(0..1)の明るさを色の並びrへ。境目だけディザ"""
        f=np.clip(v,0,.999)*(len(r)-1); i=f.astype(int); fr=f-i
        fr=np.clip((fr-.5)*1.9+.5,0,1)
        idx=np.clip(i+(fr>s.by),0,len(r)-1); s.a[m]=np.array(r)[idx][m]
    def outline(s,m,c=0):
        p=np.pad(m,1); e=p[:-2,1:-1]&p[2:,1:-1]&p[1:-1,:-2]&p[1:-1,2:]
        s.a[m&~e]=c
    def solid(s,m,v,r,o=0): s.ramp(m,v,r); s.outline(m,o)

def grow(m):
    p=np.pad(m,1); return p[:-2,1:-1]|p[2:,1:-1]|p[1:-1,:-2]|p[1:-1,2:]|m

RAMP=dict(green=[9,9,10,10,8,4],blue=[11,11,12,12,4],red=[5,5,6,6,7,8],yellow=[5,7,8,8,4],earth=[5,14,15,7,8],
 purple=[1,13,13,13,4],pudding=[5,7,8,8,4],pink=[5,6,6,7,4],teal=[1,9,12,12,4],night=[1,11,13,13,4],
 mist=[11,2,4,4,4],ice=[11,12,12,4,4],white=[13,2,4,4,4],gold=[5,7,8,8,4],black=[0,1,1,2,4],wood=[5,5,7,7,8],
 steel=[1,11,2,2,4],silver=[1,2,2,4,4],shadow=[0,0,1,13,2],gem=[5,6,6,7,4],metal=[1,2,4,2,4],lava=[0,5,5,6,7])

def body(c,cx=40,base=66,rx=30,h=46,p=2.3,tip=0,wob=0,flat=.30):
    """下がつぶれた饅頭形。tip>0で頭がとがる。戻り値(mask, 正規化x, 正規化y)"""
    top=base-h; mid=base-h*flat
    nx=(c.x-cx)/rx
    up=(mid-c.y)/(mid-top); dn=(c.y-mid)/(base-mid)
    r=np.where(c.y<mid,np.abs(nx)**p+np.clip(up,0,None)**(p-.2),np.abs(nx)**2.6+np.clip(dn,0,None)**4)
    m=r<=1
    if tip:
        t=(top+h*.25-c.y)/(tip+h*.25)
        m|=(t>=0)&(t<=1)&(np.abs(c.x-cx-wob*t*t)<=rx*.62*(1-t)**1.6+.6)
    m&=c.y<=base
    return m,nx,(c.y-(top-tip))/(base-top+tip)*2-1

def shade(c,m,nx,ny,r,gel=True,o=0,gloss=True):
    z=np.sqrt(np.clip(1-nx**2*.92-np.clip(ny,-1,1)**2*.75,0,1))
    v=.12+.62*np.clip(-nx*.42-ny*.55+z*.72,0,1.2)
    if gel: v+=.26*np.clip(ny*.9+.05+nx*.35,0,1)*z*1.5   # ゼリーの透過光
    c.solid(m,v,r,o)
    if gloss:
        g=(((nx+.42)*1.25+(ny+.48)*.5)/.30)**2+(((ny+.48)*1.1-(nx+.42)*.5)/.17)**2<=1
        c.put(g&m,4); c.put((((nx+.62)/.07)**2+((ny+.10)/.09)**2<=1)&m,4)

def eyes(c,cx=40,cy=44,d=10,s=1.0,style="dot",mouth="smile",col=0):
    for sx in(-1,1):
        x=cx+sx*d
        if style=="dot":
            c.put(c.ell(x,cy,3.6*s,5.2*s),col); c.put(c.ell(x-1.1*s,cy-2*s,1.5*s,1.9*s),4); c.put(c.ell(x+1.2*s,cy+2.4*s,.8*s,.8*s),4)
        elif style=="angry":
            e=c.ell(x,cy,5*s,5.4*s)&((c.y-cy)>sx*-(c.x-x)*.55-2.0*s); g=grow(e); c.put(g,0); c.put(e,4); c.put(e&c.ell(x-sx*1.2*s,cy+1.2*s,2*s,2.8*s),6 if col==6 else 0)
            c.put(c.line([(x-sx*5.5*s,cy-1.6*s),(x+sx*5.5*s,cy-6.0*s)],2.4*s),0)
        elif style=="sleep": c.put(c.line([(x-4*s,cy),(x-1.5*s,cy+2*s),(x+1.5*s,cy+2*s),(x+4*s,cy)],1.7*s),0)
        elif style=="glow": c.put(c.ell(x,cy,4.6*s,3.8*s)&((c.y-cy)>-sx*(c.x-x)*.5-1.8*s),col); c.put(c.ell(x,cy+.6*s,1.4*s,1.4*s),4)
        elif style=="happy": c.put(c.line([(x-4*s,cy+1.6*s),(x-1.4*s,cy-1.6*s),(x+1.4*s,cy-1.6*s),(x+4*s,cy+1.6*s)],1.8*s),0)
        elif style=="half":
            c.put(c.ell(x,cy,4.4*s,5*s)&(c.y>cy-1.4*s),4); c.put(c.ell(x,cy+1*s,2.2*s,3*s)&(c.y>cy-1.4*s),0); c.put(c.line([(x-4.8*s,cy-1.6*s),(x+4.8*s,cy-1.6*s)],1.8*s),0)
    my=cy+7*s
    if mouth=="smile": c.put(c.line([(cx-4*s,my),(cx-1.6*s,my+1.9*s),(cx+1.6*s,my+1.9*s),(cx+4*s,my)],1.5*s),0)
    elif mouth=="open":
        m=c.ell(cx,my,4.6*s,4.6*s)&(c.y>my-.6*s); c.put(grow(m),0); c.put(m,5); c.put(m&c.ell(cx,my+4*s,3*s,2.2*s),6)
    elif mouth=="fang":
        m=c.poly([(cx-9*s,my-1*s),(cx+9*s,my-1*s),(cx+6*s,my+5*s),(cx-6*s,my+5*s)]); c.put(grow(m),0); c.put(m,5)
        for q in(-6,6): c.put(c.poly([(cx+q*s-2.2*s,my-1*s),(cx+q*s+2.2*s,my-1*s),(cx+q*s,my+3.6*s)]),4)
    elif mouth=="o": c.put(c.ell(cx,my+1.4*s,2.2*s,2.6*s),0)
    elif mouth=="flat": c.put(c.line([(cx-3.6*s,my+1*s),(cx+3.6*s,my+1*s)],1.6*s),0)
    elif mouth=="wavy": c.put(c.line([(cx-6*s,my+1*s),(cx-3*s,my-.6*s),(cx,my+1*s),(cx+3*s,my-.6*s),(cx+6*s,my+1*s)],1.5*s),0)

def cheeks(c,col=6,cx=40,cy=51,d=17,s=1):
    for q in(-1,1): m=c.ell(cx+q*d,cy,3.4*s,1.9*s); c.put(m&(((c.x*c.k).astype(int)+(c.y*c.k).astype(int))%2==0),col)

def bub(c,x,y,r,rm):
    m=c.ell(x,y,r,r); c.solid(m,.75-((c.x-x)+(c.y-y))/(r*3.2),RAMP[rm]); c.put(c.ell(x-r*.35,y-r*.35,r*.25,r*.25),4)

# ---- 種族 ----
def s_green(c): 
    m=body(c,tip=0); shade(c,*m,RAMP["green"]); eyes(c); cheeks(c)
def s_blue(c):
    m=body(c,h=42,tip=16,wob=5); shade(c,*m,RAMP["blue"]); eyes(c); cheeks(c,13); bub(c,10,56,3.4,"blue"); bub(c,71,48,2.6,"blue")
def s_red(c):
    f=[(20,40),(16,24),(25,30),(27,12),(35,22),(42,3),(48,20),(56,11),(56,28),(65,22),(60,42)]
    m=c.poly(f); c.solid(m,1-(c.y-2)/38*.9,[6,7,8,4][::1][:3] if c.k<.5 else [6,6,7,8,8],5)
    m=body(c,h=40); shade(c,*m,RAMP["red"]); eyes(c,style="angry",mouth="open",cy=45)
def s_yellow(c):
    for q in(-1,1):
        p=[(40+q*8,26),(40+q*20,20),(40+q*15,16),(40+q*28,4),(40+q*22,14),(40+q*28,17),(40+q*15,30)]
        c.solid(c.poly(p),np.full_like(c.x,.6),[8,8,4],5)
    m=body(c,h=42,rx=28); shade(c,*m,RAMP["yellow"]); eyes(c,style="half",mouth="wavy")
    c.solid(c.poly([(62,58),(70,50),(67,57),(74,56),(64,66),(67,59)]),np.full_like(c.x,.5),[8,4],5)
def s_earth(c):
    m=body(c,h=34,rx=34,p=2.8); shade(c,*m,RAMP["earth"],gel=False,gloss=False)
    for x,y,r in((18,46,5),(60,42,6),(53,60,4),(27,62,3.4)):
        k=c.poly([(x-r,y+r*.5),(x-r*.5,y-r*.7),(x+r*.5,y-r*.8),(x+r,y+r*.3),(x+r*.3,y+r*.8)]); c.solid(k,.8-(c.x-x+c.y-y)/(r*3),[14,2,4])
    c.put(c.line([(40,33),(40,24),(41,20)],2),9)
    for q in(-1,1): c.solid(c.ell(40+q*7+1,18-q,6.5,3.6),.7-(c.y-18)/9,[9,10,10,8],9)
    eyes(c,cy=48,style="half",mouth="flat")
def s_poison(c):
    m=body(c,h=40,rx=31); shade(c,*m,RAMP["purple"]); eyes(c,style="angry",mouth="wavy",cy=46)
    bub(c,24,22,6,"purple"); bub(c,38,14,4,"purple"); bub(c,56,20,7.5,"purple"); bub(c,47,7,2.6,"purple"); bub(c,60,60,3.4,"green"); bub(c,22,60,2.6,"green")
def s_pudding(c):
    pts=[(20,22),(60,22),(71,62),(66,66),(14,66),(9,62)]
    m=c.poly(pts); v=.75-(c.x-20)/110+(c.y-22)/200; c.solid(m,v,[7,8,8,4],5)
    cap=c.ell(40,22,21,7)|(c.poly([(19,22),(61,22),(64,33),(16,33)])&(c.y<30+2.6*np.sin(c.x*.55))); c.solid(cap,.75-(c.y-15)/22-(c.x-40)/90,[5,5,14,7],0)
    c.put(c.ell(31,19,6,1.8),8); eyes(c,cy=46,style="dot"); cheeks(c,6,cy=53)
    ch=c.ell(42,11,5,5); c.solid(ch,.8-(c.x-38+c.y-8)/14,[5,6,6,4]); c.put(c.line([(43,7),(48,1)],1.2),5)
def s_rubber(c):
    cx,cy,r=40,39,27; m=c.ell(cx,cy,r,r); nx,ny=(c.x-cx)/r,(c.y-cy)/r; shade(c,m,nx,ny,RAMP["pink"],gel=False)
    st=m&(np.abs(ny+.30-.25*nx**2)<.13); c.put(st&(c.a!=0),4); st2=m&(np.abs(ny-.62+.25*nx**2)<.08); c.put(st2&(c.a!=0),4)
    eyes(c,cy=42,style="happy",mouth="open",s=1.05)
    for x in(6,12): c.put(c.line([(x,60+x*.3),(x+4,64+x*.2)],1.4),4)
def s_spike(c):
    for i in range(11):
        a=math.pi*(1.02+i*.096); x,y=40+31*math.cos(a),52+34*math.sin(a); X,Y=40+44*math.cos(a),52+50*math.sin(a); t=a+math.pi/2
        p=[(x+5*math.cos(t),y+5*math.sin(t)),(X,Y),(x-5*math.cos(t),y-5*math.sin(t))]
        c.solid(c.poly(p),.9-(c.x/90),[2,4,4],0)
    m=body(c,h=40,rx=30); shade(c,*m,RAMP["teal"]); eyes(c,style="angry",mouth="flat",cy=46)
def s_sleep(c):
    m=body(c,h=36,rx=32); shade(c,*m,RAMP["night"]); eyes(c,style="sleep",mouth="o",cy=47); cheeks(c)
    cap=c.poly([(17,40),(28,20),(48,10),(66,16),(72,30),(66,28),(58,24),(62,38)]); c.solid(cap,.75-(c.y-12)/60-(c.x-40)/120,[11,12,12,4],0)
    band=c.poly([(14,37),(40,30),(65,35),(66,42),(40,37),(15,44)]); c.solid(band,.8-(c.x-20)/90,[2,4,4],0); bub(c,72,34,5,"white")
def s_mist(c):
    top=14; wav=np.sin(c.x*.42+1)*4.5+60
    m=((((c.x-40)/27)**2+((c.y-38)/26)**2<=1)|((np.abs(c.x-40)<=27+np.maximum(0,(c.y-44))*.22)&(c.y>=38)))&(c.y<=wav)
    nx,ny=(c.x-40)/30,(c.y-40)/28; shade(c,m,nx,ny,RAMP["mist"],o=2)
    ck=((c.x*c.k).astype(int)+(c.y*c.k).astype(int))%2==0; c.put(m&(c.y>48)&ck,CLEAR); c.put(m&(c.y>56)&((c.y*c.k).astype(int)%2==0),CLEAR)
    eyes(c,cy=36,style="dot",mouth="o",s=1.1)
def s_ice(c):
    p=[(40,6),(56,16),(68,36),(72,58),(62,66),(18,66),(8,58),(12,36),(24,16)]; m=c.poly(p); c.solid(m,.8-(c.x-20)/90-(c.y-20)/160,[11,12,12,4],0)
    fac=[[(40,6),(56,16),(44,24)],[(40,6),(44,24),(24,16)],[(24,16),(44,24),(26,40),(12,36)],[(56,16),(68,36),(56,40),(44,24)],[(12,36),(26,40),(18,66),(8,58)],[(68,36),(72,58),(62,66),(56,40)]]
    for f,v in zip(fac,(.7,1,.85,.45,.6,.15)): q=c.poly(f)&(c.a!=0); c.ramp(q,np.full_like(c.x,v),[11,12,12,4])
    for a,b in(((40,6),(44,24)),((24,16),(44,24)),((44,24),(56,16)),((44,24),(26,40)),((44,24),(56,40)),((26,40),(12,36)),((56,40),(68,36)),((26,40),(18,66)),((56,40),(62,66))): c.put(c.line([a,b],1)&(c.a!=0)&m,4)
    eyes(c,cy=46,style="half",mouth="flat"); 
def s_heal(c):
    r=c.ell(40,9,16,5)&~c.ell(40,9,11.5,2.4); c.solid(r,.9-(c.x-24)/50,[7,8,4],7)
    m=body(c,h=42,rx=28); shade(c,*m,RAMP["white"],o=2); eyes(c,style="happy",cy=46); cheeks(c)
    k=(np.abs(c.x-40)<2.6)&(np.abs(c.y-31)<7)|(np.abs(c.x-40)<7)&(np.abs(c.y-31)<2.6); c.put(grow(k),5); c.put(k,6)
    for q in(-1,1):
        w=c.poly([(40+q*27,44),(40+q*39,32),(40+q*38,42),(40+q*39,48),(40+q*35,50),(40+q*29,54)]); c.solid(w,np.full_like(c.x,.9),[2,4],2)
def s_gold(c):
    m=body(c,h=42,tip=10); shade(c,*m,RAMP["gold"]); eyes(c,style="happy",mouth="smile",cy=46)
    k=c.ell(40,30,7,7); c.solid(k,.8-(c.x-36+c.y-26)/24,[7,8,4],5); c.put(c.line([(40,26),(40,34)],1.6),5)
    for x,y in((8,20),(70,14),(72,40)): c.put(c.line([(x-4,y),(x+4,y)],1)|c.line([(x,y-4),(x,y+4)],1),4)
def s_bomb(c):
    r=26; m=c.ell(40,40,r,r); shade(c,m,(c.x-40)/r,(c.y-40)/r,RAMP["black"],gel=False,o=0)
    n=c.poly([(33,16),(47,16),(46,9),(34,9)]); c.solid(n,.9-(c.x-33)/18,[1,2,4]); c.put(c.line([(40,9),(43,4),(51,3),(57,7)],2),7)
    for i in range(8): a=i*math.pi/4; c.put(c.line([(59+3*math.cos(a),9+3*math.sin(a)),(59+8*math.cos(a),9+8*math.sin(a))],1.4),8 if i%2 else 6)
    c.put(c.ell(59,9,2.6,2.6),4); eyes(c,cy=40,style="glow",col=8,mouth="fang",s=.95); c.put(c.ell(40,68,18,1.5)&(c.a==CLEAR),0)
def s_mimic(c):
    lid=c.poly([(8,34),(12,14),(20,8),(60,8),(68,14),(72,34)]); c.solid(lid,.85-(c.y-8)/40-(c.x-20)/140,[5,7,7,8])
    mo=c.poly([(8,33),(72,33),(70,46),(10,46)]); c.solid(mo,.9-(c.y-32)/16,[0,5,5]); s=c.ell(40,46,28,12)&(c.y<=47); c.solid(s,.75-(c.x-20)/70,RAMP["green"])
    bx=(c.x>9)&(c.x<71)&(c.y>45)&(c.y<67); c.solid(bx,.75-(c.x-20)/110-(c.y-46)/70,[5,7,7,8])
    for x in(20,60): c.solid((np.abs(c.x-x)<3)&(((c.y>8)&(c.y<34))|((c.y>45)&(c.y<67))),.9-(c.y-8)/70,[2,2,4])
    for y in(52,59): c.put(bx&(np.abs(c.y-y)<.6)&(c.a!=0)&(np.abs(c.x-20)>3)&(np.abs(c.x-60)>3),5)
    for i in range(7): x=14+i*8.6; c.solid(c.poly([(x-3.4,33),(x+3.4,33),(x,40)]),np.full_like(c.x,.9),[2,4],0)
    for q in(-1,1): c.put(c.ell(40+q*9,40,3,4),0); c.put(c.ell(39+q*9,38.6,1.2,1.4),4)
    c.solid((np.abs(c.x-40)<4.5)&(c.y>46)&(c.y<55),np.full_like(c.x,.6),[7,8,4],5); c.put(c.ell(40,50.5,1.3,2),0)
def s_mage(c):
    m=body(c,h=36,rx=28); shade(c,*m,RAMP["purple"]); eyes(c,style="glow",col=8,mouth="smile",cy=49)
    br=c.ell(40,34,31,6.5); c.solid(br,.6-(c.y-30)/30-(c.x-30)/120,[1,11,11,12])
    h=c.poly([(22,33),(30,16),(38,4),(52,2),(47,9),(54,22),(58,33)])|(c.ell(40,33,18,4)&(c.y>31)); c.solid(h,.8-(c.x-26)/42-(c.y)/200,[1,11,11,12,4])
    b=c.poly([(23,30),(57,30),(58,35),(22,35)]); c.solid(b,.8-(c.x-24)/50,[5,7,8]); c.solid((np.abs(c.x-40)<4)&(np.abs(c.y-32)<4),.9-(c.x-37)/14,[7,8,4],5)
    c.put(c.line([(70,66),(70,30)],2.6),5); bub(c,70,27,5.5,"gem")
def s_knight(c):
    m=body(c,h=42,rx=29); shade(c,*m,RAMP["blue"])
    he=(((c.x-40)/31)**2+((c.y-42)/31)**2<=1)&(c.y<43); c.solid(he,.8-(c.x-24)/62-(c.y-12)/90,[1,11,2,2,4]); 
    vi=c.poly([(14,36),(66,36),(62,44),(44,43),(43,56),(37,56),(36,43),(18,44)]); c.solid(vi,.85-(c.x-20)/90,[2,2,4]); 
    sl=c.poly([(19,38),(61,38),(59,42),(21,42)]); c.put(sl,0)
    for q in(-1,1): c.put(c.ell(40+q*10,40,2.8,1.8),8)
    pl=c.poly([(38,14),(34,4),(44,-2),(58,2),(66,14),(56,10),(46,14)]); c.solid(pl,.8-(c.x-34)/44,[5,6,7]); 
    sh=c.poly([(56,44),(78,44),(77,58),(67,69),(57,58)]); c.solid(sh,.85-(c.x-56)/34,[11,12,4]); c.put(c.line([(67,47),(67,64)],2)|c.line([(60,52),(74,52)],2),8)
def s_mirror(c):
    m=body(c,h=18,rx=26,base=67); shade(c,*m,RAMP["steel"]); f=c.ell(40,33,27,30); c.solid(f,.85-(c.x-20)/60,[5,7,8,4])
    g=c.ell(40,33,21,24); v=.5+.35*np.sin((c.x+c.y)*.16)-(c.x-40)/90; c.solid(g,v,[11,12,4,4],0)
    for q in range(4): a=q*math.pi/2+.78; bub(c,40+25*math.cos(a),33+28*math.sin(a),3.2,"gem")
    eyes(c,cy=33,style="half",mouth="flat",s=.95)
def s_shadow(c):
    m=body(c,h=40,rx=29,tip=9,wob=-6)
    for q in(-1,1): m[0][:]|=c.poly([(40+q*14,30),(40+q*23,10),(40+q*27,40)])
    c.solid(m[0],.3-.5*m[1]*.6-m[2]*.3,[0,0,1,13],13); eyes(c,style="glow",col=6,mouth="fang",cy=44,s=1.05)
    for x,y in((8,60),(74,58),(70,30)): bub(c,x,y,2.4,"shadow")
def s_metal(c,r=("metal",)):
    m=body(c,h=26,rx=33,tip=13,p=2.1); nx,ny=m[1],m[2]
    v=.5+.5*np.sin((ny*3.2-nx*1.3)*1.6+.6); v=v*.8+.2*(-nx*.5+.5)
    c.solid(m[0],v,R_METAL[c.tier]); c.put((((nx+.35)/.2)**2+((ny+.25)/.09)**2<=1)&m[0],4)
    for q in(-1,1): c.put(c.ell(40+q*10,50,5.2,6),4); c.put(c.ell(40+q*10,50,5.2,6)&~c.ell(40+q*10,50,4.2,5),0); c.put(c.ell(40+q*8.6,51,1.7,2),0)
    c.put(c.line([(34,60),(38,62),(42,62),(46,60)],1.5),0)
R_METAL=[[5,14,15,7,8],[1,14,2,2,4],[1,11,2,12,4],[2,2,4,4,4],[11,12,4,12,4],[9,9,10,2,4],[5,7,8,4,8]]
def s_gem(c):
    m=body(c,h=30,rx=30); shade(c,*m,RAMP["white"],o=2); eyes(c,style="dot",cy=52,s=.85)
    g=[(24,18),(32,8),(50,8),(58,18),(41,40)]; c.solid(c.poly(g),np.full_like(c.x,.5),[6,6,7])
    for f,v in(([(24,18),(32,8),(36,18)],.8),([(32,8),(50,8),(46,18),(36,18)],1),([(50,8),(58,18),(46,18)],.45),([(24,18),(36,18),(41,40)],.65),([(36,18),(46,18),(41,40)],.4),([(46,18),(58,18),(41,40)],.1)):
        q=c.poly(f)&(c.a!=0); c.ramp(q,np.full_like(c.x,v),[5,6,7,4])
    c.outline(c.poly(g)); 
    for x,y in((16,8),(66,10),(12,30)): c.put(c.line([(x-3,y),(x+3,y)],1)|c.line([(x,y-3),(x,y+3)],1),4)

# ---- ぬし(ボス) 176x144, 設計座標は同じ 88x72 ----
def crown(c,x,y,w,h,r=[5,7,8,4]):
    p=[(x-w,y),(x-w*1.15,y-h),(x-w*.5,y-h*.45),(x,y-h*1.25),(x+w*.5,y-h*.45),(x+w*1.15,y-h),(x+w,y)]
    c.solid(c.poly(p),.85-(c.x-x+w)/(w*2.6),r); c.solid(c.poly([(x-w,y-2),(x+w,y-2),(x+w,y+2.4),(x-w,y+2.4)]),.8-(c.x-x+w)/(w*2.6),r)
    for q in(-1,0,1): bub(c,x+q*w*1.12*(1 if q else 0),y-h*(1.0 if q else 1.27),1.9,"gem"); bub(c,x+q*w*.6,y,1.5,"gem" if q==0 else "blue")
def b_big(c):
    m=body(c,cx=44,base=70,rx=41,h=58); shade(c,*m,RAMP["green"]); eyes(c,44,44,13,1.25,"angry","fang"); 
    for x,y,r in((20,60,3),(66,62,4),(72,46,2.4),(28,64,1.8)): c.put(c.ell(x,y,r,r)&~c.ell(x,y,r-.7,r-.7),8); c.put(c.ell(x-r*.3,y-r*.3,.8,.8),4)
    c.put(c.line([(62,20),(70,30)],1.1)|c.line([(68,21),(63,29)],1.1),9); c.put(c.line([(44,12),(45,5)],1.6),9); c.solid(c.ell(51,4.5,7,3),.7-(c.y-4)/8,[9,10,8],0)
def b_whirl(c):
    for q,x in((-1,10),(1,78)):
        for i in range(9):
            t=i/8; X=x+q*4*math.sin(t*3.4)-q*t*3; Y=66-t*46; r=6.5*(1-t*.7); bub(c,X,Y,r,"blue")
    m=body(c,cx=44,base=70,rx=33,h=50,tip=9,wob=8); shade(c,*m,RAMP["blue"])
    for k in range(3): 
        y=60-k*0; a=np.abs(((c.x-44)/(30-k*7))**2+((c.y-58)/(8-k*2.1))**2-1)<.16; c.put(a&m[0]&(c.a!=0),4 if k%2==0 else 11)
    eyes(c,44,36,11,1.15,"angry","open")
def b_lava(c):
    f=[(8,46),(4,26),(14,32),(16,10),(27,22),(34,2),(44,16),(54,0),(60,20),(72,8),(74,30),(84,24),(80,48)]; c.solid(c.poly(f),1-(c.y)/46,[5,6,7,8,4],5)
    m=body(c,cx=44,base=70,rx=39,h=48,p=2.7); shade(c,*m,RAMP["lava"],gel=False,gloss=False)
    for l in([(10,56),(20,50),(24,58),(34,62),(38,70)],[(78,54),(68,50),(62,59),(52,63),(50,70)],[(30,26),(36,32),(33,38)],[(58,26),(54,31),(60,37)],[(20,50),(16,40)],[(68,50),(73,41)]):
        c.put(c.line(l,2.6)&m[0],7); c.put(c.line(l,1.1)&m[0],8)
    eyes(c,44,44,12,1.2,"glow","fang",8)
def b_thunder(c):
    for q in(-1,1):
        p=[(44+q*16,26),(44+q*30,18),(44+q*25,12),(44+q*42,-2),(44+q*34,12),(44+q*41,16),(44+q*24,34)]; c.solid(c.poly(p),.8-(c.y)/50,[7,8,4],5)
    m=body(c,cx=44,base=70,rx=36,h=50,tip=4); shade(c,*m,RAMP["yellow"])
    for x0 in(22,60): 
        z=c.poly([(x0+4,54),(x0-3,62),(x0+1,62),(x0-3,69),(x0+7,60),(x0+3,60),(x0+7,54)]); c.put(grow(z),5); c.put(z,4)
    eyes(c,44,42,12,1.2,"angry","fang",6); 
    for q in(-1,1): c.solid(c.poly([(44+q*3,54),(44+q*20,50),(44+q*27,56),(44+q*16,57),(44+q*5,58)]),np.full_like(c.x,.8),[2,4],5)
def b_swamp(c):
    m=body(c,cx=44,base=70,rx=42,h=46,p=2.5); shade(c,*m,RAMP["purple"]); 
    for x,y,r in((22,24,7),(38,15,5),(60,20,9),(74,32,5),(48,6,3),(12,38,4)): bub(c,x,y,r,"purple")
    eyes(c,44,44,14,1.2,"half","wavy")
    for x,s in((16,.36),(70,.40),(58,.30)):
        k=C(c.w,c.h); k.k=c.k*s; y0=70-66*s; k.x=(c.x-x)/s+40; k.y=(c.y-y0)/s; mm=body(k,h=42); shade(k,*mm,RAMP["green"]); eyes(k,s=1.2); c.a[k.a!=CLEAR]=k.a[k.a!=CLEAR]
def b_crystal(c):
    for x,y,w,h in((14,68,8,34),(74,68,8,38),(26,68,7,48),(62,68,7,52)):
        for f,v in(([(x-w,y),(x-w*.8,y-h*.75),(x,y-h),(x,y)],.85),([(x,y),(x,y-h),(x+w*.8,y-h*.7),(x+w,y)],.35)): c.solid(c.poly(f),np.full_like(c.x,v)-.2*(c.y-y+h)/h,[13,12,4,4],0)
    m=body(c,cx=44,base=70,rx=31,h=48); shade(c,*m,RAMP["ice"]); eyes(c,44,42,10,1.15,"half","smile"); cheeks(c,13,44,50,17,1.1); crown(c,44,22,13,9,[11,12,4,4])
    for q in(-1,1): c.put(c.line([(44+q*14,37),(44+q*18,34)],1.2),0)
def b_king(c):
    cp=c.poly([(16,30),(72,30),(86,70),(2,70)]); c.solid(cp,.7-(c.x-20)/110,[5,6,6,7]); 
    e=cp&(c.y>64); c.solid(e,.9-(c.x)/200,[2,4,4]); 
    for i in range(9): c.put(c.ell(8+i*9.2,67.4,1.1,1.5)&e,0)
    m=body(c,cx=44,base=69,rx=34,h=50); shade(c,*m,RAMP["gold"]); eyes(c,44,41,11,1.15,"angry","none")
    for q in(-1,1): c.solid(c.poly([(44,50),(44+q*8,48),(44+q*17,51),(44+q*24,46),(44+q*21,55),(44+q*10,57),(44+q*2,54)]),.9-(c.y-46)/20,[2,4,4],0)
    c.put(c.line([(40,59),(44,60.5),(48,59)],1.4),0); crown(c,44,21,18,14)
def b_first(c):
    for i in range(16): a=i*math.pi/8; r=34 if i%2 else 39; c.put(c.line([(44+31*math.cos(a),38+31*math.sin(a)),(44+r*math.cos(a),38+r*math.sin(a))],1),8 if i%2 else 4)
    m=body(c,cx=44,base=66,rx=27,h=40,tip=20,wob=0,p=2.1); nx,ny=m[1],m[2]
    c.solid(m[0],.35+.3*(-nx)+.35*np.sin(ny*2+nx*2.2)-.1*ny,[1,11,13,12,4,4],4)
    rng=np.random.default_rng(5)
    for _ in range(26):
        x,y=rng.uniform(22,66),rng.uniform(24,62); c.put(c.ell(x,y,.7,.7)&m[0],4 if rng.random()<.6 else 8)
    eyes(c,44,45,9,1.05,"sleep","smile")

SPEC=[s_green,s_blue,s_red,s_yellow,s_earth,s_poison,s_pudding,s_rubber,s_spike,s_sleep,s_mist,s_ice,s_heal,s_gold,s_bomb,s_mimic,s_mage,s_knight,s_mirror,s_shadow,s_gem]
BOSS=[b_big,b_whirl,b_lava,b_thunder,b_swamp,b_crystal,b_king,b_first]
def draw(f,w,h,dw=80,tier=0): c=C(w,h,dw); c.tier=tier; f(c); return c.a

# ---- マップ用 24x24 ----
def mini(r,deco=None,eye=0,squash=False,o=0):
    c=C(24,24,24,24); c.tier=0; h=14 if squash else 17; rx=10.5 if squash else 9.3
    m=body(c,cx=12,base=22,rx=rx,h=h,flat=.35); 
    if deco: deco(c,22-h,False)
    shade(c,*m,r,o=o,gloss=False); c.put(c.ell(8.2,22-h+4.2,1.6,1.1),4)
    y=16 if squash else 14.6
    for q in(-1,1):
        x=int(12+q*3.5-.5); Y=int(y); 
        if eye=="sleep": c.a[Y+1,x-1:x+2]=0
        else: c.a[Y-1:Y+2,x:x+2]=eye; c.a[Y-1,x]=4
    if deco: deco(c,22-h,True)
    return c.a
def dc(f): return f
def d_tip(col): return lambda c,t,fr: None if fr else c.solid(c.poly([(8,t+4),(13.5,t-4),(16,t+4)]),np.full_like(c.x,.6),col)
def d_flame(c,t,fr):
    if not fr: c.solid(c.poly([(4,t+7),(5,t-1),(8,t+2),(12,t-5),(15,t+1),(19,t-2),(20,t+7)]),1-(c.y-t+4)/12,[6,7,8],5)
def d_bolt(c,t,fr):
    if not fr:
        for q in(-1,1): c.solid(c.poly([(12+q*3,t+3),(12+q*9,t-4),(12+q*8,t),(12+q*11,t),(12+q*6,t+5)]),np.full_like(c.x,.8),[8,4],5)
def d_leaf(c,t,fr):
    if fr: c.a[t-3:t+1,12]=9; c.put(c.ell(9.4,t-3,3,1.6),10); c.put(c.ell(15,t-4,3,1.6),10)
def d_bub(c,t,fr):
    if not fr: bub(c,7,t,2.6,"purple"); bub(c,15.5,t-1,3.2,"purple")
def d_cap(c,t,fr):
    if fr: c.solid(c.ell(12,t+1.5,8.4,3.6)&(c.y<t+4),np.full_like(c.x,.4),[5,14]); c.put(c.ell(12.5,t-2,1.9,1.9),6)
def d_stripe(c,t,fr):
    if fr: k=(np.abs(c.y-(t+4.5))<1.1)&(c.a!=CLEAR)&(c.a!=0); c.put(k,4)
def d_spike(c,t,fr):
    if not fr:
        for i in range(7): a=math.pi*(1+i/6); c.solid(c.poly([(12+8*math.cos(a)-2,15+8*math.sin(a)),(12+12.5*math.cos(a),15+14*math.sin(a)),(12+8*math.cos(a)+2,15+8*math.sin(a))]),np.full_like(c.x,.9),[2,4])
def d_night(c,t,fr):
    if fr: c.solid(c.poly([(3,t+5),(9,t-3),(18,t-3),(22,t+5),(19,t+3),(20,t+5)]),.7-(c.x-6)/40,[11,12,4]); c.put(c.ell(21,t+6,1.8,1.8),4)
def d_ice(c,t,fr):
    if not fr: c.solid(c.poly([(5,t+5),(8,t-3),(12,t+1),(15,t-5),(19,t+5)]),.9-(c.x-5)/18,[12,4])
def d_halo(c,t,fr):
    if fr: c.put(c.ell(12,t-2.5,6,2)&~c.ell(12,t-2.5,4.2,.9),8)
def d_fuse(c,t,fr):
    if fr: c.put(c.line([(12,t),(14,t-4)],1.4),7); c.put(c.ell(15.5,t-4,1.8,1.8),8); c.put(c.ell(15.5,t-4,.8,.8),6)
def d_hat(c,t,fr):
    if fr: c.solid(c.ell(12,t+4,10,2.2),np.full_like(c.x,.5),[11]); c.solid(c.poly([(6,t+4),(11,t-6),(16,t-6),(18,t+4)]),.8-(c.x-6)/16,[11,12]); c.a[t+2:t+4,7:18]=8
def d_helm(c,t,fr):
    if fr: c.solid((((c.x-12)/9.8)**2+((c.y-t-9)/10)**2<=1)&(c.y<t+7),.9-(c.x-4)/20,[2,2,4]); c.put(c.poly([(11,t-1),(10,t-5),(18,t-4),(17,t)]),6)
def d_frame(c,t,fr):
    if fr: k=c.ell(12,t+8,10,10.5)&~c.ell(12,t+8,7.6,8); c.solid(k,.9-(c.x)/40,[7,8],5)
def d_ears(c,t,fr):
    if not fr:
        for q in(-1,1): c.solid(c.poly([(12+q*3,t+4),(12+q*7,t-4),(12+q*9,t+7)]),np.full_like(c.x,.5),[1],13)
def d_gem(c,t,fr):
    if fr: c.solid(c.poly([(7,t),(10,t-4),(15,t-4),(18,t),(12.5,t+5)]),.9-(c.x-7)/14,[6,7,4])
MINI=[(RAMP["green"],None,0),(RAMP["blue"],d_tip([12]),0),(RAMP["red"],d_flame,0),(RAMP["yellow"],d_bolt,0),(RAMP["earth"],d_leaf,0),(RAMP["purple"],d_bub,0),
 (RAMP["pudding"],d_cap,0),(RAMP["pink"],d_stripe,0),(RAMP["teal"],d_spike,0),(RAMP["night"],d_night,"sleep"),(RAMP["mist"],None,0),(RAMP["ice"],d_ice,0),
 (RAMP["white"],d_halo,0),(RAMP["gold"],d_tip([8]),0),(RAMP["black"],d_fuse,8),(RAMP["wood"],None,0),(RAMP["purple"],d_hat,8),(RAMP["blue"],d_helm,0),
 ([11,12,4,4],d_frame,0),([0,1,1,13],d_ears,6),(RAMP["white"],d_gem,0)]
if __name__=="__main__":
    OUT.mkdir(parents=True,exist_ok=True)
    for i,f in enumerate(SPEC): save_indexed(OUT/f"s{i:02}.png",draw(f,80,72))
    for t in range(7): save_indexed(OUT/f"metal{t}.png",draw(s_metal,80,72,tier=t))
    for i,f in enumerate(BOSS): save_indexed(OUT/f"boss{i}.png",draw(f,176,144,88))
    for i,(r,d,e) in enumerate(MINI):
        for q in(0,1): save_indexed(OUT/f"m{i:02}_{q}.png",mini(r,d,e,q==1,2 if i in(10,12) else 0))
    for t in range(7):
        for q in(0,1): save_indexed(OUT/f"mm{t}_{q}.png",mini(R_METAL[t],d_tip([R_METAL[t][2]]),0,q==1))
    for q in(0,1):   # ぬしの目印: 王冠
        def d(c,t,fr):
            if fr: c.solid(c.poly([(6,t+3),(5,t-4),(9,t-1),(12,t-5),(15,t-1),(19,t-4),(18,t+3)]),.9-(c.x-5)/18,[7,8,4],5)
        save_indexed(OUT/f"mboss_{q}.png",mini(RAMP["red"],d,0,q==1))
