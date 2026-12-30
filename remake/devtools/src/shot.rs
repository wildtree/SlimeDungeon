//! 窓を開かずに画面を動かす: 画像の書き出しと、でたらめ操作での耐久試験。
use slime_core::{battle::*, data::*, dungeon::*, gfx::*, player::*, quest, rng::Rng, save, ui::*};
fn write(f: &Frame, p: &str) { let mut o = format!("P6 {} {} 255\n", W, H).into_bytes(); for c in &f.px { let v = f.pal[*c as usize]; o.extend([(v >> 8 & 15) as u8 * 17, (v >> 4 & 15) as u8 * 17, (v & 15) as u8 * 17]); } std::fs::write(p, o).unwrap(); }
fn key(c: char) -> Keys { let mut k = Keys::default(); match c { 'u' => k.up = true, 'd' => k.down = true, 'l' => k.left = true, 'r' => k.right = true, 'x' => k.ok = true, 'z' => k.cancel = true, 's' => k.menu = true, 'a' => k.sub = true, _ => {} } k }
struct R { g: Game, f: Frame, dir: String }
impl R {
    /// 文字ごとに一回押す。'.'は待ち、'@名前;'で撮影
    fn run(&mut self, s: &str) { let mut it = s.chars(); while let Some(c) = it.next() { if c == '@' { let n: String = it.by_ref().take_while(|c| *c != ';').collect(); for _ in 0..14 { self.g.tick(Keys::default()); } self.g.draw(&mut self.f); write(&self.f, &format!("{}/{}.ppm", self.dir, n)); continue; } let k = key(c); for _ in 0..3 { self.g.tick(k); } for _ in 0..if c == '.' { 40 } else { 12 } { self.g.tick(Keys::default()); } } }
}
/// 試し用に、C級まで育った記録を書き出す
/// 種を渡すと、進み具合のちがう記録になる
pub fn save(path: &str, seed: Option<u32>) { let mut v = veteran(); if let Some(n) = seed { let mut r = Rng::new(n * 7919 + 13); v.lv = 5 + r.below(45); v.rank = r.range(3, 9) as usize; v.hard = r.pct(30); v.base_hp = 40 * v.lv; v.st = 2 * v.lv; v.drops = r.below(90000); if r.pct(50) { v.boss = [1; 9]; } tale(&mut v, &mut r); } std::fs::write(path, save::encode(&v)).unwrap(); }
/// 16ビット機版(retro/)と一コマずつ比べるための記録。画面の検査の数と乱数の種を書き出す
pub fn trace(a: &[String]) {
    let rd = |p: &str| if p == "-" { None } else { Some(std::fs::read(p).unwrap()) }; let mut g = Game::new(a[0].parse().unwrap(), [rd(&a[1]), None, None, None]); g.g.web = true; g.scenarios(vec![]);
    let ks = std::fs::read(&a[2]).unwrap(); let every: usize = a[4].parse().unwrap(); let dump: usize = a.get(5).map_or(0, |s| s.parse().unwrap()); let mut f = Frame::new(); let mut o = String::new();
    const SONG: [&str; 9] = ["title", "town", "dungeon", "cavern", "palace", "battle", "boss", "requiem", "ending"];
    for (i, k) in ks.iter().enumerate() { let b = |n: u32| k >> n & 1 == 1; g.tick(Keys { up: b(0), down: b(1), left: b(2), right: b(3), ok: b(4), cancel: b(5), menu: b(6), sub: b(7) }); g.take_out(); let n = i + 1;
        if n % every == 0 || n == dump { g.draw(&mut f); let pal: Vec<u8> = f.pal.iter().flat_map(|c| c.to_le_bytes()).collect(); o += &format!("{} {:08x} {:08x} {}\n", n, save::sum(&f.px) ^ save::sum(&pal), g.g.rng.0, SONG.iter().position(|s| *s == g.g.song).unwrap()); if n == dump { let mut v = f.px.clone(); v.extend(pal); std::fs::write(&a[6], v).unwrap(); break; } } }
    std::fs::write(&a[3], o).unwrap();
}
fn veteran() -> Player {
    let mut p = Player::new("アルト", false, false, 7); let mut r = Rng::new(4); p.lv = 24; p.base_hp = 170; p.base_mp = 40; p.st = 22; p.wi = 14; p.te = 12; p.sp = 12; p.gold = 4820; p.day = 41; p.rank = 5; p.gp = 170; p.boss = [2, 1, 1, 1, 1, 0, 0, 0, 0]; p.town = [3, 3, 3, 2, 2]; p.perks = vec![3, 10, 6, 0]; p.mastery = [420, 40, 90, 10, 0]; p.quest_done = 23; p.dives = 38; p.drops = 6400;
    let mut w = Gear::new(SWORD, 5); w.plus = 2; w.affix = 1; w.cores[0] = Some((RED as u8, 2)); p.equip[0] = Some(w); let mut a = Gear::new(ARMOR, 4); a.cores[0] = Some((KNIGHT as u8, 1)); p.equip[1] = Some(a); let mut c = Gear::new(CHARM, 4); c.cores = vec![Some((HEALER as u8, 2)), Some((ICE as u8, 1))]; p.equip[2] = Some(c);
    for k in 0..12 { let mut g = Gear::new(k % 7, 3 + k % 3); g.affix = k; g.plus = k % 4; p.bag.push(g); p.add_core(k as usize, 1); p.add_core(k as usize, 1 + k as usize % 2); } p.items = [4, 3, 1, 2, 0, 2, 1, 2, 1, 1, 1, 1]; p.bag_size = 20; p.ore = [0, 3, 8, 6, 12, 9, 0, 0]; p.ore_seen = [true, true, true, true, true, true, false, false]; p.goo = 64; p.gem = 3; p.herb = [9, 4, 6]; for (i, k) in p.kills.iter_mut().enumerate() { *k = [120, 44, 31, 18, 22, 9, 14, 6][i % 8] * (i < 18 || i == 21) as i32; } p.kills[22] = 2; for t in [1, 3, 5, 14] { p.titles[t] = true; } quest::new_day(&mut p, &mut r); for q in p.quests.iter_mut().take(3) { q.taken = true; } p.quests[0].prog = p.quests[0].n; let d = p.derived(); p.hp = d.maxhp * 7 / 10; p.mp = d.maxmp * 8 / 10; p
}
pub fn shots(dir: &str) {
    std::fs::create_dir_all(dir).unwrap(); let new = |s: [Option<Vec<u8>>; 4]| R { g: Game::new(12345, s), f: Frame::new(), dir: dir.into() };
    let mut r = new([None, None, None, None]); r.run("...@01title;x@02slot;x@03sex;x@04name;"); r.run("s@04name2;x@05mode;x..@06welcome;xxxx.@07walk;xx@08quests;xz"); r.run("zd@09shop;xdx@10gear;xx@11bought;z"); r.run("zuudxx.");
    let v = veteran(); let mut r = new([Some(save::encode(&v)), None, None, None]); r.run("..x@12load;x..@13town;x@14guild;x@15quests;zdx@16report;zzdxd"); r.run("x@17buygear;zdx@18sell;zz"); r.run("dx@19smith;xddd@20craft;x@21kind;zzdx@22plus;zz"); r.run("dx@23pharm;x@24brew;zdx@25fuse;zz"); r.run("dx@26inn;dx@27meal;z"); r.run("s@28equip;xdx@29core;zz"); r.run("d@30items;d@31magic;d@32card;dx@33dex;ddddddd@34dex2;zd@35quest;s"); r.run("ux.@36sleep;x.@37level;x.xxz.d@38gate;xdddd@39gate2;");
    // ダンジョン各種
    for d in 0..8 { let mut v = veteran(); v.rank = 9; v.boss = [1; 9]; v.lv = 40; v.omens = [d as u8; 8]; let mut r = new([Some(save::encode(&v)), None, None, None]); r.run("..xx.uxxx"); r.g.g.p.hp = 900; if r.g.g.dive.is_none() { panic!("ダンジョンに入れない {d}"); } let mut dv = Dive::new(d, &mut r.g.g.p, &mut r.g.g.rng); if d % 2 == 1 { dv.reveal(); } if d == 6 { dv.enter(8, &mut r.g.g.p, &mut r.g.g.rng); } r.g.g.dive = Some(dv); r.run(&format!("@{}field;", 40 + d));
        // 戦闘
        let dv = r.g.g.dive.as_mut().unwrap(); let (x, y) = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().map(|(a, b)| (dv.x + a, dv.y + b)).find(|(a, b)| dv.tile(*a, *b) != WALL).unwrap(); let sp = [GREEN, BLUE, BOMB, KNIGHT, MIST, MIRROR, BOSS0 + 6, BOSS0 + 7][d]; let mates: Vec<usize> = [vec![PUDDING, SOIL], vec![POISON, SLEEPY], vec![RED, SPIKE, RUBBER], vec![YELLOW, HEALER, MAGE], vec![SHADOW, METAL], vec![ICE, JEWEL, MIMIC], vec![], vec![]][d].clone(); dv.foes.clear(); dv.foes.push(Foe { x, y, ox: x, oy: y, sp, var: if d == 1 { 5 } else { 0 }, awake: true, boss: sp >= BOSS0, mates, duel: None }); let dir = if x > dv.x { 'r' } else if x < dv.x { 'l' } else if y > dv.y { 'd' } else { 'u' };
        r.run(&format!("{dir}.....@{}battle;", 50 + d)); r.run(["xx.@58hit;", "dx@59tech;", "ddx@60spell;", "dddx@61item;", "x@62target;", "ddddx.@63guard;", "x.@64boss;", "x..@65last;"][d]); let _ = Act::Guard; }
    // 決着の画面: 6=王さま 7=真のぬし 8=力つきる
    for k in [6usize, 7, 8] {
        let mut v = veteran(); v.lv = 40; v.st = 900; v.hard = k == 8; let mut r = new([Some(save::encode(&v)), None, None, None]); r.run("..xx.uxxx"); r.g.g.p.rank = 9;
        let (d, f) = if k == 7 { (7, 30) } else { (6, 8) }; let mut dv = Dive::new(d, &mut r.g.g.p, &mut r.g.g.rng); dv.enter(f, &mut r.g.g.p, &mut r.g.g.rng); dv.foes.truncate(1); dv.foes[0].x = dv.x; dv.foes[0].y = dv.y - 2; if k == 8 { r.g.g.p.st = 1; } r.g.g.dive = Some(dv); r.run("uu..");
        for n in 0..9 { for _ in 0..if k == 8 { if n > 6 { 3 } else { 1 } } else if n == 0 { 14 } else { 3 } { r.g.g.p.hp = if k == 8 { 1 } else { 9999 }; r.run("x."); } r.run(&format!("@{}end{};", k * 10 + 10 + n, k)); }
    }
}
/// シナリオと勲章の画面
pub fn tales(dir: &str) {
    use slime_core::scenario::*; std::fs::create_dir_all(dir).unwrap(); let open = |p: &Player| { let mut g = Game::new(99, [Some(save::encode(p)), None, None, None]); g.g.can_pick = true; g.g.can_open = true; g.scenarios(vec![]); R { g, f: Frame::new(), dir: dir.into() } }; let lib: Vec<Scenario> = PRESET.iter().map(|b| unpack(b).unwrap()).collect();
    let mut r = open(&veteran()); r.run("..xx.xx@01posted;xz"); r.run("dddd@02guild;x@03board;d@04board2;dddd@05add;uuuuuxdx@06intro;xxxx@07story;d@08hint;zz"); r.run("zuudddddx@09visit;xxxx"); r.run("zs.dddddd@10tab;x@11view;zd@12shelf0;s");
    // 結末で枝分かれする続きもの
    let saga: Vec<Vec<u8>> = crate::scn::SAGA.iter().map(|t| pack(&crate::scn::compile(t).unwrap())).collect(); let mut v = veteran(); let s = unpack(&saga[0]).unwrap(); start(&mut v, &s); let u = v.ex.0.run.as_mut().unwrap(); u.done = vec![true; 3]; u.open = vec![true; 3]; u.choice = vec![0, 1, 0]; finish(&mut v).unwrap();
    let mut r = open(&v); for b in saga { assert!(r.g.import(b)); } r.run("xxx"); r.run("..xx.x@60saga;xx.ddddx@61saga;u@62saga;");
    // ギルドのLvが足りないとき、支援して貼り出されるまで
    let mut v = veteran(); v.town[0] = 1; let mut r = open(&v); r.run("..xx.x..@13noguild;"); r.run("ddddx@14lock;x..@15locked;xz"); r.run("d..@16invest;x..@17up;x..@18news;x..@19after;");
    // 決闘
    for (k, i) in [(0usize, 4usize), (2, 7), (3, 7)] { let mut v = veteran(); v.rank = 9; v.boss = [1; 9]; v.base_hp = 700; start(&mut v, &lib[k]); let run = v.ex.0.run.as_mut().unwrap(); run.open[i] = true; for j in 0..i { run.open[j] = true; run.done[j] = lib[k].steps[j].opts.is_empty(); } let t = lib[k].steps[i].task.clone(); let mut r = open(&v); r.run("..xx.uxxx"); let g = &mut r.g.g; let mut d = Dive::new(t.d as usize, &mut g.p, &mut g.rng); d.enter(t.f, &mut g.p, &mut g.rng); let (x, y) = (d.x, d.y); let q = [(1, 0), (-1, 0), (0, 1), (0, -1)].into_iter().find(|(a, b)| d.tile(x + a, y + b) != WALL).unwrap(); d.foes.retain(|f| f.duel.is_some()); let f = &mut d.foes[0]; (f.x, f.y) = (x + q.0, y + q.1); d.look(&g.p); g.dive = Some(d); r.run(&format!("@{}duelfield;", 20 + k * 5)); r.run(match q { (1, 0) => "r", (-1, 0) => "l", (0, 1) => "d", _ => "u" }); r.run(&format!("...@{}word;.....@{}duel;x..@{}hit;", 21 + k * 5, 22 + k * 5, 23 + k * 5));
        r.g.g.p.st = 9000; r.g.g.p.hp = 9999; for _ in 0..30 { r.g.g.p.hp = 9999; r.run("x."); } r.run(&format!("@{}after;", 24 + k * 5)); }
    // 選択
    for (k, s) in lib.iter().enumerate() { for (i, _) in s.steps.iter().enumerate().filter(|x| !x.1.opts.is_empty()) { let mut v = veteran(); v.rank = 9; v.boss = [1; 9]; start(&mut v, s); let u = v.ex.0.run.as_mut().unwrap(); for j in 0..i { u.open[j] = true; u.done[j] = s.steps[j].opts.is_empty(); } u.open[i] = true; u.done[i] = false; let mut r = open(&v); r.run("..xx.x"); r.run("..x..zz..x..zzx..ddddx.."); r.run(&format!("@6{k}{i}list;")); r.run(&format!("dx....@6{k}{i}ask;dx...@6{k}{i}sure;dx...@6{k}{i}then;")); } }
    // 結びと授与、飾り棚
    let mut v = veteran(); v.rank = 9; v.boss = [1; 9]; for (k, s) in lib.iter().enumerate().take(4) { start(&mut v, s); let r = v.ex.0.run.as_mut().unwrap(); r.done = vec![true; s.steps.len()]; r.choice = vec![1; s.steps.len()]; if k == 1 { r.done[6] = false; } if k > 1 { let u = v.ex.0.run.as_mut().unwrap(); u.day -= 99; if k == 2 { u.done[3] = false; } } finish(&mut v).unwrap(); }
    start(&mut v, &lib[4]); let u = v.ex.0.run.as_mut().unwrap(); u.done = vec![true; 7]; u.open = vec![true; 7]; u.choice = vec![1; 7]; let mut r = open(&v); r.run("..xx.x@40g;xddddx@41end;.x..@42end2;x..@43drop;....@44medal;..x..@45back;zz"); r.run("s.uu@50tab;x@51shelf;r@52sel;x@53zoom;x@54wear;d@55read;zdrrr@56none;zs"); r.run("zz.xxdddx@57titles;uu@58titles2;");
}
/// 猿用: どこかまで進んだシナリオと、いくつかの勲章を持たせる
fn tale(v: &mut Player, r: &mut Rng) {
    use slime_core::scenario::*; for b in PRESET { if r.pct(50) { let s = unpack(b).unwrap(); start(v, &s); let n = s.steps.len(); let run = v.ex.0.run.as_mut().unwrap(); run.choice = s.steps.iter().map(|q| if q.opts.is_empty() { 0 } else { r.range(1, q.opts.len() as i32) as u8 }).collect(); run.open = vec![true; n]; run.done = vec![true; n]; if r.pct(60) { finish(v); } else { let g = s.goal(); if r.pct(50) { run.done[g] = false; } for i in 0..n { if r.pct(40) { run.done[i] = false; } } return; } } }
}
pub fn monkey(n: u32) {
    let hs: Vec<_> = (0..n).map(|s| std::thread::spawn(move || { let mut r = Rng::new(s * 7919 + 13); let v = match s % 3 { 0 => None, _ => { let mut v = veteran(); if s % 3 == 2 { v.rank = 9; v.boss = [1; 9]; v.hard = s % 2 == 0; v.lv = 45; v.base_hp = 700; v.st = 90; } Some(save::encode(&v)) } }; let mut g = Game::new(s + 1, [v, None, None, None]); g.scenarios(vec![]); let (mut tales, mut medals) = (0, 0); let mut f = Frame::new(); let (mut dives, mut saves, mut fights) = (0, 0, 0); let mut was = false;
        for t in 0..400_000u32 { if t % 8000 == 7999 { let mut v = veteran(); v.lv = 5 + r.below(45); v.rank = r.range(3, 9) as usize; v.hard = r.pct(30); v.base_hp = 40 * v.lv; v.st = 2 * v.lv; v.drops = r.below(90000); tale(&mut v, &mut r); g = Game::new(t + s, [Some(save::encode(&v)), None, None, None]); g.g.can_pick = r.pct(50); g.scenarios(vec![]); } let ks = ['u', 'd', 'l', 'r', 'x', 'x', 'x', 'x', 'z', 's', '.', 'a']; let c = *r.pick(&ks); let hold = if "udlr".contains(c) { r.range(2, 30) } else { 2 }; for _ in 0..hold { g.tick(key(c)); } g.tick(Keys::default()); if t % 7 == 0 { g.draw(&mut f); assert!(f.px.iter().all(|p| *p < 16)); }
            let d = g.g.dive.is_some(); if d && !was { dives += 1; } was = d; for o in g.take_out() { match o { Out::Save(k, b) if k < 3 => { saves += 1; assert!(save::decode::<Player>(&b).is_some()); } Out::Se("encounter") => fights += 1, _ => {} } } let p = &g.g.p; tales += p.ex.0.run.is_some() as u32; medals = medals.max(p.ex.0.medals.len()); assert!(p.gold >= 0 && p.goo >= 0 && p.gem >= 0 && p.herb.iter().all(|h| *h >= 0) && p.ore.iter().all(|h| *h >= 0) && p.mp >= 0 && p.items.iter().all(|i| *i >= 0), "負の値 {p:?}"); }
        println!("猿{s}: 冒険{dives} 戦闘{fights} 記録{saves} 物語{}% 勲章{medals} Lv{} {}日目 G{} ランク{}", tales / 4000, g.g.p.lv, g.g.p.day, g.g.p.gold, RANK[g.g.p.rank]); })).collect();
    let mut bad = 0; for h in hs { if h.join().is_err() { bad += 1; } } println!("異常終了 {bad}/{n}"); if bad > 0 { std::process::exit(1); }
}
#[cfg(test)]
#[test] fn 名前は八文字まで登録できて記録に残る() {
    let mut r = R { g: Game::new(1, [None, None, None, None]), f: Frame::new(), dir: String::new() };
    r.run("...xxx"); r.run("zzz"); r.run("xxxxxxxxx"); r.run("sx"); r.run("x.."); // おまかせ名は3文字以下。消してから「あ」を9回
    assert_eq!(r.g.g.p.name, "あ".repeat(8));
    let b = r.g.take_out().into_iter().find_map(|o| match o { Out::Save(0, b) => Some(b), _ => None }).unwrap(); assert_eq!(save::decode::<Player>(&b).unwrap().name.chars().count(), 8);
}
/// 一覧が窓より長くても、カーソルの行はいつも見えている
#[cfg(test)]
#[test] fn 長い一覧はカーソルについて送られる() {
    // 選ばれている行の地の色(6)が、一覧の窓の中にあるか
    let lit = |r: &mut R, x: usize, y: usize, w: usize, h: usize| { r.g.draw(&mut r.f); (y..y + h).any(|yy| (x..x + w).filter(|xx| r.f.px[yy * W as usize + xx] == 6).count() > w * 2 / 3) };
    let mut v = veteran(); for c in v.cores.iter_mut() { *c = [2; 5]; } for k in 0..15 { v.bag.push(Gear::new(SWORD, k % 7 + 1)); }
    let mut n = v.items.iter().filter(|n| **n > 0).count(); for i in v.items.iter_mut().filter(|n| **n == 0) { *i = 1; n += 1; }
    let open = |v: &Player| { let mut r = R { g: Game::new(1, [Some(save::encode(v)), None, None, None]), f: Frame::new(), dir: String::new() }; r.run("..xx."); r };
    for (keys, n) in [("sxdx", 1 + N_CORES * 5), ("sxx", 15)] { let mut r = open(&v); r.run(keys); for k in 0..n + 2 { assert!(lit(&mut r, 384, 36, 236, 162), "{keys} {k}"); r.run("d"); } r.run("u"); for k in 0..n { assert!(lit(&mut r, 384, 36, 236, 162), "{keys} 戻り{k}"); r.run("u"); } for c in "rrrrlllrlr".chars() { r.run(&c.to_string()); assert!(lit(&mut r, 384, 36, 236, 162), "{keys} {c}"); } }
    // 戦闘中の道具
    let mut r = open(&v); r.run("uxxx"); let mut dv = Dive::new(0, &mut r.g.g.p, &mut r.g.g.rng); let (d, x, y) = [('r', 1, 0), ('l', -1, 0), ('d', 0, 1), ('u', 0, -1)].into_iter().map(|(c, a, b)| (c, dv.x + a, dv.y + b)).find(|(_, a, b)| dv.tile(*a, *b) != WALL).unwrap(); dv.foes.clear(); dv.foes.push(Foe { x, y, ox: x, oy: y, sp: GREEN, var: 0, awake: true, boss: false, mates: vec![], duel: None }); r.g.g.dive = Some(dv);
    r.run(&format!("{d}..........")); r.run("dddx"); for k in 0..n { assert!(lit(&mut r, 412, 264, 212, 90), "道具 {k}"); r.run("d"); }
}
/// いちばん下から売りつづけても、一覧の下が空かない
#[cfg(test)]
#[test] fn 行が減った一覧は上に詰まる() {
    let mut v = veteran(); v.bag.clear(); v.items = [0; N_ITEMS]; v.goo = 0; v.gem = 0; v.bag_size = 20; for k in 0..20 { v.bag.push(Gear::new(SWORD, k % 5 + 1)); }
    let mut r = R { g: Game::new(1, [Some(save::encode(&v)), None, None, None]), f: Frame::new(), dir: String::new() }; r.run("..xx."); r.run("dxddx"); r.run("u"); let mut last = 0;
    while r.g.g.p.bag.len() > 1 { r.g.draw(&mut r.f); let n = r.g.g.p.bag.len(); if n == last { r.run("x"); continue; } last = n;
        let shown = (0..11).filter(|k| (90 + k * 18..107 + k * 18).any(|y| (412..620).any(|x| r.f.px[y * W as usize + x] == 4))).count(); assert_eq!(shown, n.min(11), "残り{n}"); r.run("x."); }
}
/// 条件や文が多いシナリオでも、掲示板の下の段に重ならない
#[cfg(test)]
#[test] fn 掲示板の条件は枠からはみ出さない() {
    use slime_core::scenario::*; let c = |kind, a, b| Cond { kind, a, b, s: String::new(), t: String::new() }; let one = |x| Need { n: 1, of: vec![x] };
    let many = vec![one(c(C_LV, 20, 0)), one(c(C_BOSS, 1, 0)), Need { n: 2, of: (1..9).map(|k| c(C_QUESTS, k * 40, 0)).collect() }, one(c(C_ABYSS, 5, 0)), one(c(C_CLEARS, 1, 0))];
    for (lines, n) in [(1, 5), (6, 0), (6, 1), (6, 2), (6, 5), (3, 3), (1, 3)] {
        let mut v = veteran(); v.town[0] = 5; let mut g = Game::new(1, [Some(save::encode(&v)), None, None, None]); g.scenarios(vec![]); let mut r = R { g, f: Frame::new(), dir: String::new() };
        r.run("..xx.xx"); r.run("zzz"); r.run("uuuuuuuuuuuu.."); r.run("xddddx"); let s = &mut r.g.g.lib[0].s; let k = s.goal(); s.steps[k].text = "あ".repeat(20 * lines); s.needs = many[..n].to_vec(); check(s).unwrap(); r.run("."); r.g.draw(&mut r.f);
        let px = |x: usize, y: usize| r.f.px[y * W as usize + x]; assert_eq!(px(400, 330), 2, "掲示板を開けていない"); let bg = px(288, 329); for y in 325..330 { for x in 290..620 { assert_eq!(px(x, y), bg, "{lines}行 条件{n} ({x},{y})"); } }
    }
}
