"""art/ のPNGと東雲フォントを core/assets/*.bin にまとめる。PNGを描き直したらこれだけ実行すればよい。"""
import gzip, struct, pathlib, numpy as np
from PIL import Image
from palette import *
R=pathlib.Path(__file__).resolve().parent.parent; A=R/"core/assets"
def glyphs(n):
    d={};code=None;bm=None
    for l in gzip.open(R/f"art/font/{n}.bdf.gz","rt",encoding="latin1"):
        if l.startswith("ENCODING"): code=int(l.split()[1])
        elif l.startswith("BITMAP"): bm=[]
        elif l.startswith("ENDCHAR"):
            if bm is not None: d[code]=bm
            bm=None
        elif bm is not None: bm.append(l.strip())
    return d
def font(kan,asc,h,out):
    half=glyphs(asc); full=glyphs(kan); g={}
    for c,b in full.items():
        try: u=bytes([(c>>8)|0x80,(c&255)|0x80]).decode("euc_jp")
        except UnicodeDecodeError: continue
        if len(u)==1: g[ord(u)]=b
    for a,b in((0xFF5E,0x301C),(0x2212,0x2212),(0xFF0D,0x2212),(0x2015,0x2015),(0x2014,0x2015)):
        if b in g: g[a]=g[b]
    codes=sorted(g); o=struct.pack("<HH",len(codes),h)
    for c in range(32,127):
        o+=bytes(int(x[:2],16) for x in half[c])
    o+=b"".join(struct.pack("<H",c) for c in codes)
    for c in codes: 
        for r in g[c]: o+=bytes.fromhex(r.ljust(4,"0")[:4])
    (A/out).write_bytes(o); print(out,len(codes),len(o))
font("shnmk16","shnm8x16r",16,"font16.bin"); font("shnmk12","shnm6x12r",12,"font12.bin")
ent=[];blob=b""
for f in sorted(list((R/"art").glob("pic/*.png"))+list((R/"art").glob("slime/*.png"))+list((R/"art").glob("map/*.png"))+list((R/"art").glob("icon/*.png")),key=lambda p:p.stem.encode()):
    im=Image.open(f); pic=f.parent.name=="pic"
    if im.mode=="P": a=np.asarray(im).copy(); pal=im.getpalette()[:48]
    else:            # 外部エディタでRGBAに変わっていても受け付ける(共通パレットの最も近い色へ)
        assert not pic, f"{f}: 一枚絵はインデックスカラーで保存してください"
        q=np.asarray(im.convert("RGBA")).astype(int); d=((q[:,:,None,:3]-np.array(MASTER_RGB)[None,None])**2).sum(3); a=d.argmin(2); a[q[...,3]<128]=CLEAR
        a[(q[...,:3]==np.array(CLEAR_RGB)).all(2)]=CLEAR
    off=len(blob)
    if pic: blob+=bytes(v//17 for v in pal)+bytes(((a[:,0::2]<<4)|a[:,1::2]).astype(np.uint8).tobytes())
    else: blob+=a.astype(np.uint8).tobytes()
    ent.append((f.stem.encode().ljust(12,b"\0"),im.width,im.height,int(pic),off))
o=struct.pack("<H",len(ent))+b"".join(struct.pack("<12sHHBI",*e) for e in ent)+blob
(A/"gfx.bin").write_bytes(o); print("gfx.bin",len(ent),len(o))
(A/"master.pal").write_bytes(bytes(int(c,16) for h in MASTER for c in h))
