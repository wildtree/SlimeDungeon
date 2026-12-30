/* LZSS の圧縮(PC側)。旗1バイトに8個ずつ。1:そのまま1バイト 0:2バイト(距離12ビット・長さ4ビット+3、長さ15なら続く1バイトを足す)
   使い方: lz 塊の大きさ < 元 > 先   先頭から塊ごとに独立。塊の前に圧縮後の長さ(2バイト) */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#define W 4095
static unsigned char in[1<<20], out[1<<20];
int main(int c, char **v) {
    int bs = atoi(v[1]), n = fread(in, 1, sizeof in, stdin), s;
    for (s = 0; s < n; s += bs) {
        int m = n - s < bs ? n - s : bs, i, j, o = 0; unsigned char *b = in + s;
        static int cost[70000], ln[70000], ds[70000], head[65536], prev[70000];
        static int L[70000], D[70000];
        memset(head, -1, sizeof head);
        for (i = 0; i < m; i++) { L[i] = 0; if (i + 2 < m) { int h = (b[i] | b[i+1] << 8) ^ b[i+2] * 2654; h &= 65535; for (j = head[h]; j >= 0 && i - j <= W; j = prev[j]) { int k = 0; while (i + k < m && k < 273 && b[i+k] == b[j+k]) k++; if (k > L[i]) { L[i] = k; D[i] = i - j; } } prev[i] = head[h]; head[h] = i; } }
        cost[m] = 0;
        for (i = m - 1; i >= 0; i--) { cost[i] = cost[i+1] + 9; ln[i] = 1; for (j = 3; j <= L[i]; j++) { int k = cost[i+j] + (j >= 18 ? 25 : 17); if (k < cost[i]) { cost[i] = k; ln[i] = j; ds[i] = D[i]; } } }
        { int fp = 0, bit = 8; for (i = 0; i < m; i += ln[i]) { if (bit == 8) { fp = o++; out[fp] = 0; bit = 0; } if (ln[i] == 1) { out[fp] |= 1 << bit; out[o++] = b[i]; } else { int l = ln[i] - 3; if (l > 15) l = 15; out[o++] = ds[i] & 255; out[o++] = (ds[i] >> 8) << 4 | l; if (l == 15) out[o++] = ln[i] - 18; } bit++; } }
        putchar(o & 255); putchar(o >> 8); fwrite(out, 1, o, stdout);
    }
    return 0;
}
