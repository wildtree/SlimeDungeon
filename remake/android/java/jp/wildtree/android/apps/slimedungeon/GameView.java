package jp.wildtree.android.apps.slimedungeon;

import android.graphics.Bitmap;
import android.graphics.BitmapFactory;
import android.graphics.BitmapShader;
import android.graphics.Canvas;
import android.graphics.Insets;
import android.graphics.Matrix;
import android.graphics.Paint;
import android.graphics.Rect;
import android.graphics.RectF;
import android.graphics.Shader;
import android.os.Build;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.Surface;
import android.view.SurfaceHolder;
import android.view.SurfaceView;
import android.view.WindowInsets;
import android.widget.Toast;

import java.nio.ByteBuffer;
import java.util.Collections;

/**
 * ゲームの画面と操作パッド。
 * 縦画面: 上にゲーム、下にパッド。横画面: まん中にゲーム、左右の列にパッドを分ける。
 * 折りたたみを広げたときのような正方形に近い画面では、横長でも、ゲームが大きくなるなら上下に分ける。
 * 半開きで机に置いたときは、折り目から上をゲーム、下をパッドにする。
 */
final class GameView extends SurfaceView implements SurfaceHolder.Callback {
    static final int W = 640, H = 400;
    private static final long TICK = 16_666_667L;
    /** 横画面で左右それぞれに取る幅の下限(親指で押せる大きさ)と、縦画面のパッドの上限 */
    private static final float SIDE_DP = 136, PAD_MAX_DP = 460;
    /** 横長の画面を上下に分けるときのパッドの基準寸法 */
    private static final float STACK_DP = 330;

    private final MainActivity act;
    private final TouchPad pad = new TouchPad();
    private final RectF screen = new RectF();
    private final Rect safe = new Rect();
    private Rect fold;                              // 半開きの横の折り目(ウィンドウの座標)。なければ null
    private final Paint smooth = new Paint(Paint.FILTER_BITMAP_FLAG);
    private final Paint wall = new Paint(), frame = new Paint(Paint.ANTI_ALIAS_FLAG);     // 余白の石壁と、画面のふち
    private final BitmapShader stones;
    private final Object lock = new Object();       // 置き場所と入力を守る
    private int vw, vh, scale = 1;
    private int keyHeld, keyTap, stick;             // 外付けの機器から
    private boolean relayout = true, dirty = true;
    private boolean resumed, surface;
    private Loop loop;

    GameView(MainActivity a) {
        super(a);
        act = a;
        BitmapFactory.Options raw = new BitmapFactory.Options();
        raw.inScaled = false;
        stones = new BitmapShader(BitmapFactory.decodeResource(getResources(), a.getResources().getIdentifier("wall", "drawable", GameView.class.getPackage().getName()), raw), Shader.TileMode.REPEAT, Shader.TileMode.REPEAT);
        wall.setShader(stones);
        frame.setStyle(Paint.Style.STROKE);
        frame.setColor(0xFF39447A);
        setFocusable(true);
        setFocusableInTouchMode(true);
        getHolder().addCallback(this);
    }

    // ------------------------------------------------------------ 置き場所

    @Override
    @SuppressWarnings("deprecation")
    public WindowInsets onApplyWindowInsets(WindowInsets in) {
        synchronized (lock) {
            if (Build.VERSION.SDK_INT >= 30) {
                Insets i = in.getInsets(WindowInsets.Type.systemBars() | WindowInsets.Type.displayCutout());
                safe.set(i.left, i.top, i.right, i.bottom);
            } else {
                safe.set(in.getSystemWindowInsetLeft(), in.getSystemWindowInsetTop(), in.getSystemWindowInsetRight(), in.getSystemWindowInsetBottom());
            }
            relayout = true;
        }
        post(this::place);
        return in;
    }

    /** 折り目が変わった(null: 平らか、折り目がない) */
    void fold(Rect at) {
        int[] o = new int[2];
        getLocationInWindow(o);
        if (at != null) at.offset(-o[0], -o[1]);
        synchronized (lock) {
            if (java.util.Objects.equals(fold, at)) return;
            fold = at;
            relayout = true;
            pad.releaseAll();       // 並びが変わるので、触れたままの指は無効にする
        }
        place();
    }

