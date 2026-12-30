"""16色パレットの定義。すべて4096色(RGB各4bit)から選ぶ。"""
import numpy as np
# 0黒 1紺(UI) 2灰 3環境暗 4白 5暗赤 6赤 7橙 8金 9暗緑 10緑 11暗青 12青 13紫 14環境中 15環境明
MASTER = ["000","114","778","332","fff","721","d33","f94","fe6","163","4c5","238","49f","94c","654","986"]
UI_FIXED = {0:"000",1:"114",2:"778",4:"fff",6:"d33",8:"fe6"}   # 絵の画面でも固定の色
CLEAR = 16
CLEAR_RGB = (255,0,255)

def rgb(h): return tuple(int(c,16)*17 for c in h)
MASTER_RGB = [rgb(h) for h in MASTER]

def save_indexed(path, a, pal=MASTER_RGB):
    from PIL import Image
    im = Image.fromarray(a.astype(np.uint8), "P")
    flat = [v for c in list(pal)+[CLEAR_RGB] for v in c]
    im.putpalette(flat + [0]*(768-len(flat)))
    im.save(path, **({"transparency":CLEAR} if (a==CLEAR).any() else {}))
