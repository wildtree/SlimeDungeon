"use strict";
// 画面の操作パッド。Android版の TouchPad.java と同じ形・同じ置き方。
// 左に十字キー、右に決定と取消、その上に手帳と切替。座標は画面の実ドット。
const UP = 0, DOWN = 1, LEFT = 2, RIGHT = 3, OK = 4, CANCEL = 5, MENU = 6, SUB = 7;
const BAND = 0.70;                      // 帯の高さ(基準寸法に対する比)

class TouchPad {
  constructor() {
    this.col = ["79,210,255", "79,210,255", "79,210,255", "79,210,255", "255,160,64", "255,106,106", "168,180,216", "168,180,216"];
    this.name = ["", "", "", "", "決定", "取消", "手帳", "切替"];
    this.key = ["", "", "", "", "X", "Z", "S", "A"];
    this.at = [];                       // 丸(x, y, r)と横長(x, y, w, h)
    this.touches = new Map();           // 指 → { k: 押しているボタン(-1: 十字キーの中央), dir: 十字キーから始まったか }
    this.held = 0; this.tap = 0; this.changed = false; this.ready = false;
  }

  /** 縦画面: 横長の帯。広いときは左右の端に寄せる。 */
  layoutBand(l, r, b, q) {
    const rx = r - q, y = b - 0.63 * q, w = 0.23 * q, h = 0.095 * q;
    this.dpad(l + 0.255 * q, b - 0.25 * q, 0.43 * q);
    this.at[OK] = { x: rx + 0.845 * q, y: b - 0.31 * q, r: 0.120 * q };
    this.at[CANCEL] = { x: rx + 0.635 * q, y: b - 0.15 * q, r: 0.100 * q };
    this.at[SUB] = { x: rx + 0.50 * q, y, w, h };
    this.at[MENU] = { x: rx + 0.845 * q, y, w, h };
    this.slop = 0.02 * q; this.ready = true;
  }

  /** 横画面: 左の列に十字キー、右の列にボタン。lx と rx は列のまん中。 */
  layoutSides(lx, rx, t, h, q) {
    const y = t + Math.min(h * 0.62, h - 0.55 * q), w = 0.62 * q, ph = 0.24 * q;
    this.dpad(lx, y, 0.94 * q);
    this.at[OK] = { x: rx + 0.21 * q, y: y - 0.17 * q, r: 0.255 * q };
    this.at[CANCEL] = { x: rx - 0.25 * q, y: y + 0.24 * q, r: 0.215 * q };
    this.at[MENU] = { x: rx, y: y - 0.74 * q, w, h: ph };
    this.at[SUB] = { x: lx, y: y - 0.74 * q, w, h: ph };
    this.slop = 0.03 * q; this.ready = true;
  }
  dpad(x, y, s) { this.dx = x; this.dy = y; this.ds = s; }

  // 十字キーから始まった指は、少しはみ出しても離すまで十字キーのまま。ボタンの指は動いてもそのまま
  down(id, x, y) { const k = this.hit(x, y); if (k === -2) return; this.touches.set(id, { k, dir: k < 4 }); this.sync(); }
  move(id, x, y) { const t = this.touches.get(id); if (t && t.dir) { t.k = this.dir(x, y); this.sync(); } }
  up(id) { if (this.touches.delete(id)) this.sync(); }
  releaseAll() { this.touches.clear(); this.sync(); }

  sync() {
    let h = 0;
    for (const t of this.touches.values()) if (t.k >= 0) h |= 1 << t.k;
    const on = h & ~this.held;
    if (on && navigator.vibrate) try { navigator.vibrate(on & 15 ? 15 : 25); } catch (e) { /* 使えない */ }
    this.tap |= on; if (h !== this.held) this.changed = true; this.held = h;
  }
  /** 押されているボタン。すぐ離した指も1回は拾う。 */
  take() { const r = this.held | this.tap; this.tap = 0; return r; }

