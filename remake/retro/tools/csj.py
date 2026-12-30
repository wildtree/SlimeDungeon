"""C の元(UTF-8)を、文字列だけシフトJISの8進表記にした C に変える。古いコンパイラと、2バイト目が \\ になる字のため。
使い方: csj.py 元 先"""
import re, sys, os
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__))); from sj import sj
def conv(t):
    o, i = [], 0
    while i < len(t):
        if t.startswith('/*', i): j = t.index('*/', i) + 2; o.append('\n' * t.count('\n', i, j) or ' '); i = j
        elif t.startswith('//', i): j = t.find('\n', i); i = len(t) if j < 0 else j
        elif t[i] in '"\'':
            q = t[i]; j = i + 1
            while t[j] != q: j += 2 if t[j] == '\\' else 1
            o.append(re.sub(r'[^\x00-\x7f]+', lambda m: ''.join('\\%03o' % b for b in sj(m[0])), t[i:j + 1])); i = j + 1
        else: o.append(t[i]); i += 1
    s = ''.join(o)
    assert s.isascii(), [c for c in s if ord(c) > 127][:9]
    return s
if __name__ == '__main__': s = conv(open(sys.argv[1], encoding='utf-8').read()); open(sys.argv[2], 'w', newline='\n').write(s)
