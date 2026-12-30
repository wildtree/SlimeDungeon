//! 戦闘の画面。battle.rs の notes を一つずつ見せる。
use super::*; use crate::{battle::*, data::*, dungeon::*, player::*};
#[derive(Clone, Copy, PartialEq)] enum Ph { Notes, Cmd, Tech, Spell, Item, Target(Act), Spoils }
struct Pop { x: i32, y: i32, s: String, c: u8, t: i32 }
pub struct Fight { b: Battle, idx: usize, ph: Ph, c: Cur, sc: Cur, tg: usize, log: Vec<String>, wait: i32, q: usize, pops: Vec<Pop>, flash: [i32; 4], melt: [i32; 4], shown: [bool; 4], hpv: Vec<i32>, shake: i32, fx: (u8, i32), spoils: Vec<String> }
/// 技・魔法・道具の一覧に見える行数。送りと表示で同じ数を使う
const SUB: usize = 5;
const CMD: [&str; 6] = ["たたかう", "技", "魔法", "道具", "防御", "逃げる"];
impl Fight {
    pub fn new(b: Battle, idx: usize) -> Self { let hpv = b.en.iter().map(|e| e.hp).collect(); let mut shown = [false; 4]; for i in 0..b.en.len() { shown[i] = true; } Fight { b, idx, ph: Ph::Notes, c: Cur::default(), sc: Cur::default(), tg: 0, log: vec![], wait: 0, q: 0, pops: vec![], flash: [0; 4], melt: [0; 4], shown, hpv, shake: 0, fx: (0, 0), spoils: vec![] } }
    fn sprite(e: &Enemy) -> String { if e.sp >= BOSS0 { format!("boss{}", e.sp - BOSS0) } else if e.sp == METAL { format!("metal{}", e.tier.clamp(1, 7) - 1) } else { format!("s{:02}", e.sp) } }
    /// 敵の立ち位置 (左上x, 足元y, 幅)
    fn pos(&self, i: usize) -> (i32, i32, i32) {
        if self.b.boss { if i == 0 { return (112, 262, 176); } let k = i as i32 - 1; return ([8, 304, 312][k as usize % 3], [288, 288, 216][k as usize % 3], 80); }
        let n = self.b.en.len() as i32; let w = 92; let x0 = 200 - n * w / 2 + 6; (x0 + i as i32 * w, 268 - (i as i32 % 2) * 14, 80)
    }
    fn center(&self, i: usize) -> (i32, i32) { let (x, y, w) = self.pos(i); (x + w / 2, y - if w > 100 { 90 } else { 40 }) }
    /// 次の文を見せる。もうなければ false
    fn next(&mut self, g: &mut G) -> bool {
        if self.q >= self.b.notes.len() { self.b.notes.clear(); self.q = 0; return false; } let n = self.b.notes[self.q].clone(); self.q += 1;
        if !n.text.is_empty() { self.log.push(n.text); if self.log.len() > 3 { self.log.remove(0); } } let sp = [44, 26, 14, 5][g.opt.speed as usize]; self.wait = sp;
        while self.hpv.len() < self.b.en.len() { self.hpv.push(self.b.en[self.hpv.len()].hp); }
        match n.fx {
            Fx::Hit(i, d, c) => { g.se(if c { "crit" } else { "hit" }); let (x, y) = self.center(i); self.pops.push(Pop { x, y, s: format!("{}", d), c: if c { 8 } else { 4 }, t: 0 }); self.flash[i] = 8; self.hpv[i] = (self.hpv[i] - d).max(0); if c { self.shake = 8; } }
            Fx::Miss(i) => { g.se("miss"); let (x, y) = self.center(i); self.pops.push(Pop { x, y, s: "ミス".into(), c: 2, t: 0 }); } Fx::EHeal(i, d) => { g.se("heal"); let (x, y) = self.center(i); self.pops.push(Pop { x, y, s: format!("+{}", d), c: 10, t: 0 }); self.hpv[i] += d; }
            Fx::Die(i) => { g.se("die"); self.melt[i] = 1; self.hpv[i] = 0; } Fx::Gone(i) => { self.shown[i] = false; self.hpv[i] = 0; self.wait /= 2; } Fx::Join => { g.se("pick"); for i in 0..self.b.en.len() { if self.b.en[i].alive() { if !self.shown[i] { self.flash[i] = 10; } self.shown[i] = true; self.melt[i] = 0; self.hpv[i] = self.b.en[i].hp; } } }
            Fx::PHit(d) => { g.se("hurt"); self.shake = 12; self.pops.push(Pop { x: 520, y: 92, s: format!("-{}", d), c: 6, t: 0 }); } Fx::PMiss => g.se("miss"), Fx::PHeal(d) => { g.se("heal"); if d > 0 { self.pops.push(Pop { x: 520, y: 92, s: format!("+{}", d), c: 10, t: 0 }); } }
            Fx::Cast(e) => { g.se(["magic", "fire", "water", "bolt", "earth"][e as usize]); self.fx = (e, 22); self.wait = self.wait.max(12); } Fx::Sfx(s) => g.se(s), Fx::None => {}
        } true
    }
    fn go(&mut self, g: &mut G, a: Act) { self.b.begin(a, &g.p, &mut g.rng); self.ph = Ph::Notes; self.log.clear(); self.wait = 0; }
    fn need_target(&self, a: Act) -> bool { if self.b.alive().len() < 2 { return false; } match a { Act::Attack(_) => true, Act::Tech(..) => false, Act::Spell(k, _, _) => matches!(k as usize, SPIKE | SHADOW), Act::Item(i, _) => i == SNACK, _ => false } }
    fn choose(&mut self, g: &mut G, a: Act, tgt: bool) { if (tgt || self.need_target(a)) && self.b.alive().len() > 1 { if !self.b.en.get(self.tg).is_some_and(|e| e.alive()) { self.tg = self.b.alive()[0]; } self.ph = Ph::Target(a); } else { let t = self.b.alive()[0]; self.go(g, with(a, t)); } }
}
fn with(a: Act, t: usize) -> Act { match a { Act::Attack(_) => Act::Attack(t), Act::Tech(k, _) => Act::Tech(k, t), Act::Spell(k, l, _) => Act::Spell(k, l, t), Act::Item(i, _) => Act::Item(i, t), a => a } }
fn bitems(p: &Player) -> Vec<usize> { (0..N_ITEMS).filter(|i| p.items[*i] > 0 && ITEM[*i].battle).collect() }
impl Scene for Fight {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        g.song = if self.b.boss { "boss" } else { "battle" };
        for p in &mut self.pops { p.t += 1; } self.pops.retain(|p| p.t < 40); for k in 0..4 { if self.flash[k] > 0 { self.flash[k] -= 1; } if self.melt[k] > 0 { self.melt[k] += 1; if self.melt[k] > 32 { self.melt[k] = 0; self.shown[k] = false; } } } if self.shake > 0 { self.shake -= 1; } if self.fx.1 > 0 { self.fx.1 -= 1; }
        match self.ph {
            Ph::Notes => { if self.wait > 0 { self.wait -= if i.held.ok || i.held.cancel { 3 } else { 1 }; return Go::Stay; }
                if self.next(g) { return Go::Stay; }
                match self.b.out {
                    Outcome::Going => { if self.b.busy() { self.b.step(&mut g.p, &mut g.rng); return Go::Stay; } if !self.b.can_act() { self.b.begin(Act::Sleep, &g.p, &mut g.rng); return Go::Stay; } self.ph = Ph::Cmd; }
                    Outcome::Win => { let d = g.dive.as_ref().unwrap().d; self.spoils = self.b.spoils(&mut g.p, d, &mut g.rng); self.ph = Ph::Spoils; self.wait = 14; g.se("quest"); }
                    Outcome::Fled => { let d = g.dive.as_mut().unwrap(); d.guts = self.b.guts_used(); if !d.foes[self.idx].boss { d.foes.remove(self.idx); } return Go::Pop; }
                    Outcome::Lose => { if i.on.ok || i.on.cancel { return field::ko(g); } } } }
            Ph::Cmd => match self.c.step(g, i, 6, 6) { Pick::Ok(k) => { let st = |s: &mut Self, g: &mut G, p: Ph| { g.se("ok"); s.sc = Cur::default(); s.ph = p; }; match k {
                0 => { g.se("ok"); self.choose(g, Act::Attack(0), true); } 1 => if g.p.techs().is_empty() { g.se("no"); self.log = vec![format!("{}の熟練度が2になると 技をひらめきます。", KIND[g.p.weapon() as usize])]; } else { st(self, g, Ph::Tech) }, 2 => if g.p.spells().is_empty() { g.se("no"); self.log = vec!["お守りに核をはめると 魔法が使えます。".into()]; } else { st(self, g, Ph::Spell) },
                3 => if bitems(&g.p).is_empty() { g.se("no"); self.log = vec!["使える道具を持っていません。".into()]; } else { st(self, g, Ph::Item) }, 4 => self.go(g, Act::Guard), _ => self.go(g, Act::Flee) } } _ => {} },
            Ph::Tech => { let v = g.p.techs(); match self.sc.step(g, i, v.len(), SUB) { Pick::Back => self.ph = Ph::Cmd, Pick::Ok(k) => { let k = v[k]; let t = &TECH[g.p.weapon() as usize][k]; if g.p.mp < t.mp { g.se("no"); } else { g.se("ok"); self.choose(g, Act::Tech(k, 0), !t.all && matches!(t.hits, 1 | 2)); } } _ => {} } }
            Ph::Spell => { let v = g.p.spells(); match self.sc.step(g, i, v.len(), SUB) { Pick::Back => self.ph = Ph::Cmd, Pick::Ok(k) => { let (k, l) = v[k]; if g.p.mp < spell_cost(k, l) || k as usize == MIMIC { g.se("no"); } else { g.se("ok"); self.choose(g, Act::Spell(k, l, 0), false); } } _ => {} } }
            Ph::Item => { let v = bitems(&g.p); match self.sc.step(g, i, v.len(), SUB) { Pick::Back => self.ph = Ph::Cmd, Pick::Ok(k) => { g.se("ok"); self.choose(g, Act::Item(v[k], 0), false); } _ => {} } }
            Ph::Target(a) => { let mut al = self.b.alive(); al.sort_by_key(|k| self.pos(*k).0); let at = al.iter().position(|x| *x == self.tg).unwrap_or(0); let n = al.len(); if i.on.left || i.on.up { self.tg = al[(at + n - 1) % n]; g.se("cursor"); } if i.on.right || i.on.down { self.tg = al[(at + 1) % n]; g.se("cursor"); } if i.on.cancel { g.se("cancel"); self.ph = Ph::Cmd; } if i.on.ok { g.se("ok"); let t = self.tg; self.go(g, with(a, t)); } }
            Ph::Spoils => { if self.wait > 0 { self.wait -= 1; return Go::Stay; } if i.on.ok || i.on.cancel {
                let first = self.b.boss; let sp = self.b.en[0].sp; let d = g.dive.as_mut().unwrap(); d.guts = self.b.guts_used(); d.kills += 1; let f = d.foes.remove(self.idx); let dn = d.d;
                if f.duel.is_some() { d.objs.push((f.x, f.y, Obj::Chest)); } else if f.boss { let won = g.p.boss[sp - BOSS0]; d.objs.push((f.x, f.y, Obj::BigChest)); if dn == 7 { d.map[(2 * N + 7) as usize] = DOWN; } if first && won == 1 && (sp == BOSS0 + 6 || sp == BOSS0 + 7) { return Go::Reset(Box::new(misc::Ending::new(sp == BOSS0 + 7))); } if won == 1 { let mut v = vec![format!("{}との勝負に勝った！\n奥に大きな宝箱がある。", SPECIES[sp].name)]; v.extend(titles_pages(g)); return Go::To(Msg::new(v)); } }
                let v = titles_pages(g); if !v.is_empty() { return Go::To(Msg::new(v)); } return Go::Pop; } }
        } Go::Stay
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        let d = g.dive.as_ref().unwrap(); f.env(DUNGEON[d.d].env); f.pic("battle", 0, 0, false); let sx = if self.shake > 0 { if self.shake % 4 < 2 { 3 } else { -3 } } else { 0 }; let (el, ft) = self.fx; let p = &g.p;
        if ft > 0 && ft % 6 < 3 { f.shade(0, 0, 400, 320, [13, 6, 12, 8, 7][el as usize]); }
        let mut ord: Vec<usize> = (0..self.b.en.len()).collect(); ord.sort_by_key(|i| self.pos(*i).1);
        for i in ord { if !self.shown[i] { continue; } let e = &self.b.en[i]; let (x, y, w) = self.pos(i); let x = x + sx; let h = if w > 100 { 144 } else { 72 }; let n = Self::sprite(e); 
            for k in 0..5 { f.rect(x + w / 8 + (2 - k as i32).abs() * 5, y - 3 + k, w * 3 / 4 - (2 - k).abs() * 10, 1, 0); }
            let big = e.big && e.sp < BOSS0; if self.melt[i] > 0 && !big { f.spr_melt(&n, x, y - h, self.melt[i] / 2); continue; } let br = if e.sleep > 0 { (g.t / 40 % 2) as i32 * 3 } else { ((g.t / 18 + i as u32 * 3) % 4 == 0) as i32 * 2 }; let fl = if self.flash[i] > 0 && self.flash[i] % 4 < 2 { Some(4) } else { None }; if big { f.spr_big(&n, x + 8, y - h, fl, br, self.melt[i] / 2); if self.melt[i] > 0 { continue; } } else { f.spr_ex(&n, x, y - h, fl, br); }
            if e.var == 5 { for k in 0..5 { if (g.t / 8 + k) % 5 == 0 { f.text12(x + 8 + k as i32 * 15, y - h + 10 + (k as i32 * 37) % 50, "★", [8, 4, 6, 10, 12][k as usize]); } } }
            if self.b.out == Outcome::Going { let cx = x + w / 2; let it = if e.sleep > 0 { Intent::Idle } else { e.intent }; let iy = y - h - 20 - (g.t / 20 % 2) as i32; let s = if e.sleep > 0 { "睡眠" } else if e.stun { "動けない" } else { it.text() }; let tw = tw12(s) + 22; let bx = (cx - tw / 2).clamp(2, 398 - tw); f.rect(bx, iy, tw, 18, 1); f.frame(bx, iy, tw, 18, if matches!(it, Intent::Big | Intent::Boom | Intent::Charge | Intent::Fuse(_)) { 6 } else { 2 }); f.spr(it.icon(), bx + 2, iy + 1); f.text12(bx + 19, iy + 3, s, 4); if e.poison > 0 { f.text12(x + w - 14, y - 22, "毒", 10); } if e.mirror { f.frame(x + 4, y - h, w - 8, h, 12); f.frame(x + 2, y - h - 2, w - 4, h + 4, 4); } }
            let sel = matches!(self.ph, Ph::Target(_)) && self.tg == i; if sel { f.text_o(x + w / 2 - 8, y - h - 40 + (g.t / 10 % 2) as i32 * 2, "▼", 8); }
            let nm: String = e.label.replace("スライム", ""); let nm = if nm.is_empty() { e.label.clone() } else { nm }; let nx = (x + w / 2 - tw12(&nm) / 2).clamp(2, 396 - tw12(&nm)); f.rect(nx - 2, y + 3, tw12(&nm) + 4, 13, 0); f.text12(nx, y + 4, &nm, if sel { 8 } else { 4 }); f.bar(x + w / 2 - 34, y + 17, 68, 6, self.hpv.get(i).copied().unwrap_or(0), e.maxhp, 10);
            if sel { if p.stars(e.sp) >= 2 { let s = if e.weak > 0 { format!("弱点:{}", ELEM[e.weak as usize]) } else { "弱点:なし".into() }; f.text12(x + w / 2 - tw12(&s) / 2, y + 26, &s, 8); } } }
        f.win(4, 316, 392, 80); for (k, s) in self.log.iter().enumerate() { let s = s.trim(); if tw(s) > 368 { f.text12(16, 330 + k as i32 * 19, s, 4); } else { f.text(16, 327 + k as i32 * 19, s, 4); } }
        f.rect(400, 0, 240, 400, 0); f.win(400, 0, 240, 128); status_panel(f, g, 412, 12); let mut x = 412; for (on, s, c) in [(self.b.poison, "毒", 13), (self.b.asleep > 0, "眠り", 12), (self.b.shock, "しびれ", 8), (self.b.protect > 0, "守↑", 10), (self.b.rubber > 0, "弾力", 7), (self.b.mist > 0, "霧", 4), (self.b.reflect > 0, "反射", 12), (self.b.focus > 0, "集中", 13), (self.b.clone, "分身", 10), (self.b.blessed, "祝福", 8)] { if on { x = f.text12(x, 74, s, c) + 6; } }
        let w = p.weapon() as usize; if let Some(e) = &p.equip[0] { f.spr(KIND_ICON[w], 410, 96); f.text12(430, 99, &format!("{} 熟練{}", e.name(), p.wlv()), 4); }
        f.win(400, 128, 240, 126); let v: Vec<Row> = CMD.iter().enumerate().map(|(k, s)| Row::new(*s).off(match k { 1 => p.techs().is_empty(), 2 => p.spells().is_empty(), 3 => bitems(p).is_empty(), 5 => self.b.boss, _ => false })).collect(); if self.ph != Ph::Notes && self.ph != Ph::Spoils { list(f, g, 412, 138, 216, 6, &v, &self.c, self.ph == Ph::Cmd); }
        f.win(400, 254, 240, 146); let (v, s): (Vec<Row>, String) = match self.ph {
            Ph::Tech => { let t = p.techs(); (t.iter().map(|k| Row::new(TECH[w][*k].name).r(format!("MP{}", TECH[w][*k].mp)).off(p.mp < TECH[w][*k].mp)).collect(), TECH[w][t[self.sc.i.min(t.len() - 1)]].desc.into()) }
            Ph::Spell => { let t = p.spells(); (t.iter().map(|(k, l)| Row::new(format!("{}{}", SPELL[*k as usize].name, l)).r(format!("MP{}", spell_cost(*k, *l))).off(p.mp < spell_cost(*k, *l) || *k as usize == MIMIC)).collect(), SPELL[t[self.sc.i.min(t.len() - 1)].0 as usize].desc.into()) }
            Ph::Item => { let t = bitems(p); (t.iter().map(|k| Row::new(ITEM[*k].name).r(format!("×{}", p.items[*k]))).collect(), ITEM[t[self.sc.i.min(t.len() - 1)]].desc.into()) }
            Ph::Cmd => (vec![], [format!("{}の攻撃。{}", KIND[w], KIND_DESC[w]), "熟練度でひらめいた技を使う。".into(), "お守りの核にこめられた魔法を使う。".into(), "道具を使う。".into(), "かならず先に動き、被害を4割におさえる。MPも少しもどる。".into(), if self.b.boss { "ぬしからは逃げられない。".into() } else { "戦いから離れる。速いほど成功しやすい。".into() }][self.c.i].clone()),
            Ph::Target(_) => (vec![], "左右で相手を選んでください。".into()), _ => (vec![], String::new()) };
        if !v.is_empty() { list(f, g, 412, 264, 212, SUB, &v, &self.sc, true); para12(f, 412, 362, 36, &s, 8); } else { para(f, 412, 266, 27, &s, 4); }
        for q in &self.pops { let y = q.y - if q.t < 10 { q.t * 2 } else { 20 } + if q.t > 10 && q.t < 14 { 3 } else { 0 }; f.text_o(q.x - tw(&q.s) / 2, y, &q.s, q.c); }
        if self.ph == Ph::Spoils { let h = 40 + 19 * self.spoils.len() as i32; let y = 150 - h / 2; f.win(16, y, 368, h); f.title(28, y - 8, "勝利！"); for (k, s) in self.spoils.iter().enumerate() { if tw(s) > 340 { f.text12(32, y + 18 + k as i32 * 19, s, 4); } else { f.text(32, y + 16 + k as i32 * 19, s, 4); } } if g.t / 20 % 2 == 0 { f.text(360, y + h - 20, "▼", 8); } }
    }
}