  dir(x, y) {
    const a = x - this.dx, b = y - this.dy, dead = this.ds * 0.09;
    if (Math.abs(a) < dead && Math.abs(b) < dead) return -1;
    return Math.abs(a) > Math.abs(b) ? (a < 0 ? LEFT : RIGHT) : (b < 0 ? UP : DOWN);
  }
  hit(x, y) {
    if (!this.ready) return -2;
    for (const k of [MENU, SUB]) { const p = this.at[k]; if (Math.abs(x - p.x) <= p.w / 2 + this.slop && Math.abs(y - p.y) <= p.h / 2 + this.slop) return k; }
    // 決定と取消は、近いほうを選ぶ
    const d = k => Math.hypot(x - this.at[k].x, y - this.at[k].y) / this.at[k].r, a = d(OK), b = d(CANCEL);
    if (Math.min(a, b) <= 1.25) return a <= b ? OK : CANCEL;
    const half = this.ds / 2 * 1.12;
    return Math.abs(x - this.dx) <= half && Math.abs(y - this.dy) <= half ? this.dir(x, y) : -2;
  }

  draw(c) {
    const { dx, dy, ds } = this, h = ds / 2, t = ds * 0.20, r = ds * 0.07;
    // 十字の外側を1周する
    c.beginPath();
    const p = [[-t, -h], [t, -h], [t, -t], [h, -t], [h, t], [t, t], [t, h], [-t, h], [-t, t], [-h, t], [-h, -t], [-t, -t]];
    c.moveTo(dx, dy - h);
    for (let i = 1; i <= 12; i++) { const a = p[i % 12], b = p[(i + 1) % 12], inner = i % 3 === 2; c.arcTo(dx + a[0], dy + a[1], dx + b[0], dy + b[1], inner ? 0 : r); }
    c.closePath(); this.shape(c, this.col[UP], false);
    for (let k = 0; k < 4; k++) {
      const on = this.held >> k & 1, sx = k === LEFT ? -1 : k === RIGHT ? 1 : 0, sy = k === UP ? -1 : k === DOWN ? 1 : 0;
      if (on) { const e = h - t, w = sx ? e : t * 2, g = sy ? e : t * 2; c.fillStyle = `rgba(${this.col[k]},.6)`; box(c, dx + sx * (h + t) / 2, dy + sy * (h + t) / 2, w, g, r); c.fill(); }
      const ax = dx + sx * h * 0.82, ay = dy + sy * h * 0.82, w = ds * 0.085;
      c.beginPath(); c.moveTo(ax, ay); c.lineTo(ax - sx * w * 1.3 + sy * w, ay - sy * w * 1.3 + sx * w); c.lineTo(ax - sx * w * 1.3 - sy * w, ay - sy * w * 1.3 - sx * w); c.closePath();
      c.fillStyle = on ? "#fff" : `rgba(${this.col[k]},.75)`; c.fill();
    }
    for (let k = OK; k <= SUB; k++) {
      const on = this.held >> k & 1, a = this.at[k], dark = "#101620";
      if (k <= CANCEL) {
        c.beginPath(); c.arc(a.x, a.y, a.r, 0, Math.PI * 2); this.shape(c, this.col[k], on);
        label(c, this.name[k], a.x, a.y - a.r * 0.12, a.r * 0.56, on ? dark : `rgb(${this.col[k]})`);
        label(c, this.key[k], a.x, a.y + a.r * 0.52, a.r * 0.34, on ? dark : "#C8D0E8");
      } else {
        box(c, a.x, a.y, a.w, a.h, a.h / 2); this.shape(c, this.col[k], on);
        label(c, this.name[k] + " " + this.key[k], a.x, a.y, a.h * 0.46, on ? dark : "#D8E0F4");
      }
    }
  }
  shape(c, col, on) {
    c.fillStyle = on ? `rgba(${col},.86)` : "rgba(22,26,44,.92)"; c.fill();
    c.lineWidth = Math.max(2, this.ds * 0.012); c.strokeStyle = `rgba(${col},${on ? 1 : 0.67})`; c.stroke();
  }
}
/** まん中が(x, y)の角丸の四角 */
function box(c, x, y, w, h, r) {
  const l = x - w / 2, t = y - h / 2; r = Math.min(r, w / 2, h / 2);
  c.beginPath(); c.moveTo(l + r, t); c.arcTo(l + w, t, l + w, t + h, r); c.arcTo(l + w, t + h, l, t + h, r); c.arcTo(l, t + h, l, t, r); c.arcTo(l, t, l + w, t, r); c.closePath();
}
function label(c, s, x, y, size, col) {
  c.font = `bold ${size}px system-ui, sans-serif`; c.textAlign = "center"; c.textBaseline = "middle"; c.fillStyle = col; c.fillText(s, x, y);
}
