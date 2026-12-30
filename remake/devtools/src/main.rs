mod bot; mod scn; mod shot;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let s = |i: usize| a.get(i).map(|s| s.as_str());
    match s(1) {
        Some("sim") => bot::run(s(2).and_then(|x| x.parse().ok()).unwrap_or(20), s(3).is_some()),
        Some("duels") => bot::duels(s(2).and_then(|x| x.parse().ok()).unwrap_or(8)),
        Some("monkey") => shot::monkey(s(2).and_then(|x| x.parse().ok()).unwrap_or(8)),
        Some("save") => shot::save(s(2).expect("書き出し先"), s(3).and_then(|x| x.parse().ok())),
        Some("tales") => shot::tales(s(2).unwrap_or("shots")),
        Some("shot") => shot::shots(s(2).unwrap_or("shots")),
        Some("trace") => shot::trace(&a[2..]),
        Some("scenario") => scn::main(&a[2..]),
        _ => eprintln!("使い方: devtools scenario 元.txt [出力先] | sim [回数] | monkey [本数] | duels [人数] | shot [出力先] | tales [出力先] | save 出力先 [種] | trace 種 記録|- キー 出力 何コマごと [コマ 先]"),
    }
}
#[cfg(test)]
mod tests {
    use slime_core::{data::*, dungeon::*, gfx, player::*, quest, rng::Rng, save, town};
    #[test] fn すべての文字がフォントにある() {
        fn walk(p: &std::path::Path, bad: &mut Vec<String>) { for e in std::fs::read_dir(p).unwrap() { let e = e.unwrap().path(); if e.is_dir() { walk(&e, bad); } else if e.extension().is_some_and(|x| x == "rs") { for (n, l) in std::fs::read_to_string(&e).unwrap().lines().enumerate() { let l = l.split("//").next().unwrap(); for c in l.chars() { if !gfx::has_glyph(c) { bad.push(format!("{}:{} {}", e.display(), n + 1, c)); } } } } } }
        let mut b = vec![]; walk(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../core/src")), &mut b); assert!(b.is_empty(), "{b:?}");
    }
    #[test] fn 絵がそろっている() {
        for i in 0..21 { assert!(gfx::img(&format!("s{i:02}")).is_some()); for q in 0..2 { assert!(gfx::img(&format!("m{i:02}_{q}")).is_some()); } } for i in 0..8 { assert!(gfx::img(&format!("boss{i}")).is_some()); } for i in 0..7 { assert!(gfx::img(&format!("metal{i}")).is_some()); }
        for n in PLACE_PIC.iter().chain(&["title", "rip", "battle", "down", "up", "chest", "bigchest", "chest_open", "herb", "fountain", "stone", "lost", "shadow", "ice", "spikes", "goo", "gem", "coin", "tool", "quest", "core", "ore", "potion", "mboss_0"]).chain(&KIND_ICON) { assert!(gfx::img(n).is_some(), "{n}"); }
    }
    #[test] fn 記録は元どおりに読める() { let mut p = Player::new("てすと", true, false, 5); quest::new_day(&mut p, &mut Rng::new(3)); let b = save::encode(&p); let q: Player = save::decode(&b).unwrap(); assert_eq!(save::encode(&q), b); let mut c = b.clone(); *c.last_mut().unwrap() ^= 1; assert!(save::decode::<Player>(&c).is_none()); assert!(save::decode::<Player>(&b[..b.len() - 1]).is_none()); }
    #[test] fn どの階も歩いて下りられる() {
        let mut r = Rng::new(99); for d in 0..N_DUNGEONS { for k in 0..300 { let mut p = Player::new("a", false, false, k + 1); let mut v = Dive::new(d, &mut p, &mut r); let f = 1 + r.below(DUNGEON[d].floors.min(40)); v.enter(f, &mut p, &mut r); if v.boss_floor { assert!(v.foes[0].boss); continue; } let g = (0..256).find(|i| v.map[*i] == DOWN).unwrap(); let t = v.route(v.x, v.y); assert!(t[g] > 0, "{} {}F", DUNGEON[d].name, f); for o in &v.objs { assert!(t[(o.1 * N + o.0) as usize] > 0); } } }
    }
    #[test] fn 核は出し入れしても減らない() { let mut p = Player::new("a", false, false, 1); let n = |p: &Player| p.cores.iter().flatten().map(|x| *x as i32).sum::<i32>() + p.equip.iter().flatten().flat_map(|g| g.cores.iter().flatten()).count() as i32; p.add_core(3, 1); p.add_core(3, 1); p.gold = 999; let a = n(&p); town::fuse(&mut p, 3, 1).unwrap(); assert_eq!(n(&p), a - 1); assert_eq!(p.cores[3], [0, 1, 0, 0, 0]); let mut g = Gear::new(CHARM, 7); g.cores[0] = Some((3, 2)); p.cores[3][1] = 0; p.bag.push(g); town::melt(&mut p, 0).unwrap(); assert_eq!(p.cores[3][1], 1); }
    #[test] fn 五十まで上がれて特性は重ならない() { let mut p = Player::new("a", false, false, 1); let mut r = Rng::new(1); p.drops = 9_999_999; p.absorb(); assert_eq!(p.pending_lv, 49); while p.pending_lv > 0 { let c = p.level_choices(&mut r); assert_eq!(c.len(), 3); p.level_up(c[0]); } assert_eq!(p.lv, 50); let mut q = p.perks.clone(); q.sort(); q.dedup(); assert_eq!(q.len(), 10); }
    #[test] fn 迷子はかならずどこかの階にいる() {
        let mut r = Rng::new(7); for d in 0..N_DUNGEONS { for a in 1..=DUNGEON[d].floors.min(8) as usize { for k in 0..100 {
            let mut p = Player::new("a", false, false, k + 1); let mut q = quest::make(&p, &mut r); (q.kind, q.d, q.a, q.n, q.taken) = (quest::Q_LOST, d, a, 1, true); p.quests = vec![q];
            let mut v = Dive::new(d, &mut p, &mut r); let mut found = 0;
            for f in 1..=DUNGEON[d].floors.min(8) { v.enter(f, &mut p, &mut r); let t = v.route(v.x, v.y); for o in v.objs.iter().filter(|o| o.2 == Obj::Lost) { assert!(t[(o.1 * N + o.0) as usize] > 0); found += 1; } }
            assert_eq!(found, 1, "{} 指定{}階", DUNGEON[d].name, a);
        } } }
    }
}
#[cfg(test)]
mod scenario_tests {
    use super::scn; use slime_core::{data::*, dungeon::*, player::*, rng::Rng, save, scenario::*, ui::*};
    fn all() -> Vec<Scenario> { PRESET.iter().map(|b| unpack(b).unwrap()).collect() }
    /// どのシナリオにも挑める人
    fn hero() -> Player { let mut p = Player::new("a", false, false, 1); p.town = [5; 5]; p.rank = 9; p.boss = [1; 9]; p.quest_done = 99; p.lv = 50; p.abyss = 30; p }
    fn medals(p: &mut Player, n: usize) { let s = &all()[0]; for i in 0..n { p.ex.0.medals.push(Medal { id: format!("x{i}"), title: "x".into(), stars: 1, badge: s.badge.clone(), award: s.award.clone(), grade: 1, day: 1, best: 1, times: 1, ends: vec![], all_ends: 1 }); } }
    /// いまできることを一つ進める。実際にその階を作り、置かれたものまで歩けることも見る
    fn act(p: &mut Player, r: &mut Rng, pick: &[usize], extras: bool) -> bool {
        let run = p.ex.0.run.clone().unwrap(); let Some(i) = (0..run.done.len()).find(|i| run.view(*i) == View::Open && (extras || !run.s.0.steps[*i].extra)) else { return false }; let q = &run.s.0.steps[i]; let t = &q.task; let a = t.a as usize; let d = if t.d == ANYWHERE { 0 } else { t.d as usize };
        match t.kind { T_HUNT => for _ in 0..t.n { on_kill(p, a, false, d, false); }, T_ANY => for _ in 0..t.n { on_kill(p, 0, false, d, false); }, T_VARIANT => for _ in 0..t.n { on_kill(p, 0, true, d, false); }, T_CHEST => for _ in 0..t.n { on_chest(p, d); }, T_BOSS => on_kill(p, BOSS0 + d, false, d, false), T_FLOOR => { let mut v = Dive::new(d, p, r); v.enter(t.f, p, r); } T_TALK => on_visit(p, a), T_CHOICE => choose(p, i, pick[i]),
            T_FIND | T_DUEL => { let mut v = Dive::new(d, p, r); v.enter(t.f, p, r); let (x, y) = if t.kind == T_FIND { let v: Vec<_> = v.objs.iter().filter(|o| o.2 == Obj::Tale(i as u8, a as u8)).collect(); assert_eq!(v.len(), 1); (v[0].0, v[0].1) } else { let v: Vec<_> = v.foes.iter().filter(|f| f.duel == Some(i)).collect(); assert_eq!(v.len(), 1); (v[0].x, v[0].y) }; assert!(v.route(v.x, v.y)[(y * N + x) as usize] > 0); let n = (v.objs.len(), v.foes.len()); v.place(p, r); assert_eq!((v.objs.len(), v.foes.len()), n, "二重に置かれた"); on_reach(p, i); }
            _ => { assert!(!hand_in(p, i)); match t.kind { T_GOLD => p.gold += t.n, T_GOO => p.goo += t.n, T_GEM => p.gem += t.n, T_HERB => p.herb[a] += t.n, T_ORE => p.ore[a] += t.n, T_CORE => p.cores[a][t.b as usize - 1] += t.n as u8, T_ITEM => p.items[a] += t.n, _ => p.bag.push(Gear::new(t.a as u8, t.b as u8)) } assert!(hand_in(p, i)); } }
        assert!(p.ex.0.run.as_ref().unwrap().done[i], "{} が終わらない", q.name); assert!(!take_news(p).is_empty()); assert!(p.goo >= 0 && p.gold >= 0 && p.gem >= 0); true
    }
    #[test] fn プリセットは元の文章と同じ() { let f = scn::presets(); assert_eq!(f.len(), PRESET.len()); for (f, b) in f.iter().zip(PRESET) { let s = scn::compile(&std::fs::read_to_string(f).unwrap()).unwrap_or_else(|e| panic!("{}: {e}", f.display())); assert!(pack(&s) == *b, "{} を直したら devtools scenario presets を実行する", f.display()); assert_eq!(format!("{}.txt", s.id), f.file_name().unwrap().to_str().unwrap()); } }
    #[test] fn どのプリセットもどの選び方でも結べる() {
        for s in all() { let ch: Vec<(usize, usize)> = s.steps.iter().enumerate().filter(|x| !x.1.opts.is_empty()).map(|(i, q)| (i, q.opts.len())).collect(); let n: usize = ch.iter().map(|c| c.1).product(); let mut ends = std::collections::BTreeSet::new();
            for k in 0..n { for extras in [false, true] { for seed in 1..6 { let mut r = Rng::new(seed * 31 + k as u32); let mut p = hero(); medals(&mut p, 5); assert!(can_start(&p, &s), "{}", s.title); let mut pick = vec![0; s.steps.len()]; let mut m = k; for (i, c) in &ch { pick[*i] = m % c; m /= c; }
                start(&mut p, &s); while act(&mut p, &mut r, &pick, extras) { let b = save::encode(&p); let q: Player = save::decode(&b).unwrap(); assert_eq!(save::encode(&q), b); } let has = s.steps.iter().any(|q| q.extra);
                let (i, end, new, _) = finish(&mut p).unwrap_or_else(|| panic!("{} 選び方{k} が終わらない", s.title)); assert!(new && p.ex.0.run.is_none()); let m = &p.ex.0.medals[i]; assert_eq!(m.grade, if extras || !has { 3 } else { 2 }); ends.insert(end.0); } } }
            assert_eq!(ends.len(), s.ends.len(), "{} で見られない結末がある", s.title); }
    }
    #[test] fn こわれたファイルや細工したファイルで落ちない() {
        for b in PRESET { for i in 0..b.len() { let mut c = b.to_vec(); c[i] ^= 1 << (i % 8); assert!(unpack(&c).is_err(), "{i}"); assert!(unpack(&b[..i]).is_err()); } }
        // 検査の数字まで正しく作り直した、でたらめな中身
        let mut r = Rng::new(3); let mut pass = 0; for s in all() { use save::Bin; let mut raw = vec![]; s.w(&mut raw); for _ in 0..30_000 { let mut c = raw.clone(); for _ in 0..r.range(1, 4) { let i = r.below(c.len() as i32) as usize; c[i] = r.next() as u8; } let mut d = save::Rd(&c); if let Some(x) = Scenario::r(&mut d) { if let Ok(x) = unpack(&pack(&x)) { pass += 1; for q in &x.steps { q.goal_text(); q.reward_text(); } for n in &x.needs { for c in &n.of { x.cond_text(c); } } if pass % 20 == 0 { let mut g = Game::new(1, [None, None, None, None]); g.g.p = hero(); medals(&mut g.g.p, 9); g.import(pack(&x)); start(&mut g.g.p, &x); for d in 0..8 { let mut v = Dive::new(d, &mut g.g.p, &mut r); for f in 1..=DUNGEON[d].floors.min(9) { v.enter(f, &mut g.g.p, &mut r); } } } } } } }
        assert!(pass > 1000, "{pass}");
    }
    #[test] fn 中身は読めない() { for (b, s) in PRESET.iter().zip(all()) { let t = s.steps[0].name.as_bytes(); assert!(!b.windows(t.len()).any(|w| w == t)); } }
    #[test] fn 前の版の記録も読める() { let mut p = Player::new("a", true, false, 3); p.gold = 777; let b = save::encode(&p); let mut e = vec![]; save::Bin::w(&p.ex, &mut e); let body = &b[10..b.len() - e.len()]; let mut o = b"SLD2".to_vec(); o.extend(1u16.to_le_bytes()); o.extend(save::sum(body).to_le_bytes()); o.extend(body); let q: Player = save::decode(&o).unwrap(); assert_eq!((q.gold, q.ex.0.medals.len()), (777, 0)); }
    #[test] fn 置き場所の決まり() {
        let (v, put, bad) = library(vec![("ごみ.slsc".into(), vec![1, 2, 3])]); assert_eq!((v.len(), put.len(), bad.len()), (PRESET.len(), PRESET.len(), 1)); let (_, again, _) = library(put); assert!(again.is_empty());
        let mut s = all()[0].clone(); s.id = "mine".into(); s.title = "じぶんの話".into(); let mut g = Game::new(1, [None, None, None, None]); g.scenarios(vec![]); g.take_out(); assert!(g.import(pack(&s))); assert!(g.take_out().contains(&Out::KeepScenario("mine.slsc".into(), pack(&s)))); s.ver = 2; assert!(g.import(pack(&s))); s.ver = 1; assert!(!g.import(pack(&s))); assert_eq!(g.g.lib.len(), PRESET.len() + 1); assert!(!g.import(PRESET[0].to_vec())); assert!(!g.import(vec![0; 99999]));
        for bad in ["../x", "A", "", "a/b", "con.txt"] { s.id = bad.into(); assert!(unpack(&pack(&s)).is_err()); }
    }
    #[test] fn 作り方の文書の例はそのまま通る() { let t = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../scenarios/README.md")).unwrap(); let t = t.replace("\r\n", "\n"); let e = t.split("```text\n").nth(1).unwrap().split("```").next().unwrap(); scn::compile(e).unwrap(); }
    /// 前の話のクリアを、発動の条件・途中の依頼・結末のどれにも使える
    #[test] fn 続きものは前の話をクリアすると挑める() {
        let make = |id: &str, title: &str, need: &str, more: &str| { let t = format!("[シナリオ]\n印 = {id}\n題名 = {title}\n難易度 = 1\n推奨 = C\n目安 = 3日\n前書き = あ\n{need}\n勲章 = 盾 藍 紺 coin\n称号 = 旅人 / お金 5\n[依頼 a]\n名前 = 聞く\nすること = たずねる 宿屋\n[依頼 b]\n名前 = 思い出話\nおまけ = はい\n出現 = 済 a{more}\nすること = たずねる 薬局\n[ゴール g]\n名前 = 鍛冶屋へ\n出現 = 済 a\nすること = たずねる 鍛冶屋\n[結末 再会]\n条件 = クリア my_other よその話\n文 = あ\n[結末 おわり]\n文 = い\n"); unpack(&pack(&scn::compile(&t).unwrap())).unwrap() };
        let (one, two) = (make("my_saga1", "旅の話1", "", ""), make("my_saga2", "旅の話2", "条件 = クリア my_saga1 旅の話1", "; クリア my_saga1 旅の話1")); let lib: Vec<Entry> = [&one, &two].map(|s| Entry { s: s.clone(), file: String::new(), preset: false }).into();
        let mut p = hero(); let mut r = Rng::new(5); assert!(can_start(&p, &one) && !can_start(&p, &two)); assert_eq!(two.cond_text(&two.needs[0].of[0]), "「旅の話1」をクリア"); tell_posted(&mut p, &lib); let n = take_news(&mut p).join(""); assert!(n.contains("旅の話1") && !n.contains("旅の話2"));
        start(&mut p, &one); assert!(!can_start(&p, &two)); while act(&mut p, &mut r, &[0; 3], false) {} assert_eq!(finish(&mut p).unwrap().1.0, "おわり");
        let p2: Player = save::decode(&save::encode(&p)).unwrap(); assert!(can_start(&p2, &two)); tell_posted(&mut p, &lib); assert!(take_news(&mut p).join("").contains("旅の話2"));
        start(&mut p, &two); while act(&mut p, &mut r, &[0; 3], true) {} assert!(p.ex.0.run.as_ref().unwrap().done.iter().all(|d| *d)); finish(&mut p).unwrap(); assert_eq!(p.ex.0.medals.len(), 2);
    }
    #[test] fn 前の話の結末で続編が変わる() {
        let s: Vec<Scenario> = scn::SAGA.iter().map(|t| unpack(&pack(&scn::compile(t).unwrap())).unwrap()).collect(); let play = |p: &mut Player, k: usize| { let mut r = Rng::new(9); start(p, &s[0]); while act(p, &mut r, &[k; 3], true) {} finish(p).unwrap(); };
        for k in 0..2 { let mut p = hero(); assert!(!can_start(&p, &s[1]) && !can_start(&p, &s[2])); play(&mut p, k); let p: Player = save::decode(&save::encode(&p)).unwrap(); assert_eq!((can_start(&p, &s[1]), can_start(&p, &s[2])), (k == 0, k == 1)); }
        let mut p = hero(); play(&mut p, 0); play(&mut p, 1); assert!(can_start(&p, &s[1]) && can_start(&p, &s[2])); // もう一度挑んで別の結末も見れば、両方
    }
    /// 前の話の記録しだいで行きどまりになるものは、はじく
    #[test] fn 前の話しだいで行きどまりになるものは作れない() {
        let make = |start: &str, x: &str, y: &str, goal: &str| scn::compile(&format!("[シナリオ]\n印 = z\n題名 = z\n難易度 = 1\n推奨 = C\n目安 = 3日\n前書き = あ\n{start}\n勲章 = 盾 藍 紺 coin\n称号 = 旅人 / お金 5\n[依頼 x]\n名前 = x\n出現 = {x}\nすること = たずねる 宿屋\n[依頼 y]\n名前 = y\n出現 = {y}\nすること = たずねる 薬局\n[ゴール g]\n名前 = g\n出現 = {goal}\nすること = たずねる 鍛冶屋\n[結末 お]\n文 = い\n"));
        let (a, b, any) = ("結末 q あ / 話", "結末 q い / 話", "どれか(済 x, 済 y)"); let both = format!("条件 = どれか({a}, {b})");
        make(&both, a, b, any).unwrap(); assert!(make("条件 = クリア q 話", a, b, any).unwrap_err().contains("前の話")); assert!(make("", a, b, any).is_err()); assert!(make(&both, a, b, "済 x").is_err());
        make(&format!("条件 = {a}"), "クリア q 話", "クリア数 1", "済 x; 済 y").unwrap(); make("条件 = クリア数 3", "クリア数 2", a, "済 x").unwrap(); assert!(make("条件 = クリア数 2", "クリア数 3", a, "済 x").is_err());
    }
    #[test] fn 続きものの書きまちがいに気づく() {
        let d = std::env::temp_dir().join(format!("slime_saga_{}", std::process::id())); std::fs::create_dir_all(&d).unwrap(); let s = |t: &str| scn::compile(t).unwrap(); assert_eq!(scn::series(&s(scn::SAGA[1]), &d).unwrap(), ["saga1"]);
        std::fs::write(d.join("saga1.txt"), scn::SAGA[0]).unwrap(); assert!(scn::series(&s(scn::SAGA[1]), &d).unwrap().is_empty()); let e = scn::series(&s(&scn::SAGA[1].replace("saga1 卵をかえした", "saga1 卵をかえす")), &d).unwrap_err(); assert!(e.contains("卵を売った"), "{e}"); assert!(scn::series(&s(&scn::SAGA[1].replace("/ 竜の卵1", "/ 竜の卵")), &d).is_err()); std::fs::remove_dir_all(&d).unwrap();
    }
    #[test] fn ギルドのLvが足りないと挑めない() { for s in all() { let mut p = hero(); medals(&mut p, 5); let n = guild_lv(s.stars); p.town = [5; 5]; p.town[0] = n - 1; assert!(!can_start(&p, &s), "{}", s.title); p.town = [1; 5]; p.town[0] = n; assert!(can_start(&p, &s), "{}", s.title); } }
    #[test] fn ギルドを支援すると貼り出しを知らせる() { let e: Vec<Entry> = all().into_iter().map(|s| Entry { s, file: String::new(), preset: true }).collect(); let mut p = hero(); p.town[0] = 1; tell_posted(&mut p, &e); assert!(p.ex.0.news.is_empty()); p.gold = 9999; p.goo = 99; p.gem = 9; slime_core::town::invest(&mut p, 0).unwrap(); tell_posted(&mut p, &e); assert_eq!(p.ex.0.news.len(), 1); assert!(p.ex.0.news[0].contains("消えたプリン職人")); }
    #[test] fn 水に入ると一歩ごとに違う水音がする() { let mut r = Rng::new(5); let mut p = hero(); let mut last = ""; let (mut wet, mut n) = (0, 0); for _ in 0..40 { let mut v = Dive::new(1, &mut p, &mut r); v.foes.clear(); v.objs.clear(); let mut was = false; for _ in 0..60 { let c: Vec<_> = (0..4u8).filter(|k| { let (a, b) = [(0, 1), (0, -1), (1, 0), (-1, 0)][*k as usize]; matches!(v.tile(v.x + a, v.y + b), FLOOR | HAZARD) }).collect(); if c.is_empty() { break; } let d = *r.pick(&c); let o = (v.x, v.y); let ev = v.step(d, &mut p, &mut r); v.foes.clear(); let s: Vec<_> = ev.iter().filter_map(|e| if let Ev::Sfx(s) = e { s.starts_with("splash").then_some(*s) } else { None }).collect(); let now = v.tile(v.x, v.y) == HAZARD; if (v.x, v.y) == o { continue; } assert_eq!(s.len(), now as usize); if now { assert!(slime_core::sound::SES.iter().any(|x| x.0 == s[0])); if was { assert_ne!(s[0], last); n += 1; } last = s[0]; wet += 1; } was = now; } } assert!(wet > 50 && n > 10, "{wet} {n}"); }
    #[test] fn 級が足りないと挑めない() { let mut p = hero(); medals(&mut p, 5); p.rank = 4; for s in all() { assert!(!can_start(&p, &s)); } p.rank = 5; assert!(can_start(&p, &all()[0])); }
    #[test] fn 二度目はお金だけ半分で格は上がる() { let s = all()[0].clone(); let mut r = Rng::new(2); let mut p = hero(); let pick = vec![0; s.steps.len()]; start(&mut p, &s); p.day += 99; while act(&mut p, &mut r, &pick, false) {} finish(&mut p).unwrap(); assert_eq!(p.ex.0.medals[0].grade, 1); let (gp, gold) = (p.gp, p.gold); start(&mut p, &s); while act(&mut p, &mut r, &pick, true) {} let (i, _, new, up) = finish(&mut p).unwrap(); assert!(!new && up); assert_eq!((p.ex.0.medals[i].grade, p.ex.0.medals[i].times, p.gp), (3, 2, gp)); let all: i32 = s.steps.iter().flat_map(|q| &q.reward).filter(|r| r.kind == R_GOLD).map(|r| r.n / 2).sum(); assert_eq!(p.gold - gold, all); }
    #[test] fn 行きどまりのシナリオは作れない() { let t = std::fs::read_to_string(&scn::presets()[2]).unwrap(); assert!(scn::compile(&t.replace("出現 = どれか(済 trap, 済 detour)", "出現 = 済 trap")).unwrap_err().contains("たどり着けません")); assert!(scn::compile(&t.replace("条件 = 級 B; クリア数 1", "条件 = クリア数 1")).unwrap_err().contains("入れない")); }
}
