"""シフトJIS への変換。機械の漢字ROMにある字(JIS第1・第2水準)だけを使う"""
import struct
FIX = {'〜': '～', '−': '－', '—': '―', '‖': '∥', '¢': '￠', '£': '￡', '¬': '￢'}
def _b(c): return FIX.get(c, c).encode('cp932')
def ok(c):
    if 32 <= ord(c) < 127: return True
    try: b = _b(c)
    except UnicodeEncodeError: return False
    return len(b) == 2 and not (0x85 <= b[0] <= 0x87 or b[0] >= 0xEB)
def enc(c): b = _b(c); return b[0] << 8 | b[1] if len(b) == 2 else b[0]
def sj(s):
    bad = [c for c in s if c != '\n' and not ok(c)]
    if bad: raise ValueError('使えない文字: ' + ''.join(sorted(set(bad))))
    return b''.join(_b(c) for c in s)
def glyph12(f, ch):
    n = struct.unpack('<H', f[:2])[0]; tb = 4 + 95 * 12; lo, hi = 0, n; u = ord(ch)
    while lo < hi:
        m = (lo + hi) // 2; k = struct.unpack('<H', f[tb + m * 2:tb + m * 2 + 2])[0]
        if k == u: o = tb + n * 2 + m * 24; return f[o:o + 24]
        if k < u: lo = m + 1
        else: hi = m
