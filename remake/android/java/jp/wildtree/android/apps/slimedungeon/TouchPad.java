package jp.wildtree.android.apps.slimedungeon;

import android.graphics.Canvas;
import android.graphics.Paint;
import android.graphics.Path;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Typeface;
import android.util.SparseIntArray;

/**
 * 画面の操作パッド。左に十字キー、右に決定と取消、その上に手帳と切替。
 * 置き方は縦画面の帯(layoutBand)と、横画面の左右の列(layoutSides)の2通り。
 * ボタンにはPC版のキーの文字も添え、ゲーム中の「Xキーで決定」「S:手帳」などの案内がそのまま通じるようにする。
 */
final class TouchPad {
    static final int UP = 0, DOWN = 1, LEFT = 2, RIGHT = 3, OK = 4, CANCEL = 5, MENU = 6, SUB = 7;
    static final int DIRS = 15;
    /** 帯の高さ(基準寸法に対する比) */
    static final float BAND = 0.70f;

    private static final int CYAN = 0x4FD2FF, ORANGE = 0xFFA040, RED = 0xFF6A6A, GRAY = 0xA8B4D8;
    private static final int[] COLOR = {CYAN, CYAN, CYAN, CYAN, ORANGE, RED, GRAY, GRAY};
    private static final String[] NAME = {"", "", "", "", "決定", "取消", "手帳", "切替"}, KEY = {"", "", "", "", "X", "Z", "S", "A"};

    private float dx, dy, dsize;                    // 十字キーの中心と大きさ
    private final float[] cx = new float[8], cy = new float[8], rad = new float[8];   // 丸ボタン(OK, CANCEL)
    private final RectF[] pill = new RectF[8];      // 横長ボタン(MENU, SUB)
    private float slop;

    private final SparseIntArray touch = new SparseIntArray();   // 指 → 押しているボタン(-1: 十字キーの中央)
    private final SparseIntArray onPad = new SparseIntArray();   // 十字キーから始まった指
    private int held, tap, pressed;
    private boolean changed;
    private final Paint p = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path path = new Path();
    private final RectF tmp = new RectF();

    // ------------------------------------------------------------ 置き場所

    /** 縦画面: 横長の帯。帯が広いときは左右の端に寄せる。 */
    void layoutBand(RectF a, float q) {
        float lx = a.left, rx = a.right - q, b = a.bottom;
        dpad(lx + 0.255f * q, b - 0.25f * q, 0.43f * q);
        round(OK, rx + 0.845f * q, b - 0.31f * q, 0.120f * q);
        round(CANCEL, rx + 0.635f * q, b - 0.15f * q, 0.100f * q);
        float w = 0.23f * q, h = 0.095f * q, y = b - 0.63f * q;
        pill(SUB, rx + 0.50f * q, y, w, h);
        pill(MENU, rx + 0.845f * q, y, w, h);
        slop = 0.02f * q;
    }

    /** 横画面: 左の列に十字キー、右の列にボタン。親指の届く、まん中より少し下に置く。 */
    void layoutSides(RectF l, RectF r, float q) {
        float h = l.height(), y = l.top + Math.min(h * 0.62f, h - 0.55f * q);
        dpad(l.centerX(), y, 0.94f * q);
        float x = r.centerX();
        round(OK, x + 0.21f * q, y - 0.17f * q, 0.255f * q);
        round(CANCEL, x - 0.25f * q, y + 0.24f * q, 0.215f * q);
        float w = 0.62f * q, ph = 0.24f * q;
        pill(MENU, x, y - 0.74f * q, w, ph);
        pill(SUB, l.centerX(), y - 0.74f * q, w, ph);
        slop = 0.03f * q;
    }

    private void dpad(float x, float y, float size) { dx = x; dy = y; dsize = size; }
    private void round(int k, float x, float y, float r) { cx[k] = x; cy[k] = y; rad[k] = r; }
    private void pill(int k, float x, float y, float w, float h) { pill[k] = new RectF(x - w / 2, y - h / 2, x + w / 2, y + h / 2); }
    Rect dpadBounds() { int h = (int) (dsize / 2); return new Rect((int) dx - h, (int) dy - h, (int) dx + h, (int) dy + h); }

    // ------------------------------------------------------------ 指

    /** 十字キーから始まった指は、少しはみ出しても離すまで十字キーのまま。ボタンの指は動いてもそのまま。 */
    void down(int id, float x, float y) {
        int k = hit(x, y);
        if (k == -2) return;
        if (k < 4) onPad.put(id, 1);
        touch.put(id, k);
        sync();
    }
    void move(int id, float x, float y) { if (onPad.get(id) == 1) { touch.put(id, dir(x, y)); sync(); } }
    void up(int id) { touch.delete(id); onPad.delete(id); sync(); }
    void releaseAll() { touch.clear(); onPad.clear(); sync(); }

    private void sync() {
        int h = 0;
        for (int i = 0; i < touch.size(); i++) if (touch.valueAt(i) >= 0) h |= 1 << touch.valueAt(i);
        int on = h & ~held;
        tap |= on; pressed |= on;
        changed |= h != held;
        held = h;
    }

