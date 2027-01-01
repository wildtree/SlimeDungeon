"""ディスクイメージを作る(2HD 1.2MB: 1024バイトx8x2x77、FAT12)。.hdm も .xdf も中身は同じ並び。
使い方: mkdisk.py prog 先 起動.bin 本体.bin art.bin [be] [ライセンス文.txt]
        mkdisk.py user 先 [記録.sav ...]           Rust 版の記録を1番から順に入れることもできる
        mkdisk.py scn 先 シナリオ.slsc ...
        mkdisk.py save 先.sav ユーザ.hdm 番号       ユーザディスクから Rust 版の記録を取り出す"""
import struct, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); import form
SEC, N, BANK = 1024, 1232, 48
BPB = struct.pack('<HBHBHHBHHHI', 1024, 1, 1, 2, 192, N, 0xFE, 2, 8, 2, 0)
def fat12(files, boot=b''):
    d = bytearray(SEC * N); d[:len(boot)] = boot
    if not boot: d[:3] = b'\xeb\x1c\x90'; d[3:11] = b'SLIME2  '; d[11:11 + len(BPB)] = BPB; d[30:32] = b'\xeb\xfe'
    fat = [0xFFE, 0xFFF] + [0] * (N - 11); c = 2; root = bytearray()
    for name, b in files:
        k = max(1, -(-len(b) // SEC)); assert c + k <= N - 9, f'ディスクに入りきりません({name})'
        for i in range(k): fat[c + i] = c + i + 1 if i < k - 1 else 0xFFF
        d[(9 + c) * SEC:(9 + c) * SEC + len(b)] = b; a, e = (name.split('.') + [''])[:2]
        root += a.ljust(8).encode() + e.ljust(3).encode() + b'\x20' + bytes(10) + struct.pack('<HHHI', 0, 0x21, c, len(b)); c += k
    f = bytearray(2 * SEC)
    for i, v in enumerate(fat): o = i * 3 // 2; w = struct.unpack('<H', f[o:o + 2])[0] | (v << 4 if i & 1 else v); f[o:o + 2] = struct.pack('<H', w)
    d[SEC:3 * SEC] = d[3 * SEC:5 * SEC] = f; assert len(root) <= 192 * 32; d[5 * SEC:5 * SEC + len(root)] = root; return bytes(d), c
def bank(sav, seq=1):
    b = form.save(sav, False)[10:]; assert len(b) <= (BANK - 1) * SEC; r = form.C(b, False); n = struct.unpack('<H', b[:2])[0]; p = 2 + n; v = struct.unpack('<14i', b[p + 2:p + 58]); rank = struct.unpack('<I', b[p + 58:p + 62])[0]; rest = b[p + 62:]
    # 冒険の回数は、うしろの方にある。並びをたどって探す
    dives = 0
    class K(form.C): pass
    k = K(b, False); T = form.PLAYER[1]; pos = None
    for i, (_, t) in enumerate(T):
        if i == len(T) - 2: pos = k.p; break
        k.p0 = k.p; walk16(k, t)
    dives = struct.unpack('<i', b[pos + 8 + form.NT + 1 + 8:pos + 8 + form.NT + 1 + 12])[0]
    h = bytearray(SEC); h[:6] = b'SDSV' + struct.pack('<H', seq); h[8:16] = struct.pack('<II', len(b), form.fsum(b)); h[16:16 + n] = b[2:2 + n]; h[50] = b[p + 1]; h[51] = rank; h[52:68] = struct.pack('<4i', v[0], v[12], dives, v[11]); h[80:84] = struct.pack('<I', form.fsum(h[:80])); return bytes(h) + b
def walk16(k, t):    # 読みとばす(文字はそのまま)
    if t == 's' or t == 'sealed': k.raw(struct.unpack('<H', k.raw(2))[0])
    elif isinstance(t, str): k.raw(struct.calcsize('<' + t))
    elif t[0] == 'o': [walk16(k, x) for _, x in t[1]]
    elif t[0] == 'opt': k.raw(1)[0] and walk16(k, t[1])
    else: [walk16(k, t[1]) for _ in range(struct.unpack('<H', k.raw(2))[0])]
def user(saves=()):
    b = bytearray((1 + 6 * BANK) * SEC); b[:4] = b'SDOP'; b[8:11] = bytes([1, 7, 8])
    for i, s in enumerate(saves): x = bank(s); o = (1 + i * 2 * BANK) * SEC; b[o:o + len(x)] = x
    return fat12([('SAVE.DAT', bytes(b))])[0]
def scn(files):
    out, tot = [], 0; assert 0 < len(files) <= 32, 'シナリオは1枚に32個までです'
    for i, p in enumerate(files): b = form.conv(form.unseal(open(p, 'rb').read()), form.SCN, False); tot += len(b); out.append((f'{i + 1:02}.SLJ', b'SLJ1' + struct.pack('<I', form.fsum(b)) + b))
    assert tot <= 60000, f'1枚のシナリオの合計が大きすぎます({tot}バイト。60000バイトまで)。ディスクを分けてください'; return fat12(out)[0]
if __name__ == '__main__':
    k, o, a = sys.argv[1], sys.argv[2], sys.argv[3:]; R = lambda p: open(p, 'rb').read()
    if k == 'prog':
        d, c = fat12([('SLIME.SYS', R(a[1])), ('ART.BIN', R(a[2]))] + [('LICENSE.TXT', open(p, encoding='utf-8').read().replace('\n', '\r\n').encode('cp932', 'replace')) for p in a[3:] if p != 'be'], R(a[0])); d = bytearray(d); d[11:11 + len(BPB)] = BPB; t = d[:1024].find(b'SLJB'); cnt = -(-len(R(a[1])) // SEC)
        if t >= 0: d[t + 4:t + 10] = struct.pack('<HHH' if 'be' not in a[3:] else '>HHH', 11, cnt, 11 + cnt)       # 起動の手つづきに、読む場所を教える
        print(f'{o}: 空き {(N - 9 - c)}KB')
    elif k == 'user': d = user([R(x) for x in a])
    elif k == 'scn': d = scn(a)
    elif k == 'save':
        u = R(a[0]); base = 11 * SEC; s = int(a[1]) - 1; best = None
        for b in (0, 1):
            h = u[base + (1 + (s * 2 + b) * BANK) * SEC:][:BANK * SEC]
            if h[:4] == b'SDSV' and form.fsum(h[:80]) == struct.unpack('<I', h[80:84])[0] and (best is None or (struct.unpack('<H', h[4:6])[0] - best[0]) & 0xFFFF < 0x8000): n = struct.unpack('<I', h[8:12])[0]; best = struct.unpack('<H', h[4:6])[0], h[SEC:SEC + n]
        assert best, '記録がありません'; d = form.save(b'SLD2\x02\0' + bytes(4) + best[1], True)
    open(o, 'wb').write(d)
