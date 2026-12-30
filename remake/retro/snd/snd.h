/* 演奏。1/200秒ごとの割り込みから snd_tick を呼ぶ。音を出す所は機械ごと */
#ifndef SND_H
#define SND_H
#include "sys.h"
void snd_init(void); void snd_tick(void);
/* 機械の側 */
#ifdef X68K
#define N_FM 4
#define N_SEC 4
#else
#define N_FM 3
#define N_SEC 3
#endif
void fm_on(int ch, int key, int tone, int att); void fm_off(int ch); void fm_att(int ch, int tone, int att);   /* att: 0.75dB 単位で下げる量 */
void se_set(int ch, unsigned pitch, int tone, int lev, int start); void se_off(int ch);        /* lev 0-15(3dBきざみ) */
void snd_lock(void); void snd_unlock(void);
#endif
