"""Google Play に載せる絵を作る(Pillowだけ使う)。出力: packaging/play/ の icon-512.png と feature-1024x500.png
スクリーンショットは実際のアプリを撮ったもの(撮り方は packaging/play/README.md)。"""
import gzip, pathlib
from PIL import Image, ImageChops, ImageDraw, ImageFilter
R = pathlib.Path(__file__).resolve().parent.parent; O = R / "packaging/play"; O.mkdir(parents=True, exist_ok=True)
def up(im, k): return im.resize((im.width * k, im.height * k), Image.NEAREST)

# アイコン。角はPlay側が丸めるので、四角いまま端まで塗る
src = Image.open(R / "android/res/drawable-nodpi/ic_slime.png").convert("RGBA"); src = src.crop(src.getbbox())
dot = src.resize((src.width // 4, src.height // 4), Image.NEAREST)
ic = Image.new("RGBA", (512, 512), (0x1A, 0x24, 0x50, 255)); k = 380 / dot.width; s = up(dot, 16).resize((380, round(dot.height * k)), Image.LANCZOS)
ic.alpha_composite(s, ((512 - s.width) // 2, (512 - s.height) // 2)); ic.save(O / "icon-512.png", optimize=True)

# 見出しの絵。題名の画面を2倍にして切り出し、スライムと日本語の題を置く
def text(t):
    """東雲フォント(16ドット)で書いた白黒の絵"""
    g = {}; code = None
    for l in gzip.open(R / "art/font/shnmk16.bdf.gz", "rt", encoding="latin-1"):
        l = l.strip()
        if l.startswith("ENCODING"): code = int(l.split()[1])
        elif l == "BITMAP": rows = []; g[code] = rows
        elif l == "ENDCHAR": code = None
        elif code in g: g[code].append(int(l, 16))
    im = Image.new("L", (16 * len(t), 16))
    for i, c in enumerate(t):
        e = c.encode("euc_jp"); rows = g[(e[0] & 127) << 8 | e[1] & 127]
        for y, r in enumerate(rows):
            for x in range(16):
                if r >> (15 - x) & 1: im.putpixel((i * 16 + x, y), 255)
    return im
f = up(Image.open(R / "art/pic/title.png").convert("RGB"), 2).crop((128, 0, 1152, 500)).convert("RGBA")
# 下を少し沈めて、手前のものを見やすく
g = Image.new("L", (1, 500)); [g.putpixel((0, y), max(0, min(190, (y - 250) * 190 // 200))) for y in range(500)]
f.alpha_composite(Image.merge("RGBA", [Image.new("L", f.size, v) for v in (0x0A, 0x12, 0x2A)] + [g.resize(f.size)]))
# 左右の端も沈めて、切れて写る紋章を目立たなくする
e = Image.new("L", (1024, 1)); [e.putpixel((x, 0), max(0, min(255, 330 - min(x, 1023 - x) * 330 // 150))) for x in range(1024)]
f.alpha_composite(Image.merge("RGBA", [Image.new("L", f.size, v) for v in (0x0A, 0x12, 0x2A)] + [e.resize(f.size)]))
def put(im, cx, bottom, edge=4):
    """暗いふちを付けて置く"""
    p = Image.new("RGBA", (im.width + edge * 4, im.height + edge * 4)); p.alpha_composite(im, (edge * 2, edge * 2)); a = p.getchannel("A")
    b = Image.new("RGBA", p.size, (0x08, 0x0C, 0x1C, 255)); b.putalpha(a.filter(ImageFilter.MaxFilter(edge * 2 + 1))); b.alpha_composite(p); f.alpha_composite(b, (round(cx - b.width / 2), round(bottom - b.height + edge * 2)))
def slime(n):
    i = Image.open(R / f"art/slime/{n}.png"); i = i.convert("RGBA"); return i.crop(i.getbbox())
for n, x in (("s02", 150), ("s01", 330), ("s00", 512), ("s03", 694), ("s08", 874)): put(up(slime(n), 2), x, 406)
t = text("スライムダンジョン"); t = up(ImageChops.lighter(t, ImageChops.offset(t, 1, 0)), 4); c = Image.new("RGBA", t.size, (0xFF, 0xEE, 0x66, 255)); c.putalpha(t); put(c, 512, 486)
f.convert("RGB").save(O / "feature-1024x500.png", optimize=True)
