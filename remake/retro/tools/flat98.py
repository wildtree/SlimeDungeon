"""Open Watcom の作った EXE を、0100:0000 に置く平らな像にする。先頭の1段落は入口への飛び先。
使い方: flat98.py 元.exe 先.bin"""
import struct, sys
d = open(sys.argv[1], 'rb').read(); m = struct.unpack('<14H', d[:28]); assert d[:2] == b'MZ'; size = m[2] * 512 - (512 - m[1] if m[1] else 0); hdr = m[4] * 16; b = bytearray(d[hdr:size]); BASE = 0x101
for i in range(m[3]):
    o, s = struct.unpack('<HH', d[m[12] + i * 4:m[12] + i * 4 + 4]); a = s * 16 + o; b[a:a + 2] = struct.pack('<H', (struct.unpack('<H', b[a:a + 2])[0] + BASE) & 0xFFFF)
b += bytes(m[5] * 16); j = b'\xea' + struct.pack('<HH', m[10], m[11] + BASE); open(sys.argv[2], 'wb').write(j.ljust(16, b'\0') + b); print(f'本体 {len(b) // 1024 + 1}KB(中身 {(size - hdr) // 1024}KB)')
