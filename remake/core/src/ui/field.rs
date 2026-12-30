//! ダンジョンの画面
use super::*; use crate::{battle as bt, data::*, dungeon::*};
const T: i32 = 24; const STEP: i32 = 8;
pub struct Field { anim: i32, log: Vec<(String, u8)>, note: i32, foot: bool, flash: i32, intro: i32, wait: bool }
impl Field {
    pub fn new() -> Self { Field { anim: 0, log: vec![], note: 0, foot: false, flash: 0, intro: 70, wait: false } }
    fn say(&mut self, s: String) { self.log.push((s, 4)); if self.log.len() > 5 { self.log.remove(0); } self.note = 150; }
    fn events(&mut self, g: &mut G, ev: Vec<Ev>) -> Go {
        for e in ev { match e {
            Ev::Msg(s) => self.say(s), Ev::Sfx(s) => { if s == "hurt" { self.flash = 6; } g.se(s) } Ev::Warped => g.fade = 8,
            Ev::Battle(i, a) => { g.se("encounter"); let b = bt::Battle::new(g.dive.as_ref().unwrap(), i, a, &g.p, &mut g.rng); return Go::Push(Box::new(battle::Fight::new(b, i))); }
            Ev::Stairs(0) => { return Go::Push(Ask::new("地下へつづく階段がある。おりますか？", vec!["おりる", "まだここにいる"], |g, k| { if k == 0 { g.se("stairs"); let mut d = g.dive.take().unwrap(); let n = d.floor + 1; d.enter(n, &mut g.p, &mut g.rng); g.dive = Some(d); return Go::Reset(Box::new(Field::new())); } Go::Pop })); }
            Ev::Stairs(_) => { return Go::Push(Ask::new("町へもどる階段がある。帰りますか？", vec!["町へ帰る", "まだここにいる"], |g, k| { if k == 0 { g.se("stairs"); let n = g.dive.as_ref().map_or(0, |d| d.start_exp); let e = g.p.drops - n; let t = home(g); let mut v = vec![format!("無事に帰ってきた。 持ちかえった経験のしずく {}\n宿で眠ると身につきます。", e.max(0))]; v.extend(titles_pages(g)); g.save(); return Go::Reset(Box::new(misc::Two(Some(t), Some(Msg::new(v))))); } Go::Pop })); }
            Ev::Ko => return ko(g),
        } } Go::Stay
    }
}
pub fn ko(g: &mut G) -> Go { if g.p.hard { return Go::Reset(Box::new(misc::Rip::new())); } let (m, e) = town::faint(&mut g.p, &mut g.rng); g.dive = None; let mut v = vec!["……気がつくと、宿のベッドの上だった。".to_string(), format!("救助隊が運んでくれたらしい。\nお金を{}G、経験のしずくを{}失った。", m, e)]; v.extend(titles_pages(g)); let t = Box::new(town_ui::Town::new(g, INN)); g.save(); Go::Reset(Box::new(misc::Two(Some(t), Some(Msg::new(v))))) }
impl Scene for Field {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        let Some(d) = &g.dive else { return Go::Stay }; g.song = if d.boss_floor && d.foes.iter().any(|f| f.boss) { "requiem" } else { ["dungeon", "cavern", "dungeon", "palace", "cavern", "palace", "palace", "cavern"][d.d] };
        if self.note > 0 { self.note -= 1; } if self.flash > 0 { self.flash -= 1; } if self.intro > 0 { self.intro -= 1; }
        if self.anim > 0 { self.anim -= 1; return Go::Stay; }
        let news = crate::scenario::take_news(&mut g.p); if !news.is_empty() { let mut d = g.dive.take().unwrap(); d.place(&g.p, &mut g.rng); g.dive = Some(d); self.wait = true; g.se("quest"); return Go::Push(Msg::new(news)); }
        if i.on.menu || i.on.cancel { g.se("ok"); return Go::Push(Box::new(menu::Menu::new(g))); }
        let h = i.held; let dir = if h.down { 0 } else if h.up { 1 } else if h.right { 2 } else if h.left { 3 } else { self.wait = false; return Go::Stay }; if self.wait { return Go::Stay; }
        let mut d = g.dive.take().unwrap(); let o = (d.x, d.y); let ev = d.step(dir, &mut g.p, &mut g.rng); if (d.x, d.y) != o { self.anim = STEP - 1; self.foot = !self.foot; } g.dive = Some(d); if !ev.is_empty() && ev.iter().any(|e| matches!(e, Ev::Stairs(_) | Ev::Battle(..))) { self.wait = true; } self.events(g, ev)
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        let Some(d) = &g.dive else { return }; let dg = &DUNGEON[d.d]; let p = &g.p; let env = if d.d == 7 { [[0x112, 0x334, 0x667], [0x211, 0x533, 0x966], [0x121, 0x343, 0x686], [0x213, 0x436, 0x86a]][(d.floor / 5 % 4) as usize] } else { dg.env }; f.env(env); f.clear(0); let (ox, oy) = (8, 8); let fr = g.t / 24 % 2;
        for y in 0..N { for x in 0..N { if !d.known(x, y) { continue; } let (sx, sy) = (ox + x * T, oy + y * T); let v = (x * 7 + y * 13 + x * y) % 5; let fl = format!("floor{}_{}", d.style, [0, 0, 1, 1, 2][v as usize]);
            match d.tile(x, y) { WALL => { let front = y + 1 < N && d.tile(x, y + 1) != WALL && d.known(x, y + 1); if front { f.spr(&format!("wall{}_1", d.style), sx, sy); }
                    else { let open = |a: i32, b: i32| (0..N).contains(&(x + a)) && (0..N).contains(&(y + b)) && d.known(x + a, y + b) && d.tile(x + a, y + b) != WALL; f.rect(sx, sy, T, T, 0); // 岩の上面: 部屋に面した辺だけ縁どる
                        if open(0, -1) { f.rect(sx, sy, T, 2, 14); } if open(-1, 0) { f.rect(sx, sy, 2, T, 14); } if open(1, 0) { f.rect(sx + T - 2, sy, 2, T, 14); }
                        for (a, b) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] { if open(a, b) { f.rect(if a < 0 { sx } else { sx + T - 2 }, if b < 0 { sy } else { sy + T - 2 }, 2, 2, 14); } } } }
                DOWN => f.spr("down", sx, sy), UP => f.spr("up", sx, sy), HAZARD => match dg.hazard { HZ_WATER => f.spr(&format!("water{}", fr), sx, sy), HZ_LAVA => f.spr(&format!("lava{}", fr), sx, sy), HZ_POISON => f.spr(&format!("poison{}", fr), sx, sy), HZ_WARP => f.spr(&format!("warp{}", g.t / 10 % 2), sx, sy), HZ_ICE => f.spr("ice", sx, sy), _ => f.spr("spikes", sx, sy) }, _ => f.spr(&fl, sx, sy) }
            if !d.visible(x, y) { f.shade(sx, sy, T, T, 0); } } }
        for (x, y, o) in &d.objs { if d.known(*x, *y) { let n = match o { Obj::Chest | Obj::Mimic => "chest", Obj::BigChest => "bigchest", Obj::Opened => "chest_open", Obj::Herb(_) => "herb", Obj::Fountain | Obj::Dry => "fountain", Obj::Stone => "stone", Obj::Lost => "lost", Obj::Tale(_, k) => crate::scenario::LOOK[*k as usize].1 }; let (sx, sy) = (ox + x * T, oy + y * T); f.spr(n, sx, sy); if matches!(o, Obj::Tale(..)) && g.t / 20 % 2 == 0 { f.text_o(sx + 8, sy - 6, "!", 8); } if *o == Obj::Dry || !d.visible(*x, *y) { f.shade(sx, sy, T, T, 0); } } }
        let sl = |a: i32, b: i32| ox + a * T + (b - a) * T * (STEP - self.anim) / STEP;
        for m in &d.foes { if !d.visible(m.x, m.y) { continue; } let (sx, sy) = if self.anim > 0 { (sl(m.ox, m.x), sl(m.oy, m.y)) } else { (ox + m.x * T, oy + m.y * T) }; let q = if m.awake { (g.t / 14 + m.x as u32) % 2 } else { (g.t / 40) % 2 }; let n = if m.boss { "mboss".to_string() } else if m.sp == METAL { format!("mm{}", if d.d == 7 { 6 } else { d.d }) } else { format!("m{:02}", m.sp) }; f.spr("shadow", sx, sy); f.spr(&format!("{}_{}", n, q), sx, sy); if m.var > 0 && g.t / 12 % 3 > 0 { f.text12(sx + 14, sy - 2, "★", if m.var == 5 { [6, 8, 10, 12][(g.t / 8 % 4) as usize] } else { 8 }); } if !m.awake && !m.boss { f.text12(sx + 15, sy - 3 - (g.t / 30 % 2) as i32, "z", 4); } }
        let (px, py) = if self.anim > 0 { (sl(d.ox, d.x), sl(d.oy, d.y)) } else { (ox + d.x * T, oy + d.y * T) }; f.spr("shadow", px, py); f.spr_ex(&format!("hero{}_{}_{}", p.girl as u8, d.dir, if self.anim > 0 { self.foot as u8 } else { 0 }), px, py - 2, if self.flash > 0 { Some(6) } else { None }, 0);
        f.frame(4, 4, 392, 392, 14); f.rect(400, 0, 240, 400, 0);
        f.win(400, 0, 240, 62); f.text(412, 10, dg.name, 4); f.text(412, 32, &format!("地下{}階", d.floor), 8); let o = OMEN[d.omen as usize].0; f.text_r(628, 32, if d.omen > 0 { o } else { "" }, 6);
        f.win(400, 62, 240, 116); status_panel(f, g, 412, 72); f.spr("coin", 410, 134); f.text(430, 134, &format!("{}G", p.gold), 8); f.text12(412, 156, &format!("しずく {}   かばん {}/{}", p.drops, p.item_count(), p.bag_size), 4);
        f.win(400, 178, 240, 96); let mut y = 188; for q in p.quests.iter().filter(|q| q.taken).take(5) { let ok = q.done(p); f.text12(410, y, &q.goal().replace("スライムを", if q.goal().starts_with("スライム") { "スライムを" } else { "を" }).chars().take(14).collect::<String>(), if ok { 10 } else { 4 }); let s = if ok { "済".to_string() } else { format!("{}/{}", q.have(p), q.n) }; f.text12(630 - tw12(&s), y, &s, 8); y += 16; } if let Some(r) = &p.ex.0.run { let s = &r.s.0; for (i, q) in s.steps.iter().enumerate() { if !r.open[i] || r.done[i] || y > 258 { continue; } let t = &q.task; let here = t.d as usize == d.d || t.d == crate::scenario::ANYWHERE && t.kind < 4; if !here { continue; } let n = if t.n > 1 { format!("{}/{}", r.have(p, i).min(t.n), t.n) } else { String::new() }; f.text12(410, y, &format!("◆{}", q.name).chars().take(14).collect::<String>(), 12); f.text12(630 - tw12(&n), y, &n, 8); y += 16; } }
        if y == 188 { f.text12(410, y, "受けている依頼はありません", 2); }
        f.win(400, 274, 240, 126); let mut y = 284; let mut l = vec![]; for (s, c) in &self.log { for w in wrap(s, 36) { l.push((w.trim_start().to_string(), *c)); } } for (s, c) in l.iter().skip(l.len().saturating_sub(6)) { f.text12(410, y, s, *c); y += 15; } f.text12(410, 382, "矢印:歩く  S:手帳", 2);
        if self.note > 0 { if let Some((s, _)) = self.log.last() { let l = wrap(s, 44); let h = 16 + 18 * l.len() as i32; let yy = if d.y > 10 { 14 } else { 386 - h }; f.win(16, yy, 368, h); for (k, s) in l.iter().enumerate() { f.text(28, yy + 8 + 18 * k as i32, s.trim_start(), 4); } } }
        if self.intro > 0 { let s = format!("{} 地下{}階", dg.name, d.floor); let w = tw(&s) + 32; f.win(200 - w / 2, 30, w, 34); f.text_c(200, 39, &s, 8); }
    }
}
