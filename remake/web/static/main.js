"use strict";
// Web版の外まわり: 画面の割り付け、入力、音、記録、更新の知らせ。遊びの中身は slime.wasm (core/) にある。
(async () => {
  const W = 640, H = 400, TICK = 1000 / 60;
  const $ = id => document.getElementById(id);
  const screen = $("screen"), sctx = screen.getContext("2d", { alpha: false }), note = $("note");
  const fatal = s => { $("loading").textContent = s; $("loading").hidden = false; $("loading").style.background = "#07080Fee"; };

  /** 上に小さく知らせる。buttons は [文字, 押したときの処理] の並び */
  function tell(text, buttons = [], ms = 0) {
    note.replaceChildren(text);
    for (const [s, f] of buttons) { const b = document.createElement("button"); b.type = "button"; b.textContent = s; b.onclick = () => { note.hidden = true; screen.focus(); f(); }; note.append(b); }
    note.hidden = false;
    clearTimeout(tell.t); if (ms) tell.t = setTimeout(() => { note.hidden = true; }, ms);
  }

  let bytes, w;
  for (let n = 1; !w; n++) {
    try {
      const r = await fetch("slime.wasm"); if (!r.ok) throw new Error(r.status);
      bytes = await r.arrayBuffer(); w = (await WebAssembly.instantiate(bytes, {})).instance.exports;
    } catch (e) {
      // 通信が一瞬とぎれただけなら、少し待って取り直せばつながる
      if (n < 4) { await new Promise(f => setTimeout(f, 400 * n)); continue; }
      fatal("ゲームを読み込めませんでした。通信のようすを確かめて、読み込み直してください。(" + e + ")"); return;
    }
  }

  // ------------------------------------------------------------ 記録 (ブラウザの中。前回分を .bak に残す)
  const NAME = ["slot1.sav", "slot2.sav", "slot3.sav", "options.dat"], KEY = n => "slimedungeon2:" + NAME[n];
  let persist = false;
  function loadSaves() {
    for (let n = 0; n < 4; n++) for (const x of ["", ".bak"]) {
      try {
        const s = localStorage.getItem(KEY(n) + x); if (!s) continue;
        const b = Uint8Array.from(atob(s), c => c.charCodeAt(0));
        const p = w.buf(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b);    // buf でメモリが広がると buffer は別物になるので、必ずあとから取る
        if (w.put(n)) break; console.warn("壊れた記録を読み飛ばしました", KEY(n) + x);
      } catch (e) { console.warn("記録を読めません", KEY(n) + x, e); }    // .bak へ。どちらもなければ空き
    }
  }
  function store(n, b) {
    try {
      const s = btoa(String.fromCharCode(...b)), old = localStorage.getItem(KEY(n));
      if (old) localStorage.setItem(KEY(n) + ".bak", old);
      localStorage.setItem(KEY(n), s);
      // 空きが減ったときに勝手に消されないよう、ブラウザに頼んでおく
      if (!persist) { persist = true; navigator.storage?.persist?.().catch(() => {}); }
    } catch (e) { tell("記録できませんでした。ブラウザの設定(プライベート表示など)と空き容量を確かめてください。", [["閉じる", () => {}]]); }
  }
  function erase(n) { try { for (const x of ["", ".bak"]) localStorage.removeItem(KEY(n) + x); } catch (e) { /* 使えない */ } }

  // ------------------------------------------------------------ シナリオ (付属のものも加えたものも、同じところに一つずつ置く)
  const TALE = "slimedungeon2:scenarios/", MAX_TALE = 60000;
  const give = (b, f) => { const p = w.buf(b.length); new Uint8Array(w.memory.buffer, p, b.length).set(b); return f(); };
  function loadTales() {
    try {
      const names = []; for (let i = 0; i < localStorage.length; i++) { const k = localStorage.key(i); if (k.startsWith(TALE)) names.push(k); }
      for (const k of names.sort()) try {
        const n = new TextEncoder().encode(k.slice(TALE.length)), d = Uint8Array.from(atob(localStorage.getItem(k)), c => c.charCodeAt(0)), b = new Uint8Array(n.length + 1 + d.length);
        b.set(n); b.set(d, n.length + 1); give(b, w.tale);
      } catch (e) { console.warn("シナリオを読めません", k, e); }
    } catch (e) { /* 使えない。付属のものは、なくても毎回そろう */ }
  }
  function keepTale(d) {
    const i = d.indexOf(0), n = new TextDecoder().decode(d.subarray(0, i));
    try { localStorage.setItem(TALE + n, btoa(String.fromCharCode(...d.subarray(i + 1)))); }
    catch (e) { console.warn("シナリオを置けません", n, e); tell("シナリオを保存できませんでした。ページを閉じると消えます。", [["閉じる", () => {}]]); }
  }
  function dropTale(d) { try { localStorage.removeItem(TALE + new TextDecoder().decode(d)); } catch (e) { /* 使えない */ } }
  async function importTale(f) {
    letGo(); try {
      // 大きすぎるものは、上限を1バイトこえる分だけ読んで、検査ではじく
      const b = new Uint8Array(await f.slice(0, MAX_TALE + 1).arrayBuffer()); give(b, w.import);
    } catch (e) { tell("ファイルを読めませんでした。", [], 4000); }
    screen.focus();
  }
  const chooser = $("file"); chooser.onchange = () => { const f = chooser.files[0]; chooser.value = ""; if (f) importTale(f); };
  function pickTale() {
    letGo(); const go = () => chooser.click();
    // ブラウザは、人が押した直後でないと選ぶ画面を出してくれない(ゲームパッドは数えない)。そのときはボタンを押してもらう
    if (navigator.userActivation?.isActive) go(); else tell("シナリオのファイル(.slsc)をえらんでください。", [["ファイルをえらぶ", go], ["やめる", () => {}]]);
  }
  addEventListener("dragover", e => e.preventDefault());
  addEventListener("drop", e => { e.preventDefault(); const f = e.dataTransfer?.files[0]; if (f) importTale(f); });

  // ------------------------------------------------------------ 音 (最初に押すまで鳴らせない決まり)
  let ac = null, send = null; const now = { 2: null, 3: null };
  function sound(...m) { if (m[0] !== 1) now[m[0]] = m; if (send) send(m); }
  async function unlock() {
    if (ac) { if (ac.state !== "running" && !document.hidden) ac.resume().catch(() => {}); return; }
    try {
      ac = new (window.AudioContext || window.webkitAudioContext)(); ac.resume().catch(() => {});
      let node, s;
      if (ac.audioWorklet) {
        await ac.audioWorklet.addModule("worklet.js");
        node = new AudioWorkletNode(ac, "slime-sound", { numberOfInputs: 0, outputChannelCount: [2], processorOptions: { wasm: bytes } });
        s = m => node.port.postMessage(m);
      } else {
        // httpsでないところ(家の中のサーバなど)では AudioWorklet がないので、古いやり方で鳴らす
        const a = (await WebAssembly.instantiate(bytes, {})).instance.exports; a.audio_init(ac.sampleRate);
        node = ac.createScriptProcessor(2048, 0, 2);
        node.onaudioprocess = e => { const n = e.outputBuffer.length, p = a.audio(n), v = new Float32Array(a.memory.buffer, p, n * 2); for (const c of [0, 1]) e.outputBuffer.getChannelData(c).set(v.subarray(c * n, c * n + n)); };
        s = m => a.audio_cmd(...m); unlock.keep = node;
      }
      node.connect(ac.destination); for (const k of [3, 2]) if (now[k]) s(now[k]); send = s;
    } catch (e) { console.warn("音が使えないので無音で動きます", e); }
  }

  // ------------------------------------------------------------ 画面の割り付け (Android版の GameView.java と同じ)
  const pad = new TouchPad();
  let padOn = matchMedia("(pointer: coarse)").matches && navigator.maxTouchPoints > 0;
  let dpr = 1, dst = { x: 0, y: 0, w: W, h: H }, dirty = true;
  const small = document.createElement("canvas"); small.width = W; small.height = H;
  const big = document.createElement("canvas"), sm = small.getContext("2d"), bg = big.getContext("2d");
  const img = sm.createImageData(W, H);
  function place() {
    dpr = window.devicePixelRatio || 1; const vw = Math.max(1, Math.round(innerWidth * dpr)), vh = Math.max(1, Math.round(innerHeight * dpr));
    if (screen.width !== vw || screen.height !== vh) { screen.width = vw; screen.height = vh; }
    const cs = getComputedStyle($("safe")), m = k => (parseFloat(cs["padding" + k]) || 0) * dpr;
    const l = m("Left"), t = m("Top"), r = vw - m("Right"), b = vh - m("Bottom"), aw = r - l, ah = b - t; let s, x, y;
    if (!padOn) { s = Math.min(aw / W, ah / H); x = l + (aw - s * W) / 2; y = t + (ah - s * H) / 2; }
    else if (ah >= aw) {
      const most = Math.min(aw, 460 * dpr), q = Math.max(Math.min(most, Math.max(1, ah - aw * H / W) / BAND), most * 0.6), band = q * BAND;
      s = Math.min(aw / W, Math.max(1, ah - band) / H); const spare = Math.max(0, ah - band - s * H);
      x = l + (aw - s * W) / 2; y = t + spare * 0.35; pad.layoutBand(l, r, b - Math.min(spare * 0.25, 48 * dpr), q);
    } else {
      s = Math.min(ah / H, (aw - Math.min(136 * dpr, aw * 0.22) * 2) / W); const side = (aw - s * W) / 2;
      x = l + side; y = t + (ah - s * H) / 2; pad.layoutSides(l + side / 2, r - side / 2, t, ah, Math.min(side, 190 * dpr));
    }
    dst = { x: Math.round(x), y: Math.round(y), w: Math.round(s * W), h: Math.round(s * H) };
    // 整数倍に広げてからなめらかに縮めると、半端な倍率でも画素の大きさがそろって見える
    const k = Math.max(1, Math.min(6, Math.ceil(s - 0.01))); if (big.width !== W * k) { big.width = W * k; big.height = H * k; }
    pad.releaseAll(); enlarge(); dirty = true;
  }
  function enlarge() { bg.imageSmoothingEnabled = false; bg.drawImage(small, 0, 0, big.width, big.height); }
  function showPad(on) { if (padOn === on) return; padOn = on; w.touch(+on); place(); }
  function paint() {
    const p = w.draw();
    if (p) { img.data.set(new Uint8Array(w.memory.buffer, p, W * H * 4)); sm.putImageData(img, 0, 0); enlarge(); dirty = true; }
    if (padOn && pad.changed) { pad.changed = false; dirty = true; }
    if (!dirty) return; dirty = false;
    sctx.fillStyle = padOn ? "#07080F" : "#000"; sctx.fillRect(0, 0, screen.width, screen.height);
    sctx.imageSmoothingEnabled = dst.w !== big.width; sctx.imageSmoothingQuality = "high"; sctx.drawImage(big, dst.x, dst.y, dst.w, dst.h);
    if (padOn) pad.draw(sctx);
  }

  // ------------------------------------------------------------ 入力
  const CODE = { ArrowUp: UP, ArrowDown: DOWN, ArrowLeft: LEFT, ArrowRight: RIGHT, Numpad8: UP, Numpad2: DOWN, Numpad4: LEFT, Numpad6: RIGHT, KeyX: OK, Enter: OK, NumpadEnter: OK, Space: OK, KeyZ: CANCEL, Escape: CANCEL, Backspace: CANCEL, KeyS: MENU, Tab: MENU, KeyA: SUB };
  const keys = new Set(); let tap = 0;
  addEventListener("keydown", e => {
    if (e.ctrlKey || e.metaKey || e.altKey || !(e.code in CODE) || e.target.tagName === "BUTTON") return;
    e.preventDefault(); unlock(); if (e.repeat) return;
    if (!pad.touches.size) showPad(false); keys.add(e.code); tap |= 1 << CODE[e.code];
  });
  addEventListener("keyup", e => keys.delete(e.code));
  const letGo = () => { keys.clear(); pad.releaseAll(); };
  addEventListener("blur", letGo);
  function gamepads() {
    let k = 0; if (!navigator.getGamepads) return 0;
    let list; try { list = navigator.getGamepads(); } catch (e) { return 0; }
    for (const p of list) if (p && p.connected) {
      const b = (...n) => n.some(i => p.buttons[i]?.pressed), x = p.axes[0] || 0, y = p.axes[1] || 0, ax = Math.abs(x), ay = Math.abs(y);
      const on = [b(12) || y < -0.5 && ay > ax, b(13) || y > 0.5 && ay > ax, b(14) || x < -0.5 && ax >= ay, b(15) || x > 0.5 && ax >= ay, b(0), b(1), b(3, 9), b(2, 4)];
      on.forEach((v, i) => { if (v) k |= 1 << i; });
    }
    if (k && !pad.touches.size) showPad(false); return k;
  }
  const at = e => [e.pointerId, e.clientX * dpr, e.clientY * dpr];
  screen.addEventListener("pointerdown", e => {
    unlock(); screen.focus(); if (e.pointerType !== "mouse") showPad(true); if (!padOn) return;
    e.preventDefault(); try { screen.setPointerCapture(e.pointerId); } catch (err) { /* 古いブラウザ */ } pad.down(...at(e));
  });
  screen.addEventListener("pointermove", e => pad.move(...at(e)));
  for (const n of ["pointerup", "pointercancel"]) screen.addEventListener(n, e => { pad.up(e.pointerId); unlock(); });
  screen.addEventListener("contextmenu", e => e.preventDefault());

  // ------------------------------------------------------------ 画面を消させない
  // ゲームパッドの操作は「触っている」と数えてもらえず、遊んでいても画面が消える。最後の操作から5分は止めておく。
  // httpsか localhost でないと使えない。裏に回ると勝手に放されるので、毎コマ見て取り直す
  let wake = null, asking = false, active = -Infinity;
  function awake(used) {
    const t = performance.now(); if (used) active = t; if (!navigator.wakeLock || asking) return;
    const want = !document.hidden && t - active < 300000;
    if (want && !wake) {
      asking = true;
      navigator.wakeLock.request("screen").then(l => { wake = l; l.addEventListener("release", () => { if (wake === l) wake = null; }); })
        .catch(() => { /* 電池が少ないときなどは断られる。あとでまた頼む */ }).finally(() => setTimeout(() => { asking = false; }, 1000));
    } else if (!want && wake) { const l = wake; wake = null; l.release().catch(() => {}); }
  }

  // ------------------------------------------------------------ 毎秒60回
  let last = 0, owed = 0;
  function step() {
    let k = tap | pad.take() | gamepads(); tap = 0; for (const c of keys) k |= 1 << CODE[c]; awake(k !== 0);
    const n = w.tick(k); if (!n) return;
    const p = w.ev(), b = new Uint8Array(w.memory.buffer, p, n).slice(), v = new DataView(b.buffer);
    for (let i = 0; i < n;) { const len = v.getUint32(i + 4, true), d = b.subarray(i + 8, i + 8 + len); if (b[i] <= 3) sound(b[i], b[i + 1], b[i + 2]); else if (b[i] === 4) store(b[i + 1], d); else if (b[i] === 5) erase(b[i + 1]); else if (b[i] === 6) keepTale(d); else if (b[i] === 7) dropTale(d); else pickTale(); i += 8 + len; }
  }
  function frame(t) {
    try {
      let dt = t - last; last = t; if (Math.abs(dt - TICK) < 2) dt = TICK;    // 60Hzの画面では必ず1回ずつ進める
      owed = Math.min(owed + dt, TICK * 4); while (owed >= TICK - 0.01) { owed -= TICK; step(); } paint();
    } catch (e) { console.error(e); if (ac) ac.close(); fatal("エラーで止まりました。読み込み直すと、最後の記録から続けられます。"); return; }
    requestAnimationFrame(frame);
  }
  document.addEventListener("visibilitychange", () => { letGo(); if (ac) (document.hidden ? ac.suspend() : ac.resume()).catch(() => {}); });

  loadSaves(); loadTales(); w.start(crypto.getRandomValues(new Uint32Array(1))[0]); w.touch(+padOn); place();
  addEventListener("resize", place); $("loading").hidden = true; screen.focus();
  requestAnimationFrame(t => { last = t; requestAnimationFrame(frame); });

  // ------------------------------------------------------------ オフライン用の控えと、更新の知らせ
  if ("serviceWorker" in navigator) try {
    const reg = await navigator.serviceWorker.register("sw.js"), had = !!navigator.serviceWorker.controller; let going = false;
    const ask = s => { if (s && had) tell("新しい版があります。町にいるときに更新してください(ダンジョンの途中は記録されません)。", [["更新する", () => { going = true; s.postMessage("activate"); }], ["あとで", () => {}]]); };
    navigator.serviceWorker.addEventListener("controllerchange", () => { if (going) location.reload(); });
    ask(reg.waiting);
    reg.addEventListener("updatefound", () => { const s = reg.installing; s.addEventListener("statechange", () => { if (s.state === "installed") ask(s); }); });
  } catch (e) { console.warn("オフライン用の控えは使えません", e); }
})();
