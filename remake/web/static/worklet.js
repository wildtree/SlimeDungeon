// 音を作る係。画面とは別のスレッドで、もう一つのwasmを動かす
class SlimeSound extends AudioWorkletProcessor {
  constructor(o) {
    super();
    this.w = new WebAssembly.Instance(new WebAssembly.Module(o.processorOptions.wasm), {}).exports;
    this.w.audio_init(sampleRate);
    this.port.onmessage = e => this.w.audio_cmd(...e.data);
  }
  process(_, out) {
    const o = out[0], n = o[0].length, p = this.w.audio(n), v = new Float32Array(this.w.memory.buffer, p, n * 2);
    o[0].set(v.subarray(0, n)); if (o[1]) o[1].set(v.subarray(n));
    return true;
  }
}
registerProcessor("slime-sound", SlimeSound);