    private int dir(float x, float y) {
        float a = x - dx, b = y - dy, dead = dsize * 0.09f;
        if (Math.abs(a) < dead && Math.abs(b) < dead) return -1;
        return Math.abs(a) > Math.abs(b) ? (a < 0 ? LEFT : RIGHT) : (b < 0 ? UP : DOWN);
    }

    private int hit(float x, float y) {
        for (int k = MENU; k <= SUB; k++) { tmp.set(pill[k]); tmp.inset(-slop, -slop); if (tmp.contains(x, y)) return k; }
        // 決定と取消は、近いほうを選ぶ
        float a = (float) Math.hypot(x - cx[OK], y - cy[OK]) / rad[OK], b = (float) Math.hypot(x - cx[CANCEL], y - cy[CANCEL]) / rad[CANCEL];
        if (Math.min(a, b) <= 1.25f) return a <= b ? OK : CANCEL;
        float half = dsize / 2 * 1.12f;
        return Math.abs(x - dx) <= half && Math.abs(y - dy) <= half ? dir(x, y) : -2;
    }

    /** 押されているボタン。すぐ離した指も1回は拾う。 */
    int take() { int r = held | tap; tap = 0; return r; }
    int takePressed() { int r = pressed; pressed = 0; return r; }
    boolean takeChanged() { boolean r = changed; changed = false; return r; }

    // ------------------------------------------------------------ 描画

    void draw(Canvas c) {
        if (pill[MENU] == null) return;
        float h = dsize / 2, t = dsize * 0.20f, r = dsize * 0.07f;
        path.rewind();
        path.addRoundRect(dx - t, dy - h, dx + t, dy + h, r, r, Path.Direction.CW);
        tmp.set(dx - h, dy - t, dx + h, dy + t);
        Path side = new Path();
        side.addRoundRect(tmp, r, r, Path.Direction.CW);
        path.op(side, Path.Op.UNION);
        shape(c, CYAN, false);
        for (int k = 0; k < 4; k++) {
            boolean on = (held >> k & 1) != 0;
            int sx = k == LEFT ? -1 : k == RIGHT ? 1 : 0, sy = k == UP ? -1 : k == DOWN ? 1 : 0;
            if (on) {
                float mx = dx + sx * (h + t) / 2, my = dy + sy * (h + t) / 2, e = (h - t) / 2;
                p.setStyle(Paint.Style.FILL); p.setColor(argb(CYAN, 150));
                tmp.set(mx - (sx != 0 ? e : t), my - (sy != 0 ? e : t), mx + (sx != 0 ? e : t), my + (sy != 0 ? e : t));
                c.drawRoundRect(tmp, r, r, p);
            }
            float ax = dx + sx * h * 0.82f, ay = dy + sy * h * 0.82f, w = dsize * 0.085f;
            path.rewind();
            path.moveTo(ax, ay);
            path.lineTo(ax - sx * w * 1.3f + sy * w, ay - sy * w * 1.3f + sx * w);
            path.lineTo(ax - sx * w * 1.3f - sy * w, ay - sy * w * 1.3f - sx * w);
            path.close();
            p.setStyle(Paint.Style.FILL); p.setColor(argb(on ? 0xFFFFFF : CYAN, on ? 255 : 190));
            c.drawPath(path, p);
        }
        for (int k = OK; k <= SUB; k++) {
            boolean on = (held >> k & 1) != 0;
            path.rewind();
            if (k <= CANCEL) {
                path.addCircle(cx[k], cy[k], rad[k], Path.Direction.CW);
                shape(c, COLOR[k], on);
                label(c, NAME[k], cx[k], cy[k] - rad[k] * 0.12f, rad[k] * 0.56f, on ? 0x101620 : COLOR[k]);
                label(c, KEY[k], cx[k], cy[k] + rad[k] * 0.52f, rad[k] * 0.34f, on ? 0x101620 : 0xC8D0E8);
            } else {
                RectF b = pill[k];
                path.addRoundRect(b, b.height() / 2, b.height() / 2, Path.Direction.CW);
                shape(c, COLOR[k], on);
                label(c, NAME[k] + " " + KEY[k], b.centerX(), b.centerY(), b.height() * 0.46f, on ? 0x101620 : 0xD8E0F4);
            }
        }
    }

    private void shape(Canvas c, int col, boolean on) {
        p.setStyle(Paint.Style.FILL); p.setColor(on ? argb(col, 220) : argb(0x161A2C, 235));
        c.drawPath(path, p);
        p.setStyle(Paint.Style.STROKE); p.setStrokeWidth(Math.max(2, dsize * 0.012f)); p.setColor(argb(col, on ? 255 : 170));
        c.drawPath(path, p);
    }

    private void label(Canvas c, String s, float x, float y, float size, int col) {
        p.setStyle(Paint.Style.FILL); p.setColor(argb(col, 255)); p.setTextSize(size); p.setTextAlign(Paint.Align.CENTER); p.setTypeface(Typeface.DEFAULT_BOLD);
        c.drawText(s, x, y - (p.ascent() + p.descent()) / 2, p);
    }

    private static int argb(int rgb, int a) { return a << 24 | rgb; }
}
