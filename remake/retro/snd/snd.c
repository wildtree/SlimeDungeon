/* 曲と効果音を進める。曲は FM の音、効果音は SSG(X68000 は残りの FM の音)。太鼓は効果音の側の空いている音で鳴らす */
#include "snd.h"
static struct { const u8 *p, *top; u16 left, gate; u8 key, tone, vol, on; } tr[4]; static int cur = -1, want = -1; static u8 fade, bgm = 7, sev = 8;
static struct { const Seg *s; u16 wait; } q[14]; static int nq; static struct { const Seg *s; u16 t; u8 lev; } ch[N_SEC]; static u8 dk, dt, dv, dlast;
static const u8 K07[17] = {0, 0, 0, 0, 1, 1, 1, 1, 1, 2, 2, 2, 3, 3, 4, 6, 15};      /* (1-k)^0.7 を3dBきざみで。k は 1/16 */
static int att(int k) { int a = VOLT[tr[k].vol & 15] + VOLT[(bgm * 3 + 1) >> 1] + fade; return a > 127 ? 127 : a; }
void snd_init(void) { int i; for (i = 0; i < 4; i++) tr[i].p = 0; cur = want = -1; nq = 0; }
void hw_song(int n) { want = n; }
void hw_vol(int b, int s) { int i; snd_lock(); bgm = (u8)b; sev = (u8)s; for (i = 0; i < N_FM; i++) if (tr[i].on) fm_att(i, tr[i].tone, att(i)); snd_unlock(); }
void hw_se(int n) { const Seg *s = SES[n]; int i; if (!sev) return; snd_lock(); for (i = 0; i < SEN[n] && nq < LEN(q); i++) q[nq].s = s + i, q[nq++].wait = s[i].at; snd_unlock(); }
static void start(int n) { int i; for (i = 0; i < 4; i++) { if (i < N_FM) fm_off(i); tr[i].on = 0; tr[i].p = tr[i].top = n >= 0 ? SONG[n][i] : 0; tr[i].left = tr[i].gate = 0; tr[i].vol = 10; tr[i].tone = 0; } fade = 0; dk = 0; }
static void track(int i) {
    int c; if (!tr[i].p) return; if (tr[i].gate && !--tr[i].gate) { if (i < N_FM) fm_off(i); tr[i].on = 0; } if (tr[i].left) { tr[i].left--; if (tr[i].left) return; }
    for (;;) { const u8 *p = tr[i].p; c = p[0]; if (c == 255) { tr[i].p = tr[i].top; continue; } if (c == 129) { tr[i].tone = p[1]; tr[i].p = p + 2; continue; } if (c == 130) { tr[i].vol = p[1]; tr[i].p = p + 2; continue; }
        tr[i].left = (u16)(p[1] | p[2] << 8); tr[i].p = p + 3; if (c == 128) { if (tr[i].on && i < N_FM) fm_off(i); tr[i].on = 0; break; }
        if (tr[i].tone >= 6) { dk = (u8)(c < 48 ? 1 : c < 72 ? 2 : 3); dt = 0; dv = tr[i].vol; break; } if (i >= N_FM) break; fm_off(i); fm_on(i, c, tr[i].tone, att(i)); tr[i].on = 1; tr[i].gate = (u16)(tr[i].left > 4 ? tr[i].left - 2 : tr[i].left); break; } }
/* 太鼓: 効果音に使っていない、いちばん後ろの音で */
static void drum(void) {
    int c = N_SEC - 1, l; unsigned p; u8 tone; if (!dk) { if (dlast && !ch[c].s) se_off(c); dlast = 0; return; } if (ch[c].s) { dk = 0; dlast = 0; return; }
    l = 14 - (VOLT[dv & 15] >> 2) - (VOLT[(bgm * 3 + 1) >> 1] >> 2) - (fade >> 2); if (dk == 1) { static const u8 K[6] = {52, 45, 40, 36, 34, 33}; tone = 1; p = K[dt > 10 ? 5 : dt >> 1] * 64u; l -= dt / 6; if (dt > 26) dk = 0; } else if (dk == 2) { tone = 2; p = 76 * 64; l -= dt / 3; if (dt > 30) dk = 0; } else { tone = 2; p = 108 * 64; l -= 2 + dt; if (dt > 9) dk = 0; }
    if (l <= 0) dk = 0; if (!dk) { se_off(c); dlast = 0; return; } se_set(c, p, tone, l, !dt); dt++; dlast = 1; }
void snd_tick(void) {
    int i, k, b; if (want != cur) { if (cur < 0 || fade >= 48) { cur = want; start(cur); } else { fade += 2; if (!(fade & 7)) for (i = 0; i < N_FM; i++) if (tr[i].on) fm_att(i, tr[i].tone, att(i)); } }
    for (i = 0; i < 4; i++) track(i);
    for (i = 0; i < nq;) { if (q[i].wait) { q[i++].wait--; continue; }
        { const Seg *s = q[i].s; b = -1; 
#ifdef X68K
        if (s->tone == 2) b = 3; else
#endif
        for (k = 0; k < N_SEC; k++) if (!ch[k].s) { b = k; break; } if (b < 0) { u16 m = 65535u; for (k = 0; k < N_SEC; k++) if (ch[k].s->len - ch[k].t < m) m = (u16)(ch[k].s->len - ch[k].t), b = k; } ch[b].s = s; ch[b].t = 0; ch[b].lev = 255; }
        nq--; for (k = i; k < nq; k++) q[k] = q[k + 1]; }
    for (i = 0; i < N_SEC; i++) if (ch[i].s) { const Seg *s = ch[i].s; u16 t = ch[i].t; int f, l; if (t >= s->len) { ch[i].s = 0; se_off(i); continue; } f = s->len > 1 ? (int)((u32)t * 16 / s->len) : 0;
        l = 15 - ((15 - s->vol) >> 1) - K07[f] - (s->tone == 3 ? (f * 3) >> 2 : 0) - (VOLT[(sev * 3) >> 1] >> 2) - (s->tone == 2 ? 0 : 1); if (l < 0) l = 0; se_set(i, (unsigned)(s->p0 + (N)((N)s->p1 - s->p0) * t / s->len), s->tone, l, !t); ch[i].t++; }
    drum(); }
