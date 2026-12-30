package jp.wildtree.android.apps.slimedungeon;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Build;
import android.os.Bundle;
import android.view.InputDevice;
import android.view.KeyEvent;
import android.view.MotionEvent;
import android.view.View;
import android.view.WindowInsets;
import android.view.WindowInsetsController;
import android.view.WindowManager;
import android.widget.Toast;

import java.io.InputStream;
import java.nio.ByteBuffer;
import java.nio.charset.StandardCharsets;

/** 画面全体をゲームに使い、外付けのゲームパッドとキーボードの入力も受ける。 */
public final class MainActivity extends Activity {
    private GameView view;
    private AudioOut audio;
    private final FoldWatch fold = new FoldWatch(at -> view.fold(at));

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        byte[] dir = getFilesDir().getAbsolutePath().getBytes(StandardCharsets.UTF_8);
        ByteBuffer b = ByteBuffer.allocateDirect(dir.length);
        b.put(dir);
        Native.init(b, (int) (System.nanoTime() >> 10), AudioOut.RATE);

        getWindow().addFlags(WindowManager.LayoutParams.FLAG_KEEP_SCREEN_ON);
        if (Build.VERSION.SDK_INT >= 28) {
            // 切り欠きのある端末でも端まで使う(切り欠きはGameViewがよける)
            WindowManager.LayoutParams p = getWindow().getAttributes();
            p.layoutInDisplayCutoutMode = Build.VERSION.SDK_INT >= 30
                    ? WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS
                    : WindowManager.LayoutParams.LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES;
            getWindow().setAttributes(p);
        }
        view = new GameView(this);
        setContentView(view);
        view.requestFocus();
    }

    @Override protected void onStart() { super.onStart(); fold.start(this); }
    @Override protected void onStop() { fold.stop(); super.onStop(); }

    @Override
    protected void onResume() {
        super.onResume();
        hideBars();
        audio = new AudioOut();
        audio.start();
        view.resume();
    }

    @Override
    protected void onPause() {
        view.pause();
        audio.finish();
        super.onPause();
    }

    @Override
    public void onWindowFocusChanged(boolean has) {
        super.onWindowFocusChanged(has);
        if (has) hideBars(); else view.releaseAll();
    }

    private static final int PICK_SCENARIO = 1, MAX_SCENARIO = 60_000;

    /** シナリオのファイルを選んでもらう。端末の「ファイル」の画面を借りるので、権限は要らない。 */
    @SuppressWarnings("deprecation")
    void pickScenario() {
        try {
            startActivityForResult(new Intent(Intent.ACTION_OPEN_DOCUMENT).addCategory(Intent.CATEGORY_OPENABLE).setType("*/*"), PICK_SCENARIO);
        } catch (ActivityNotFoundException e) {
            Toast.makeText(this, "ファイルを選ぶ画面が、この端末にありません", Toast.LENGTH_LONG).show();
        }
    }

    @Override
    protected void onActivityResult(int request, int result, Intent data) {
        super.onActivityResult(request, result, data);
        if (request != PICK_SCENARIO || result != RESULT_OK || data == null || data.getData() == null) return;
        Uri uri = data.getData();
        // 置き場所によっては読むのに時間がかかるので、画面を止めない
        new Thread(() -> {
            // 大きすぎるものは、上限を1バイトこえたところで読むのをやめて、検査ではじく
            byte[] b = new byte[MAX_SCENARIO + 1];
            int n = 0;
            try (InputStream in = getContentResolver().openInputStream(uri)) {
                if (in == null) throw new java.io.IOException();
                for (int k; n < b.length && (k = in.read(b, n, b.length - n)) >= 0; ) n += k;
            } catch (java.io.IOException | RuntimeException e) {
                runOnUiThread(() -> Toast.makeText(this, "ファイルを読めませんでした", Toast.LENGTH_LONG).show());
                return;
            }
            ByteBuffer d = ByteBuffer.allocateDirect(b.length);
            d.put(b, 0, n);
            Native.scenario(d, n);
        }).start();
    }

    @SuppressWarnings("deprecation")
    private void hideBars() {
        if (Build.VERSION.SDK_INT >= 30) {
            getWindow().setDecorFitsSystemWindows(false);
            WindowInsetsController c = getWindow().getDecorView().getWindowInsetsController();
            if (c != null) {
                c.setSystemBarsBehavior(WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE);
                c.hide(WindowInsets.Type.systemBars());
            }
        } else {
            getWindow().getDecorView().setSystemUiVisibility(View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    | View.SYSTEM_UI_FLAG_FULLSCREEN | View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN | View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                    | View.SYSTEM_UI_FLAG_LAYOUT_STABLE);
        }
    }

    /** キーとボタンの割り当て(PC版と同じ)。「戻る」は取消として働く。 */
    private static int slot(int code) {
        switch (code) {
            case KeyEvent.KEYCODE_DPAD_UP: return TouchPad.UP;
            case KeyEvent.KEYCODE_DPAD_DOWN: return TouchPad.DOWN;
            case KeyEvent.KEYCODE_DPAD_LEFT: return TouchPad.LEFT;
            case KeyEvent.KEYCODE_DPAD_RIGHT: return TouchPad.RIGHT;
            case KeyEvent.KEYCODE_BUTTON_A: case KeyEvent.KEYCODE_DPAD_CENTER: case KeyEvent.KEYCODE_X:
            case KeyEvent.KEYCODE_ENTER: case KeyEvent.KEYCODE_SPACE: return TouchPad.OK;
            case KeyEvent.KEYCODE_BUTTON_B: case KeyEvent.KEYCODE_BACK: case KeyEvent.KEYCODE_Z:
            case KeyEvent.KEYCODE_ESCAPE: case KeyEvent.KEYCODE_DEL: return TouchPad.CANCEL;
            case KeyEvent.KEYCODE_BUTTON_Y: case KeyEvent.KEYCODE_BUTTON_START: case KeyEvent.KEYCODE_S:
            case KeyEvent.KEYCODE_TAB: return TouchPad.MENU;
            case KeyEvent.KEYCODE_BUTTON_X: case KeyEvent.KEYCODE_BUTTON_L1: case KeyEvent.KEYCODE_A: return TouchPad.SUB;
            default: return -1;
        }
    }

    @Override
    public boolean onKeyDown(int code, KeyEvent e) {
        int k = slot(code);
        if (k < 0) return super.onKeyDown(code, e);
        if (e.getRepeatCount() == 0) view.key(k, true);
        return true;
    }

    @Override
    public boolean onKeyUp(int code, KeyEvent e) {
        int k = slot(code);
        if (k < 0) return super.onKeyUp(code, e);
        view.key(k, false);
        return true;
    }

    @Override
    public boolean onGenericMotionEvent(MotionEvent e) {
        if (!e.isFromSource(InputDevice.SOURCE_JOYSTICK) || e.getAction() != MotionEvent.ACTION_MOVE) return super.onGenericMotionEvent(e);
        float x = e.getAxisValue(MotionEvent.AXIS_HAT_X), y = e.getAxisValue(MotionEvent.AXIS_HAT_Y);
        if (x == 0 && y == 0) { x = e.getAxisValue(MotionEvent.AXIS_X); y = e.getAxisValue(MotionEvent.AXIS_Y); }
        boolean side = Math.abs(x) >= Math.abs(y);
        view.stick((!side && y < -0.5f ? 1 << TouchPad.UP : 0) | (!side && y > 0.5f ? 1 << TouchPad.DOWN : 0)
                | (side && x < -0.5f ? 1 << TouchPad.LEFT : 0) | (side && x > 0.5f ? 1 << TouchPad.RIGHT : 0));
        return true;
    }
}
