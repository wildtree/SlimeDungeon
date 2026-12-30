package jp.wildtree.android.apps.slimedungeon;

import android.media.AudioAttributes;
import android.media.AudioFormat;
import android.media.AudioTrack;
import android.util.Log;

import java.nio.ByteBuffer;

/** 音の出口。Rust側が作った波形を流し続ける。装置が使えない間は無音で動き、1秒ごとに開き直してみる。 */
final class AudioOut extends Thread {
    static final int RATE = 44100;
    private static final int FRAMES = 512;
    private volatile boolean run = true;

    AudioOut() { super("sound"); }

    @Override
    public void run() {
        android.os.Process.setThreadPriority(android.os.Process.THREAD_PRIORITY_AUDIO);
        while (run) {
            play();
            for (int i = 0; run && i < 20; i++) { try { sleep(50); } catch (InterruptedException e) { return; } }
        }
    }

    private void play() {
        AudioTrack t = null;
        try {
            int min = AudioTrack.getMinBufferSize(RATE, AudioFormat.CHANNEL_OUT_STEREO, AudioFormat.ENCODING_PCM_16BIT);
            t = new AudioTrack.Builder()
                    .setAudioAttributes(new AudioAttributes.Builder().setUsage(AudioAttributes.USAGE_GAME)
                            .setContentType(AudioAttributes.CONTENT_TYPE_MUSIC).build())
                    .setAudioFormat(new AudioFormat.Builder().setSampleRate(RATE)
                            .setEncoding(AudioFormat.ENCODING_PCM_16BIT).setChannelMask(AudioFormat.CHANNEL_OUT_STEREO).build())
                    .setPerformanceMode(AudioTrack.PERFORMANCE_MODE_LOW_LATENCY)
                    .setBufferSizeInBytes(Math.max(min, FRAMES * 4 * 3)).build();
            ByteBuffer b = ByteBuffer.allocateDirect(FRAMES * 4);
            t.play();
            while (run) {
                b.clear();
                Native.audio(b);
                if (t.write(b, FRAMES * 4, AudioTrack.WRITE_BLOCKING) < 0) break;
            }
        } catch (RuntimeException e) {
            Log.w("SlimeDungeon", "sound: " + e);
        } finally {
            if (t != null) t.release();
        }
    }

    void finish() {
        run = false;
        try { join(500); } catch (InterruptedException e) { Thread.currentThread().interrupt(); }
    }
}