    /** ゲームを (l,t)-(r,b) のまん中に、はみ出さない大きさで置く。返り値は倍率 */
    private float fit(float l, float t, float r, float b) {
        float s = Math.max(1, Math.min((r - l) / W, (b - t) / H) * W) / W, x = (l + r - s * W) / 2, y = (t + b - s * H) / 2;
        screen.set(x, y, x + s * W, y + s * H);
        return s;
    }

    private void place() {
        Rect dpad;
        synchronized (lock) {
            relayout = false;
            dirty = true;
            if (vw == 0 || vh == 0) return;
            float dp = getResources().getDisplayMetrics().density;
            float l = safe.left, t = safe.top, r = vw - safe.right, b = vh - safe.bottom, w = r - l, h = b - t, s;
            float side = Math.min(SIDE_DP * dp, w * 0.22f), stack = Math.min(STACK_DP * dp, w * 0.6f);
            boolean half = fold != null && fold.top - t >= h * 0.25f && b - fold.bottom >= h * 0.25f;
            // 上下に分けたときと左右に分けたときの、ゲームの倍率をくらべる
            boolean over = Math.min(w / W, (h - stack * TouchPad.BAND) / H) > Math.min(h / H, (w - side * 2) / W) * 1.05f;
            if (half) {
                s = fit(l, t, r, fold.top);
                float room = b - fold.bottom, q = Math.min(Math.min(w, PAD_MAX_DP * dp), room / TouchPad.BAND), band = q * TouchPad.BAND;
                float bottom = b - (room - band) / 2;
                pad.layoutBand(new RectF(l, bottom - band, r, bottom), q);
            } else if (h < w && over) {
                float band = stack * TouchPad.BAND;
                s = fit(l, t, r, b - band);
                pad.layoutBand(new RectF(l, b - band, r, b), stack);
            } else if (h >= w) {
                float q = Math.min(Math.min(w, PAD_MAX_DP * dp), Math.max(1, h - w * H / W) / TouchPad.BAND);
                q = Math.max(q, Math.min(w, PAD_MAX_DP * dp) * 0.6f);
                float band = q * TouchPad.BAND;
                s = Math.min(w / W, Math.max(1, h - band) / H);
                // 余った高さは上下に分け、パッドを少し持ち上げる(指が画面の下端に寄りすぎないように)
                float spare = Math.max(0, h - band - s * H);
                float top = t + spare * 0.35f, padBottom = b - Math.min(spare * 0.25f, 48 * dp);
                screen.set(l + (w - s * W) / 2, top, l + (w + s * W) / 2, top + s * H);
                pad.layoutBand(new RectF(l, padBottom - band, r, padBottom), q);
            } else {
                s = Math.min(h / H, (w - side * 2) / W);
                side = (w - s * W) / 2;
                screen.set(l + side, t + (h - s * H) / 2, r - side, t + (h + s * H) / 2);
                float q = Math.min(side, 190 * dp);
                pad.layoutSides(new RectF(l, t, l + side, b), new RectF(r - side, t, r, b), q);
            }
            // 整数倍に広げてからなめらかに縮めると、半端な倍率でも画素の大きさがそろって見える
            scale = Math.max(1, Math.min(4, (int) Math.ceil(s - 0.01f)));
            Matrix m = new Matrix();
            float k = Math.max(1, Math.round(1.5f * dp));       // 整数倍で敷く
            m.setScale(k, k);
            stones.setLocalMatrix(m);
            wall.setShader(stones);
            frame.setStrokeWidth(2 * dp);
            dpad = pad.dpadBounds();
        }
        // 十字キーを左へすべらせても「戻る」にならないようにする
        if (Build.VERSION.SDK_INT >= 29) setSystemGestureExclusionRects(Collections.singletonList(dpad));
    }

    @Override public void surfaceCreated(SurfaceHolder h) { }

    @Override
    public void surfaceChanged(SurfaceHolder h, int f, int w, int hh) {
        stop();
        synchronized (lock) { vw = w; vh = hh; }
        pad.releaseAll();
        place();
        surface = true;
        startIfReady();
    }

    @Override public void surfaceDestroyed(SurfaceHolder h) { surface = false; stop(); }

    void resume() { resumed = true; startIfReady(); }
    void pause() { resumed = false; stop(); releaseAll(); }

    private void startIfReady() {
        if (!resumed || !surface || loop != null) return;
        loop = new Loop();
        loop.start();
    }

    private void stop() {
        Loop l = loop;
        loop = null;
        if (l == null) return;
        l.run = false;
        boolean again = false;
        while (true) { try { l.join(); break; } catch (InterruptedException e) { again = true; } }
        if (again) Thread.currentThread().interrupt();
    }

