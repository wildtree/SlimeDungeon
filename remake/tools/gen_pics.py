"""../assets の一枚絵を 400x400 / 640x400・16色に減色して art/pic へ出力する。"""
import sys, pathlib, numpy as np
from PIL import Image, ImageFilter, ImageEnhance
from palette import *
ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT.parent/"assets"; OUT = ROOT/"art/pic"
W = np.array([0.55,0.75,0.45])  # おおまかな知覚重み

def pick(px, fixed, free, seed=1):
    """固定色を残したまま、残りの色をk-meansで選ぶ"""
    rng = np.random.default_rng(seed)
    p = px.reshape(-1,3)[rng.choice(px.shape[0]*px.shape[1], 24000, replace=False)]*W
    fx = np.array(fixed,float)*W
    c = [*fx]
    for _ in range(free):   # 最遠点寄りの初期化
        d = np.min([((p-q)**2).sum(1) for q in c],0)
        c.append(p[rng.choice(len(p), p=d/d.sum())])
    c = np.array(c)
    for _ in range(40):
        lab = ((p[:,None]-c[None])**2).sum(2).argmin(1)
        for k in range(len(fixed), len(c)):
            m = p[lab==k]
            if len(m): c[k] = m.mean(0)
            else: c[k] = p[rng.integers(len(p))]
    v = np.clip(np.round(c/W/17),0,15)*17
    return v[len(fixed):]

def dither(px, pal, usable, k=0.85):
    a = px.astype(float).copy(); h,w,_ = a.shape
    P = np.array([pal[i] for i in usable],float); PW = P*W
    out = np.zeros((h,w),int)
    for y in range(h):
        rng = range(w) if y%2==0 else range(w-1,-1,-1); s = 1 if y%2==0 else -1
        for x in rng:
            o = a[y,x]; i = (((o*W-PW)**2).sum(1)).argmin(); out[y,x]=usable[i]
            e = (o-P[i])*k
            if 0<=x+s<w: a[y,x+s]+=e*7/16
            if y+1<h:
                if 0<=x-s<w: a[y+1,x-s]+=e*3/16
                a[y+1,x]+=e*5/16
                if 0<=x+s<w: a[y+1,x+s]+=e*1/16
    return out

def load(n,size,bright=1.0,contrast=1.08,color=1.15):
    im = Image.open(SRC/n).convert("RGB")
    w,h = im.size; tw,th = size
    r = max(tw/w,th/h); im = im.resize((round(w*r),round(h*r)),Image.LANCZOS)
    l=(im.width-tw)//2; t=(im.height-th)//2; im=im.crop((l,t,l+tw,t+th))
    im = im.filter(ImageFilter.UnsharpMask(1,70,2))
    im = ImageEnhance.Color(ImageEnhance.Contrast(ImageEnhance.Brightness(im).enhance(bright)).enhance(contrast)).enhance(color)
    return np.asarray(im)

def picture(name,size,**kw):
    px = load(name+".png",size,**kw)
    fi = sorted(UI_FIXED); fr = [i for i in range(16) if i not in UI_FIXED]
    c = pick(px,[rgb(UI_FIXED[i]) for i in fi],len(fr))
    c = c[c.sum(1).argsort()]
    pal = [None]*16
    for i in fi: pal[i]=rgb(UI_FIXED[i])
    for i,v in zip(fr,c): pal[i]=tuple(int(x) for x in v)
    save_indexed(OUT/f"{name}.png", dither(px,pal,list(range(16))), pal)
    print(name)

for n in ["guild","shop","pharmacy","smith","hotel","dungeon"]: picture(n,(400,400),bright=1.08)
picture("title",(640,400),bright=1.25); picture("rip",(640,400),bright=1.3)
# 戦闘背景は共通パレット。環境色(3,14,15)だけで描くのでダンジョンごとに色が変わる
px = load("battle.png",(400,400),bright=1.35)
save_indexed(OUT/"battle.png", dither(px,MASTER_RGB,[0,3,5,7,8,14,15],0.8))
