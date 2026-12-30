package jp.wildtree.android.apps.slimedungeon;

import java.nio.ByteBuffer;

/** Rust側(android/src/lib.rs)の入口。ByteBuffer は必ず allocateDirect で作ったものを渡す。 */
final class Native {
    static { System.loadLibrary("slime_android"); }
    private Native() {}

    static final int QUIT = 1, SAVE_FAILED = 2, PICK = 4;

    /** dir: 記録を置くフォルダの名前(UTF-8) */
    static native void init(ByteBuffer dir, int seed, int rate);
    /** 1/60秒進める。keys は TouchPad の番号のビット。戻り値は QUIT / SAVE_FAILED / PICK の組み合わせ */
    static native int tick(int keys);
    /** 絵が変わっていれば out に書いて1を返す */
    static native int draw(ByteBuffer out, int scale, int force);
    /** 選ばれたシナリオのファイル。検査はRust側でする */
    static native void scenario(ByteBuffer data, int len);
    static native void audio(ByteBuffer out);
}