    // ------------------------------------------------------------ 入力

    void key(int k, boolean down) {
        synchronized (lock) { if (down) { keyHeld |= 1 << k; keyTap |= 1 << k; } else keyHeld &= ~(1 << k); }
    }
    void stick(int bits) { synchronized (lock) { stick = bits; } }
    void releaseAll() { synchronized (lock) { keyHeld = keyTap = stick = 0; pad.releaseAll(); dirty = true; } }

    @Override
    public boolean onTouchEvent(MotionEvent e) {
        int feel;
        synchronized (lock) {
            int i = e.getActionIndex();
            switch (e.getActionMasked()) {
                case MotionEvent.ACTION_DOWN: pad.releaseAll(); pad.down(e.getPointerId(i), e.getX(i), e.getY(i)); break;
                case MotionEvent.ACTION_POINTER_DOWN: pad.down(e.getPointerId(i), e.getX(i), e.getY(i)); break;
                case MotionEvent.ACTION_MOVE: for (int k = 0; k < e.getPointerCount(); k++) pad.move(e.getPointerId(k), e.getX(k), e.getY(k)); break;
                case MotionEvent.ACTION_POINTER_UP: pad.up(e.getPointerId(i)); break;
                case MotionEvent.ACTION_UP: case MotionEvent.ACTION_CANCEL: pad.releaseAll(); break;
                default: return true;
            }
            feel = pad.takePressed();
            dirty |= pad.takeChanged();
        }
        // 押した手ごたえ。端末の「タップ時の振動」がオフなら鳴らない
        // (CLOCK_TICK はとても弱く、まったく震えない端末もあるので、十字キーもボタンと同じにする)
        if (feel != 0) performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY);
        return true;
    }

    // ------------------------------------------------------------ 毎秒60回

    private final class Loop extends Thread {
        volatile boolean run = true;
        private Bitmap bmp;
        private ByteBuffer buf;

        Loop() { super("game"); }

        @Override
        public void run() {
            long next = System.nanoTime();
            boolean force = true;
            while (run) {
                long now = System.nanoTime();
                if (now < next) {
                    try { Thread.sleep((next - now) / 1_000_000, (int) ((next - now) % 1_000_000)); } catch (InterruptedException e) { return; }
                    continue;
                }
                for (int n = 0; next <= now && n < 4; n++, next += TICK) {
                    int keys;
                    synchronized (lock) { keys = keyHeld | keyTap | stick | pad.take(); keyTap = 0; }
                    int r = Native.tick(keys);
                    if ((r & Native.SAVE_FAILED) != 0) act.runOnUiThread(() -> Toast.makeText(act, "記録できませんでした。空き容量を確かめてください。", Toast.LENGTH_LONG).show());
                    if ((r & Native.PICK) != 0) act.runOnUiThread(act::pickScenario);
                    if ((r & Native.QUIT) != 0) { act.runOnUiThread(act::finishAndRemoveTask); return; }
                }
                if (next <= now) next = now + TICK;     // 大きく遅れたら追いかけない
                force = paint(force);
            }
        }

        /** 描けなかったら true (次に必ず描き直す) */
        private boolean paint(boolean force) {
            synchronized (lock) {
                if (relayout) return true;
                if (bmp == null || bmp.getWidth() != W * scale) {
                    bmp = Bitmap.createBitmap(W * scale, H * scale, Bitmap.Config.ARGB_8888);
                    buf = ByteBuffer.allocateDirect(W * H * scale * scale * 4);
                    force = true;
                }
                boolean fresh = Native.draw(buf, scale, force ? 1 : 0) != 0;
                if (!fresh && !dirty) return false;
                if (fresh) { buf.rewind(); bmp.copyPixelsFromBuffer(buf); }
            }
            Surface s = getHolder().getSurface();
            Canvas c = null;
            try {
                c = s.lockHardwareCanvas();
                synchronized (lock) {
                    c.drawPaint(wall);
                    c.drawRect(screen, frame);
                    c.drawBitmap(bmp, null, screen, smooth);
                    pad.draw(c);
                    dirty = false;
                }
                return false;
            } catch (IllegalStateException | IllegalArgumentException e) {
                return true;        // 画面が消える途中
            } finally {
                if (c != null) s.unlockCanvasAndPost(c);
            }
        }
    }
}
