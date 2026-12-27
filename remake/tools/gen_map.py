"""マップチップ(24x24)・主人公・アイコン(16x16)。環境色3/14/15で描くのでダンジョンごとに色が変わる。"""
import numpy as np, pathlib, math
from palette import *
from gen_slimes import C, bub
ROOT=pathlib.Path(__file__).resolve().parent.parent; M=ROOT/"art/map"; I=ROOT/"art/icon"
rng=np.random.default_rng(3)
def new(n=24,fill=CLEAR): c=C(n,n,n,n); c.a[:]=fill; return c
def save(n,c,d=M): save_indexed(d/f"{n}.png",c.a if hasattr(c,"a") else c)

def floor(style,v):
    c=new(24,3); r=np.random.default_rng(style*10+v)
    if style==0:      # 土
        for _ in range(5+v*3): x,y=r.integers(1,22),r.integers(1,22); c.a[y,x:x+2]=14; 
        for _ in range(4): x,y=r.integers(1,22),r.integers(1,22); c.a[y,x]=0
        if v==2: c.solid(c.ell(15,15,4,2.6),.8-(c.x-12)/9,[14,15])
    elif style==1:    # 石畳
        for y0 in(0,12):
            o=0 if y0==0 else 12
            c.a[y0+11,:]=0; c.a[y0,:]=14; c.a[y0:y0+12,(o+11)%24]=0; c.a[y0:y0+11,(o+12)%24]=14
        for _ in range(v*3): x,y=r.integers(1,22),r.integers(1,22); c.a[y,x]=14
        if v==2: c.put(c.line([(4,2),(8,6),(7,10)],1),0)
    elif style==2:    # 磨かれた床
        c.a[(np.floor(c.x)+np.floor(c.y))%24==23]=14; c.a[(np.floor(c.x)-np.floor(c.y))%24==0]=14
        for _ in range(v): x,y=r.integers(4,20),r.integers(4,20); c.a[y,x-1:x+2]=15; c.a[y-1:y+2,x]=15
    else:             # 絨毯とタイル
        k=((c.x//12+c.y//12)%2==0); c.a[k]=14; c.a[(c.y*1).astype(int)%12==11]=0; c.a[(c.x*1).astype(int)%12==11]=0
        if v==2: c.put(c.ell(6,6,2,2),15)
    return c
def wall(style,front,v=0):
    c=new(24,14); r=np.random.default_rng(style*7+front*3+v)
    if not front:      # 上面
        c.a[:]=0
        if style==0:
            for _ in range(7): x,y=r.uniform(2,22),r.uniform(2,22); c.ramp(c.ell(x,y,r.uniform(2,4),r.uniform(1.5,3)),np.full_like(c.x,.3),[0,3])
        else: c.a[2:22,2:22]=3; c.a[4:20,4:20]=0
        return c
    if style==0:
        c.a[:]=3
        for x,y,rx,ry in((5,6,6,5),(17,5,7,5),(11,14,8,5),(2,15,5,5),(22,15,5,5),(7,22,7,4),(18,22,7,4)): 
            m=c.ell(x+r.uniform(-1,1),y,rx,ry); c.solid(m,.95-(c.y-y+ry)/(ry*2)-(c.x-x)/(rx*6),[3,14,14,15])
    elif style==1:
        for j in range(4):
            y0=j*6; o=(j%2)*6; c.a[y0:y0+6,:]=14; c.a[y0,:]=15; c.a[y0+5,:]=0
            for x in range(o,24,12): c.a[y0:y0+5,x]=0; c.a[y0:y0+5,(x+1)%24]=15
        for _ in range(10): x,y=r.integers(0,24),r.integers(0,24); c.a[y,x]=3
    elif style==2:
        c.a[:]=3
        for x,w,h in((5,5,20),(12,6,24),(19,5,18)):
            c.solid(c.poly([(x-w,24),(x-w*.8,24-h*.7),(x,24-h),(x,24)]),np.full_like(c.x,.6),[14,15]); c.solid(c.poly([(x,24),(x,24-h),(x+w*.8,24-h*.6),(x+w,24)]),np.full_like(c.x,.3),[3,14])
    else:
        c.a[:]=14; c.a[0:3,:]=8; c.a[3,:]=0; c.a[20:,:]=3; c.a[19,:]=0
        for x in(0,12): c.a[4:19,x]=0; c.a[4:19,x+1]=15
        c.solid(c.poly([(6,7),(9,11),(6,15),(3,11)]),np.full_like(c.x,.5),[8],0); c.solid(c.poly([(18,7),(21,11),(18,15),(15,11)]),np.full_like(c.x,.5),[8],0)
    c.a[23,:]=0
    return c
def objs():
    # 仕掛け床
    for f in(0,1):
        c=new(24,11); 
        for y in(3,9,15,21): c.put((np.abs(c.y-y-1.4*np.sin(c.x*.52+y+f*2))<.8),12)
        for x,y in((5,6),(16,12),(9,18)): c.a[y,x+f*2:x+f*2+3]=4
        save(f"water{f}",c)
        c=new(24,6); v=.5+.5*np.sin(c.x*.5+f*1.6)*np.cos(c.y*.6-f); c.ramp(np.ones_like(c.a,bool),v,[5,6,7,8]); save(f"lava{f}",c)
        c=new(24,3); c.put(c.ell(12,12,11,9),13); c.outline(c.ell(12,12,11,9),1)
        for x,y,r in((8+f,10,2.2),(15,14-f,3),(13,8,1.5)): bub(c,x,y,r,"purple")
        save(f"poison{f}",c)
        c=new(24,3)
        for r,k in((10,11),(7.5,12),(5,13),(2.5,4)):
            q=c.ell(12,12,r,r)&~c.ell(12,12,r-1.4,r-1.4); a=np.arctan2(c.y-12,c.x-12); c.put(q&(np.sin(a*3+r+f*1.5)>-.5),k)
        save(f"warp{f}",c)
    c=new(24,12); c.ramp(np.ones_like(c.a,bool),.55+.3*np.sin((c.x+c.y)*.3),[12,4,4]); 
    for l in([(3,8),(9,3)],[(12,20),(21,11)],[(6,20),(9,17)]): c.put(c.line(l,1.2),4)
    c.a[0,:]=11; c.a[:,0]=11; save("ice",c)
    c=new(24,3); 
    for x,y in((6,6),(18,6),(12,12),(6,18),(18,18)): c.solid(c.poly([(x-3,y+3),(x,y-4),(x+3,y+3)]),.9-(c.x-x)/6,[2,4])
    save("spikes",c)
    # 階段
    c=new(24,0)
    for i in range(5): w=11-i*1.7; y=3+i*4; k=(np.abs(c.x-12)<=w)&(c.y>=y)&(c.y<y+4); c.a[k]=[15,15,14,14,3][i]; c.a[k&(c.y<y+1)]=[4,15,15,14,14][i]
    c.a[:,0]=14; c.a[:,23]=14; c.a[0,:]=14; save("down",c)
    c=new(24,3); 
    for i in range(5): y=19-i*4; w=11-i*1.2; k=(np.abs(c.x-12)<=w)&(c.y>=y)&(c.y<y+4); c.a[k]=[14,14,15,15,4][i]; c.a[k&(c.y>=y+3)]=0
    c.put(c.poly([(12,0),(18,6),(14,6),(14,10),(10,10),(10,6),(6,6)]),8); save("up",c)
    # 宝箱
    for n,op,r in(("chest",0,[5,7,7,8]),("chest_open",1,[5,7,7,8]),("bigchest",0,[1,11,12,4])):
        c=new(); b=(c.x>3)&(c.x<21)&(c.y>11)&(c.y<21); c.solid(b,.9-(c.x-3)/26-(c.y-11)/30,r)
        if op: l=(c.x>3)&(c.x<21)&(c.y>3)&(c.y<8); c.solid(l,.7-(c.x-3)/30,r); c.put((c.x>4)&(c.x<20)&(c.y>8)&(c.y<12),0)
        else:
            l=c.poly([(3,12),(4,7),(7,5),(17,5),(20,7),(21,12)]); c.solid(l,.95-(c.y-5)/14-(c.x-3)/40,r); c.a[11,4:20]=0
            c.solid((np.abs(c.x-12)<2.1)&(c.y>9)&(c.y<15),np.full_like(c.x,.9),[8,4],0)
        for x in(5,18): c.a[13:20,x]=2 if n!="bigchest" else 8
        save(n,c)
    c=new(); c.solid(c.ell(12,17,10,5),.8-(c.x-4)/30,[2,2,4]); c.solid(c.ell(12,15.6,8,3.2),.7-(c.x-6)/20,[11,12,4]); c.solid((np.abs(c.x-12)<2)&(c.y>6)&(c.y<16),.9-(c.x-10)/5,[2,4]); 
    for q in(-1,1): c.put(c.line([(12,6),(12+q*4,7),(12+q*5,14)],1.2),12)
    c.put(c.ell(12,5,1.8,1.8),4); save("fountain",c)
    c=new(); 
    for x,y,X,Y in((12,21,12,9),(12,21,6,12),(12,21,18,12),(12,21,4,17),(12,21,20,17)): c.put(c.line([(x,y),(X,Y)],1.4),9); c.solid(c.ell(X,Y,3,2.6),.8-(c.y-Y)/8,[9,10,8],9)
    c.put(c.ell(12,8,1.8,1.8),4); c.put(c.ell(12,8,.8,.8),6); save("herb",c)
    c=new(); c.put(c.line([(5,20),(19,16)],3),5); c.put(c.line([(5,16),(19,20)],3),7); c.solid(c.poly([(6,17),(8,9),(10,12),(12,3),(15,10),(17,8),(18,17)]),1-(c.y-3)/15,[6,7,8,4],6); save("camp",c)
    c=new(); c.solid(c.ell(12,20,9,2.4),np.full_like(c.x,.5),[14]); c.solid(c.poly([(6,20),(7,6),(12,2),(17,6),(18,20)]),.8-(c.x-6)/16,[14,2,4]); c.put(c.line([(9,8),(15,8)],1)|c.line([(9,11),(15,11)],1)|c.line([(9,14),(13,14)],1),0); save("stone",c)
    c=new(); c.put(c.ell(12,20,7,2),0); save("shadow",c)

PALH={'.':CLEAR,'k':0,'w':4,'s':7,'f':4,'b':12,'n':11,'r':6,'d':5,'g':8,'o':7,'l':2,'e':0}
FRONT="""
......kkkkkk......
....kkhhhhhhkk....
...khhhhhhhhhhk...
..khhhHhhhhhhhhk..
..khhHhhhhhhhhhk..
..khhhhhhhhhhhhk..
..khhwhwhhwhwhhk..
..khwwwwwwwwwwhk..
..khwkwwwwwwkwhk..
..kwwkwwwwwwkwwk..
...ksswwwwwwssk...
....kkwwsswwkk....
...kckkkkkkkkck...
..kcccCCCCCCccck..
..kcccCCggCCccck..
..kwkcCCCCCCckwk..
..kwkcggggggckwk..
...kkcCCCCCCckk...
...kccCCkkCCcck...
....kkddkkddkk....
.....kddkkddk.....
.....kkkkkkkk.....""".strip().split("\n")
BACK=[l for l in FRONT]
BACK[6:12]=["..khhhhhhhhhhhhk..","..khhhhhhhhhhhhk..","..khhhhhhhhhhhhk..","..kkhhhhhhhhhhkk..","...kkhhhhhhhhkk...","....kkhhhhhhkk...."]
BACK[13:18]=["..kccccccccccck...".replace("...","..k",0)[:18],"..kcccccccccccck..","..kwkcccccccckwk..","..kwkcccccccckwk..","...kkcccccccckk..."]
BACK[13]="..kcccccccccccck.."
SIDE="""
......kkkkkk......
....kkhhhhhhkk....
...khhhhhhhhhhk...
..khhhhhhhhhhhhk..
..khhhhhhhHHhhhk..
..khhhhhhhhhhhhk..
..khhhhhhhwhwhhk..
..khhhhhhwwwwwwk..
..khhhhhwwwwkwwk..
...khhhswwwwkwwk..
...kkhhswwwwwwk...
.....kkkwwwwkk....
.....kcckkkkk.....
....kccccCCCk.....
...kcccccCCCk.....
...kccckwwkCk.....
...kcccgkkggk.....
...kccccCCCCk.....
...kccckCCkCk.....
....kkkddkddk.....
......kddkddk.....
......kkkkkkk.....""".strip().split("\n")
def hero(rows,g,fr,cloak):
    side=rows is SIDE
    P=dict(PALH); P.update(h=5 if g==0 else 7,H=7 if g==0 else 8,c=cloak[0],C=cloak[1])
    a=np.full((24,24),CLEAR)
    rows=[r[:18].ljust(18,'.') for r in rows]
    if fr:   # 足踏み: 体を1段下げ、足を入れ替える
        rows=["."*18]+rows[:19]+[rows[19][:9]+rows[21][9:]]+["......"+"kkkk"+"........"]
        rows=rows[:22]
    for y,r in enumerate(rows):
        for x,ch in enumerate(r): a[y+1,x+3]=P[ch]
    if g==1:  # 長い髪
        for y in range(9,16):
            for x in((4,) if side else (4,19)):
                yy=y+(1 if fr else 0)
                if yy<24 and (a[yy,x] in(CLEAR,0)): a[yy,x]=7
                xx=x-1 if x==4 else x+1
                if yy<23 and a[yy,xx]==CLEAR: a[yy,xx]=0
    return a
def heroes():
    for g in(0,1):
        cl=(6,11) if g==0 else (12,4)
        for f in(0,1):
            save(f"hero{g}_0_{f}",hero(FRONT,g,f,cl)); save(f"hero{g}_1_{f}",hero(BACK,g,f,cl))
            s=hero(SIDE,g,f,cl); save(f"hero{g}_2_{f}",s); save(f"hero{g}_3_{f}",s[:,::-1])
    a=hero(FRONT,1,0,(10,9)); save("lost",a)

def icons():
    def ic(n,f): c=new(16); f(c); save(n,c,I)
    F=lambda c,v=.7:np.full_like(c.x,v)
    ic("sword",lambda c:(c.put(c.line([(4,12),(13,3)],3.6),0),c.put(c.line([(5,11),(13,3)],1.8),4),c.put(c.line([(3,8),(8,13)],2),8),c.put(c.line([(2,14),(4,12)],2),6)))
    ic("hammer",lambda c:(c.put(c.line([(3,14),(10,6)],2.6),0),c.put(c.line([(3,14),(10,6)],1.4),8),c.solid(c.poly([(5,4),(9,0),(16,7),(12,11)]),.9-(c.x-5)/16,[2,4])))
    ic("spear",lambda c:(c.put(c.line([(1,15),(11,5)],2.6),0),c.put(c.line([(1,15),(11,5)],1.3),8),c.solid(c.poly([(9,3),(16,0),(13,7),(11,6)]),F(c,.9),[2,4]),c.put(c.line([(7,6),(10,9)],2),6)))
    ic("dagger",lambda c:(c.put(c.line([(6,10),(12,4)],3.8),0),c.put(c.line([(7,9),(12,4)],2),4),c.put(c.line([(4,8),(8,12)],1.8),2),c.put(c.line([(3,13),(5,11)],2.2),6)))
    ic("staff",lambda c:(c.put(c.line([(2,14),(10,6)],2.8),0),c.put(c.line([(2,14),(10,6)],1.4),2),c.solid(c.ell(11.5,4.5,4,4),.9-(c.x-8)/9,[6,8,4])))
    ic("armor",lambda c:(c.solid(c.poly([(2,2),(6,2),(8,4),(10,2),(14,2),(15,7),(12,8),(12,15),(4,15),(4,8),(1,7)]),.95-(c.x-2)/16,[2,2,4]),c.put(c.line([(8,5),(8,14)],1),1)))
    ic("charm",lambda c:(c.put(c.ell(8,6,5.6,5.6)&~c.ell(8,6,4.2,4.4),8),c.solid(c.poly([(8,7),(12,11),(8,16),(4,11)]),.9-(c.x-4)/10,[6,8,4])))
    ic("core",lambda c:(c.solid(c.ell(8,8,6.4,6.4),.9-(c.x+c.y-6)/20,[1,2,4]),c.put(c.ell(6,5.6,1.6,1.3),4),c.put(c.ell(8.6,9,2.2,2.2),6)))
    ic("potion",lambda c:(c.solid(c.poly([(6,5),(10,5),(14,12),(13,15),(3,15),(2,12)]),F(c,.9),[4]),c.put(c.poly([(4,10),(12,10),(13,14),(3,14)]),6),c.solid((np.abs(c.x-8)<2.2)&(c.y>1)&(c.y<6),F(c,.6),[2,4]),c.put(c.ell(6,12,1,1),4)))
    ic("herb",lambda c:(c.put(c.line([(8,15),(8,5)],1.4),2),c.solid(c.ell(4.5,6,3.6,2.8),F(c,.9),[8]),c.solid(c.ell(11.5,6,3.6,2.8),F(c,.9),[8]),c.solid(c.ell(8,3,2.6,2.6),F(c,.9),[4])))
    ic("ore",lambda c:c.solid(c.poly([(2,11),(5,4),(10,2),(14,7),(13,13),(6,15)]),.95-(c.x+c.y-6)/22,[1,2,2,4]))
    ic("goo",lambda c:(c.solid(c.ell(8,10,6.6,5.4),.9-(c.x+c.y-8)/20,[2,4]),c.put(c.ell(6,8,1.4,1),4)))
    ic("coin",lambda c:(c.solid(c.ell(8,8,6.4,6.4),F(c,.5),[8]),c.put(c.ell(6,6,2,2),4),c.put(c.line([(8,5),(8,11)],1.6),2)))
    ic("gem",lambda c:(c.solid(c.poly([(1,6),(4,2),(12,2),(15,6),(8,15)]),.9-(c.x-1)/14,[6,8,4]),))
    ic("tool",lambda c:(c.solid(c.poly([(3,2),(13,2),(12,4),(13,14),(3,14),(4,12)]),F(c,.9),[4]),[c.put(c.line([(5,y),(11,y)],1),2) for y in(5,8,11)]))
    ic("quest",lambda c:(c.solid((c.x>2)&(c.x<14)&(c.y>1)&(c.y<15),F(c,.9),[4]),c.put(c.line([(8,3.5),(8,9)],2.2),6),c.put(c.ell(8,12,1.3,1.3),6)))
    # 敵の予告(戦闘画面=共通パレット)
    ic("i_atk",lambda c:(c.put(c.line([(4,12),(13,3)],4),0),c.put(c.line([(4,12),(13,3)],2),4),c.put(c.line([(3,8),(8,13)],2),7)))
    ic("i_big",lambda c:(c.solid(c.poly([(8,0),(10,5),(16,4),(12,8),(15,14),(9,11),(4,16),(5,10),(0,8),(5,6)]),F(c,.5),[6,7],0),c.put(c.line([(8,4),(8,9)],2),4),c.put(c.ell(8,11.6,1.2,1.2),4)))
    ic("i_def",lambda c:(c.solid(c.poly([(2,2),(14,2),(14,8),(8,15),(2,8)]),.9-(c.x-2)/16,[11,12,4]),))
    ic("i_mag",lambda c:(c.solid(c.poly([(8,0),(10,6),(16,8),(10,10),(8,16),(6,10),(0,8),(6,6)]),F(c,.4),[13,4],0),))
    ic("i_heal",lambda c:c.solid((np.abs(c.x-8)<2.6)&(np.abs(c.y-8)<7)|(np.abs(c.x-8)<7)&(np.abs(c.y-8)<2.6),F(c),[10],0))
    ic("i_stat",lambda c:(c.solid(c.ell(8,7,6,6),F(c,.6),[13],0),c.solid((np.abs(c.x-8)<3.4)&(c.y>10)&(c.y<15),F(c,.6),[13],0),[c.put(c.ell(8+q*2.4,7,1.6,1.8),0) for q in(-1,1)]))
    ic("i_flee",lambda c:(c.solid(c.poly([(1,5),(8,5),(8,1),(15,8),(8,15),(8,11),(1,11)]),F(c),[8],0),))
    ic("i_zzz",lambda c:(c.put(c.line([(3,3),(12,3),(3,13),(12,13)],3.4),0),c.put(c.line([(3,3),(12,3),(3,13),(12,13)],1.6),12)))
    ic("i_chg",lambda c:(c.solid(c.ell(8,8,6.5,6.5),F(c),[7],0),c.solid(c.ell(8,8,3.6,3.6),F(c),[8],6)))
if __name__=="__main__":
    M.mkdir(parents=True,exist_ok=True); I.mkdir(parents=True,exist_ok=True)
    for s in range(4):
        for v in range(3): save(f"floor{s}_{v}",floor(s,v))
        save(f"wall{s}_0",wall(s,0)); save(f"wall{s}_1",wall(s,1))
    objs(); heroes(); icons()
