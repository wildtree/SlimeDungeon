"""曲(MML)を、演奏の割り込み(200Hz)が読む列にする。
列: 0-127 音の高さ(MIDI番号)+長さ2バイト / 128 休み+長さ2バイト / 129 音色 / 130 音量 / 255 おわり(はじめへ)"""
import re
from fractions import Fraction as F
HZ = 200
def parse(s):
    while '[' in s: s = re.sub(r'\[([^\[\]]*)\](\d*)', lambda m: (m[1] + ' ') * max(1, int(m[2] or 1)), s, count=1)
    t, tempo, o, l, v, tone, tie, out = F(0), 120, 4, (4, 0), 10, 0, False, []; i = 0
    def num():
        nonlocal i
        m = re.match(r'\d+', s[i:])
        if not m: return None
        i += len(m[0]); return int(m[0])
    def dots():
        nonlocal i; d = 0
        while i < len(s) and s[i] == '.': d += 1; i += 1
        return d
    while i < len(s):
        x = s[i]; i += 1
        if x == ' ': continue
        if x == 'T': tempo = num()
        elif x == 'O': o = num()
        elif x == 'V': v = num()
        elif x == '@': tone = num()
        elif x == '<': o -= 1
        elif x == '>': o += 1
        elif x == '&': tie = True
        elif x == 'L': n = num(); l = (n, dots())
        elif x in 'ABCDEFGR':
            k = 0 if x == 'R' else [9, 11, 0, 2, 4, 5, 7][ord(x) - 65]
            while i < len(s) and s[i] in '+-': k += 1 if s[i] == '+' else -1; i += 1
            n = num(); d = l[1] if n is None else 0; n = n or l[0]; d += dots(); a = b = F(240, tempo * n)
            for _ in range(d): b /= 2; a += b
            key = o * 12 + 12 + k
            if x != 'R':
                if tie and out and out[-1][2] == key: out[-1][1] += a
                else: out.append([t, a, key, v, tone])
            tie = False; t += a
        else: raise ValueError(x)
    return out, t
def song(ts):
    v = [parse(t) for t in ts]; full = max(t for _, t in v); r = []
    for ns, t in v:
        k = round(full / t); e = []; now = 0; vol = tone = -1; R = lambda x: int(x * HZ + F(1, 2))
        def add(c, n):
            while n > 0: q = min(n, 65535); e.extend((c, q & 255, q >> 8)); n -= q
        for z in range(k):
            for at, ln, key, vo, to in ns:
                a, b = R(at + t * z), R(at + ln + t * z); add(128, a - now)
                if to != tone: e.extend((129, to)); tone = to
                if vo != vol: e.extend((130, vo)); vol = vo
                add(key, b - a); now = b
        add(128, R(full) - now); r.append(e + [255])
    return r
