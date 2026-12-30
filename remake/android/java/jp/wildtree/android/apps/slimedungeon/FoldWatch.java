package jp.wildtree.android.apps.slimedungeon;

import android.app.Activity;
import android.content.Context;
import android.graphics.Rect;
import android.util.Log;

import java.lang.reflect.Method;
import java.lang.reflect.Proxy;
import java.util.List;

/**
 * 折りたたみ端末の折り目を見張り、「半開きで机に置いた」姿勢になったら折り目の位置を知らせる。
 * 端末に入っている androidx.window.extensions を直接呼ぶので、外部ライブラリは要らない
 * (名前で呼び出すのは、これを持たない端末でもそのまま動くようにするため)。
 */
final class FoldWatch {
    /** at: 横向きの折り目(ウィンドウの座標)。平らなとき、縦の折り目、折り目のない端末では null */
    interface Listener { void onFold(Rect at); }

    private static final int HALF_OPENED = 2;       // FoldingFeature.STATE_HALF_OPENED
    private static final String PKG = "androidx.window.extensions.";
    /** 受け手の型は、端末の部品の版によって違う */
    private static final String[] CONSUMERS = {PKG + "core.util.function.Consumer", "java.util.function.Consumer"};

    private final Listener out;
    private Object source, consumer;
    private Method remove;

    FoldWatch(Listener l) { out = l; }

    void start(Activity a) {
        if (source != null) return;
        try {
            Object ext = Class.forName(PKG + "WindowExtensionsProvider").getMethod("getWindowExtensions").invoke(null);
            Object src = ext == null ? null : Class.forName(PKG + "WindowExtensions").getMethod("getWindowLayoutComponent").invoke(ext);
            if (src == null) return;
            Class<?> type = Class.forName(PKG + "layout.WindowLayoutComponent");
            for (String name : CONSUMERS) {
                try {
                    Class<?> c = Class.forName(name);
                    Method add = type.getMethod("addWindowLayoutInfoListener", name.startsWith("java.") ? Activity.class : Context.class, c);
                    Method rem = type.getMethod("removeWindowLayoutInfoListener", c);
                    Object p = Proxy.newProxyInstance(c.getClassLoader() == null ? getClass().getClassLoader() : c.getClassLoader(), new Class<?>[]{c}, (self, m, args) -> {
                        switch (m.getName()) {
                            case "accept": { Rect r = find(args[0]); a.runOnUiThread(() -> { if (consumer == self) out.onFold(r); }); return null; }
                            case "equals": return self == args[0];
                            case "hashCode": return System.identityHashCode(self);
                            case "toString": return "FoldWatch";
                            default: return null;
                        }
                    });
                    source = src; consumer = p; remove = rem;
                    add.invoke(src, a, p);
                    return;
                } catch (ClassNotFoundException | NoSuchMethodException e) {
                    source = consumer = null;       // 次の型で試す
                }
            }
        } catch (ReflectiveOperationException | LinkageError | RuntimeException e) {
            source = consumer = null;
            Log.i("SlimeDungeon", "折り目の情報なし: " + e);
        }
    }

    void stop() {
        if (source == null) return;
        try { remove.invoke(source, consumer); } catch (ReflectiveOperationException | RuntimeException e) { Log.w("SlimeDungeon", "折り目の見張りをやめられない: " + e); }
        source = consumer = null;
    }

    private static Rect find(Object info) {
        try {
            Class<?> fold = Class.forName(PKG + "layout.FoldingFeature");
            for (Object f : (List<?>) Class.forName(PKG + "layout.WindowLayoutInfo").getMethod("getDisplayFeatures").invoke(info)) {
                if (!fold.isInstance(f) || (int) fold.getMethod("getState").invoke(f) != HALF_OPENED) continue;
                Rect r = (Rect) fold.getMethod("getBounds").invoke(f);
                if (r.width() > r.height()) return new Rect(r);
            }
        } catch (ReflectiveOperationException | RuntimeException e) { Log.w("SlimeDungeon", "折り目を読めない: " + e); }
        return null;
    }
}
