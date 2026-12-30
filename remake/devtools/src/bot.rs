//! 自動で遊んでバランスを測る。ほどほどに考えて遊ぶ人を想定している。
use slime_core::{battle::*, data::*, dungeon::*, player::*, quest, rng::Rng, town};
fn threat(b: &Battle, p: &Player) -> i32 { b.alive().iter().map(|i| { let e = &b.en[*i]; let d = p.derived().def; let a = e.atk * e.atk / (e.atk + d); if e.stun || e.sleep > 0 { return 0; } match e.intent { Intent::Atk | Intent::Magic(_) | Intent::Steal => a, Intent::Big => a * 23 / 10, Intent::Boom => a * 5, _ => 0 } }).sum() }
fn decide(b: &Battle, p: &Player) -> Act {
    let d = p.derived(); let al = b.alive(); let th = threat(b, p);
    let sp = p.spells(); let have = |k: usize| sp.iter().find(|s| s.0 as usize == k && p.mp >= spell_cost(s.0, s.1)).copied();
    if p.hp < d.maxhp * 45 / 100 || p.hp <= th {
        if b.boss && al.iter().any(|i| b.en[*i].intent == Intent::Big) && p.hp > th * 4 / 10 { return Act::Guard; }
        if let Some(s) = have(HEALER) { return Act::Spell(s.0, s.1, 0); }
        let miss = d.maxhp - p.hp;
        for i in [HIPOTION, POTION, ELIXIR] { if p.items[i] > 0 && (i != POTION || miss < 90 || p.items[HIPOTION] == 0) { return Act::Item(i, 0); } }
        if let Some(s) = have(GREEN) { return Act::Spell(s.0, s.1, 0); }
        if !b.boss && p.hp < d.maxhp / 4 { return if p.items[SMOKE] > 0 { Act::Item(SMOKE, 0) } else { Act::Flee }; }
    }
    if al.iter().any(|i| matches!(b.en[*i].intent, Intent::Big | Intent::Boom)) && th > d.maxhp / 5 { return Act::Guard; }
    if (b.poison && p.items[ANTIDOTE] > 0) && b.turn < 4 { return Act::Item(ANTIDOTE, 0); }
    // 倒しやすい順
    let t = *al.iter().min_by_key(|i| { let e = &b.en[**i]; let pr = match e.sp { HEALER => 40, BOMB => 30, KNIGHT => 60, METAL => 150, _ => 100 }; e.hp * pr / 100 }).unwrap();
    for k in p.techs().into_iter().rev() { let tc = &TECH[p.weapon() as usize][k]; if tc.hits == 0 || p.mp < tc.mp { continue; } let en = al.iter().map(|i| b.en[*i].hp).sum::<i32>(); if (tc.all && al.len() >= 2 || !tc.all && (b.boss || en > d.atk * 2)) && p.mp > d.maxmp / 4 { return Act::Tech(k, t); } }
    if p.weapon() == STAFF || p.mp > d.maxmp * 2 / 3 { let mirror = al.iter().any(|i| b.en[*i].sp == MIRROR || b.en[*i].mirror); if !mirror { let mut best = None; for s in &sp { let x = &SPELL[s.0 as usize]; if x.pow >= 80 && p.mp >= spell_cost(s.0, s.1) { let sc: i32 = al.iter().map(|i| if x.elem > 0 && b.en[*i].weak == x.elem { 150 } else if x.elem > 0 && SPECIES[b.en[*i].sp].resist == x.elem { 50 } else { 100 }).sum::<i32>() * x.pow; if best.is_none_or(|(q, _)| sc > q) { best = Some((sc, *s)); } } } if let Some((_, s)) = best { if p.weapon() == STAFF || al.len() > 1 { return Act::Spell(s.0, s.1, t); } } } }
    Act::Attack(t)
}
pub fn fight(dv: &mut Dive, i: usize, adv: i32, p: &mut Player, r: &mut Rng, turns: &mut i32) -> Outcome {
    let mut b = Battle::new(dv, i, adv, p, r); let mut g = 0;
    loop { while b.busy() && b.out == Outcome::Going { b.step(p, r); } if b.out != Outcome::Going { break; } let a = if b.can_act() { decide(&b, p) } else { Act::Sleep }; b.begin(a, p, r); g += 1; if g > 300 { return Outcome::Fled; } }
    *turns += b.turn; dv.guts = b.guts_used(); if b.out == Outcome::Win { b.spoils(p, dv.d, r); dv.kills += 1; if dv.foes[i].boss { let (x, y) = (dv.foes[i].x, dv.foes[i].y); dv.objs.push((x, y, Obj::BigChest)); } } dv.foes.remove(i); b.out
}
fn walk(dv: &mut Dive, tx: i32, ty: i32, p: &mut Player, r: &mut Rng, st: &mut S) -> Option<Ev> {
    let mut ice = None; for _ in 0..200 {
        let mut sm = dv.map; for (i, t) in sm.iter_mut().enumerate() { if *t == HAZARD && i as i32 != ty * N + tx && i as i32 != dv.y * N + dv.x { *t = WALL; } } let mut ds = distances(&sm, tx, ty); if ds[(dv.y * N + dv.x) as usize] < 0 { ds = distances(&dv.map, tx, ty); } let c = ds[(dv.y * N + dv.x) as usize]; if c <= 0 { return None; }
        if DUNGEON[dv.d].hazard == HZ_ICE { let t = (0..4usize).filter_map(|k| dv.slide(dv.x, dv.y, k).map(|(a, b)| (k, dv.route(a, b)[(ty * N + tx) as usize]))).filter(|x| x.1 >= 0).min_by_key(|x| x.1); ice = t.map(|x| x.0 as u8); if ice.is_none() { return None; } }
        let mut dir = 0; for (k, (a, b)) in [(0, 1), (0, -1), (1, 0), (-1, 0)].iter().enumerate() { let (x, y) = (dv.x + a, dv.y + b); if dv.tile(x, y) != WALL && ds[(y * N + x) as usize] == c - 1 { dir = k as u8; } }
        if let Some(k) = ice { dir = k; } for e in dv.step(dir, p, r) { match e { Ev::Battle(i, a) => { let mut t = 0; let o = fight(dv, i, a, p, r, &mut t); st.turns += t; st.fights += 1; if o == Outcome::Lose { return Some(Ev::Ko); } dv.look(p); if p.hp * 3 < p.derived().maxhp { return Some(Ev::Msg("weak".into())); } break; } Ev::Ko => return Some(Ev::Ko), Ev::Stairs(k) if (dv.x, dv.y) == (tx, ty) => return Some(Ev::Stairs(k)), _ => {} } }
        st.steps += 1;
    } None
}
#[derive(Default)] pub struct S { turns: i32, fights: i32, steps: i32 }
fn gear_score(g: &Gear) -> i32 { g.power() * 10 + g.cores.len() as i32 * 12 + (g.affix > 0) as i32 * 8 }
fn outfit(p: &mut Player, w: u8) {
    for s in 0..3 { loop { let cur = p.equip[s].as_ref().map_or(-1, gear_score); let b = p.bag.iter().enumerate().filter(|(_, g)| if s == 0 { g.kind == w } else { g.slot() == s }).max_by_key(|(_, g)| gear_score(g)).map(|(i, g)| (i, gear_score(g))); match b { Some((i, sc)) if sc > cur => { let g = p.bag.remove(i); if let Some(mut o) = p.equip[s].replace(g) { town::back_cores(p, &o); for c in &mut o.cores { *c = None; } p.bag.push(o); } } _ => break } } }
    let pref: [&[usize]; 3] = [&[SPIKE, KNIGHT, GREEN, RED, YELLOW, POISON, BLUE], &[KNIGHT, GREEN, RUBBER, HEALER, ICE, POISON], &[HEALER, GREEN, BOMB, ICE, RED, YELLOW, BLUE, SOIL]];
    for s in 0..3 { let Some(mut g) = p.equip[s].take() else { continue }; town::back_cores(p, &g); let n = g.cores.len(); g.cores = vec![None; n]; let mut k = 0; for c in pref[s] { if k >= n { break; } if s == 2 && *c == GREEN && g.cores.contains(&Some((HEALER as u8, 1))) && n < 3 { continue; } for l in (1..=5).rev() { if p.cores[*c][l - 1] > 0 { p.cores[*c][l - 1] -= 1; g.cores[k] = Some((*c as u8, l as u8)); k += 1; break; } } } p.equip[s] = Some(g); }
    while p.bag.len() > 12 { let _ = if p.bag[0].tier > 1 { town::melt(p, 0) } else { town::sell_gear(p, 0) }; }
}
fn town_phase(p: &mut Player, r: &mut Rng, w: u8) {
    town::sleep(p, r); while p.pending_lv > 0 { let c = p.level_choices(r); let pr: &[u8] = if w == STAFF { &[3, 4, 5, 2, 1, 0] } else { &[0, 4, 1, 2, 5, 3] }; let k = pr.iter().find(|x| c.contains(x)).copied().unwrap_or(c[0]); p.level_up(k); }
    let mut i = 0; while i < p.quests.len() { if p.quests[i].taken && p.quests[i].done(p) { quest::report(p, i); } else { i += 1; } } while quest::rank_ready(p) { p.rank += 1; }
    while p.quests.iter().filter(|q| q.taken).count() < quest::quest_cap(p) { let Some(q) = p.quests.iter_mut().find(|q| !q.taken) else { break }; q.taken = true; } quest::refill(p, r);
    for t in (1..8).rev() { for k in [w, ARMOR, CHARM] { let best = p.equip.iter().flatten().chain(p.bag.iter()).filter(|g| g.kind == k).map(|g| g.power()).max().unwrap_or(0); if Gear::new(k, t as u8).power() > best { let _ = town::craft(p, k, t); } } }
    if p.equip[0].is_none() || p.weapon() != w { let g = Gear::new(w, 0); let _ = town::buy_gear(p, &g); } outfit(p, w);
    for s in 0..3 { for _ in 0..2 { let _ = town::strengthen(p, Some(s), 0); } }
    for k in 0..N_CORES { for l in 1..5 { while p.cores[k][l - 1] >= 3 && p.gold > 600 && town::fuse(p, k, l).is_ok() {} } }
    for pl in [SMITH, SHOP, PHARM, INN, GUILD] { let l = p.town[pl] as usize; if l < 5 && p.gold > UP_GOLD[l] + 300 + p.lv * 20 { let _ = town::invest(p, pl); } }
    if let Some(c) = town::bag_price(p) { if p.gold > c * 2 { let _ = town::buy_bag(p); } }
    for i in [ANTIDOTE, ETHER, HIETHER, RETURN, FIREBOTTLE, SMOKE, SLEEPDUST, MAPSCROLL, SNACK] { while p.items[i] > (i == RETURN || i == ANTIDOTE || i == SMOKE || w == STAFF && i == ETHER) as i32 { p.items[i] -= 1; p.gold += ITEM[i].price / 3; } }
    let big = p.derived().maxhp > 110; if big && p.town[SHOP] >= 2 { while p.items[HIPOTION] < p.bag_size - 3 && p.gold > 400 { if p.item_count() >= p.bag_size { if p.items[POTION] > 0 { p.items[POTION] -= 1; } else { break; } } if town::buy_item(p, HIPOTION).is_err() { break; } } }
    while p.items[POTION] + p.items[HIPOTION] < p.bag_size - 3 && p.gold > 60 && town::brew(p, 0).is_ok() {} while p.items[POTION] + p.items[HIPOTION] < p.bag_size - 3 && p.gold > 60 && town::buy_item(p, POTION).is_ok() {} if p.items[ANTIDOTE] == 0 { let _ = town::buy_item(p, ANTIDOTE); }
    if p.gold > 1500 { let _ = town::eat(p, 1); }
}
pub fn play(seed: u32, w: u8, max: i32, v: bool) -> (Vec<(i32, i32, i32)>, Player, S) { play_until(seed, w, max, v, |_| false) }
fn play_until(seed: u32, w: u8, max: i32, v: bool, stop: impl Fn(&Player) -> bool) -> (Vec<(i32, i32, i32)>, Player, S) {
    let mut r = Rng::new(seed); let mut p = Player::new("ボット", false, false, seed); quest::new_day(&mut p, &mut r); let mut st = S::default(); let mut mile = vec![(0, 0, 0); 8]; let mut lost = [0i32; 8]; let mut tries = [0i32; 8];
    while p.dives < max && p.boss[7] == 0 {
        town_phase(&mut p, &mut r, w); if stop(&p) { break; }
        // 適正なところ。負けた主には少し育ててから再挑戦
        let mut d = 0; for k in 0..N_DUNGEONS { let need = DUNGEON[k].lv - 1 - DUNGEON[k].lv / 8; if p.dungeon_open(k) && p.lv >= need { d = k; if p.boss[k] == 0 { break; } } }
        let mut dv = Dive::new(d, &mut p, &mut r); let mut ko = false; let mut why = 0;
        'dive: loop {
            let weak = |p: &Player| { let h = p.derived().maxhp; let pots = p.items[POTION] * (h / 4).max(40) + p.items[HIPOTION] * (h / 2).max(120); p.hp * 2 < h && pots < h / 2 };
            let mut bail = false;
            if !dv.boss_floor { for _ in 0..12 { if weak(&p) { bail = true; break; } let ds = distances(&dv.map, dv.x, dv.y); let t = dv.objs.iter().filter(|o| matches!(o.2, Obj::Chest | Obj::Herb(_) | Obj::Lost | Obj::Mimic) || o.2 == Obj::Fountain && p.hp * 3 < p.derived().maxhp * 2).map(|o| (o.0, o.1)).chain(dv.foes.iter().take(4).map(|f| (f.x, f.y))).filter(|(x, y)| ds[(y * N + x) as usize] > 0).min_by_key(|(x, y)| ds[(y * N + x) as usize]); let Some((x, y)) = t else { break }; match walk(&mut dv, x, y, &mut p, &mut r, &mut st) { Some(Ev::Ko) => { ko = true; break 'dive; } Some(Ev::Msg(_)) => { while p.hp * 3 < p.derived().maxhp * 2 && (p.items[HIPOTION] > 0 || p.items[POTION] > 0) { let i = if p.items[HIPOTION] > 0 { HIPOTION } else { POTION }; p.items[i] -= 1; use_item(&mut p, i); } } _ => {} } } }
            else { if p.lv < (dv.lv() * 9 / 10 - 1).min(46) + lost[(dv.foes[0].sp - BOSS0).min(7)].min(3) || p.items[POTION] + p.items[HIPOTION] < p.bag_size / 3 { why = 1; break; } while p.hp * 4 < p.derived().maxhp * 3 && p.items[POTION] + p.items[HIPOTION] > 0 { let i = if p.items[POTION] > 0 { POTION } else { HIPOTION }; p.items[i] -= 1; use_item(&mut p, i); } let f = dv.foes[0].clone(); let sp = f.sp; if let Some(Ev::Ko) = walk(&mut dv, f.x, f.y, &mut p, &mut r, &mut st) { ko = true; lost[sp - BOSS0] += 1; tries[sp - BOSS0] += 1; break; } let k = sp - BOSS0; if p.boss[k] > 0 && mile[k].0 == 0 { mile[k] = (p.dives, p.lv, p.faints); if v { println!("  {} 撃破: 冒険{} Lv{} 倒れ{} 金{} 町{:?} ぬし負け{:?} 攻{} 守{} HP{}", SPECIES[sp].name, p.dives, p.lv, p.faints, p.gold, p.town, tries, p.derived().atk, p.derived().def, p.derived().maxhp); } } if dv.d != 7 { walk(&mut dv, f.x, f.y, &mut p, &mut r, &mut st); break; } if bail || p.boss[k] == 0 { break; } let f = dv.floor + 1; dv.enter(f, &mut p, &mut r); continue; }
            if bail || p.lv < (dv.lv() - 1 - dv.lv() / 8).min(50) { why = 2 + !bail as i32; break; }
            let g = (0..256).find(|i| dv.map[*i] == DOWN).unwrap() as i32; let mut ok = false; for _ in 0..4 { match walk(&mut dv, g % N, g / N, &mut p, &mut r, &mut st) { Some(Ev::Ko) => { ko = true; break 'dive; } Some(Ev::Stairs(0)) => { ok = true; break; } _ => {} } } if !ok { why = 4; break; } let f = dv.floor + 1; dv.enter(f, &mut p, &mut r);
        }
        if ko { town::faint(&mut p, &mut r); } else { town::come_home(&mut p); }
        p.check_titles(); if v && p.dives % 10 == 0 { println!("冒険{:3} Lv{:2} {} {}F HP{} 攻{} 守{} 魔{} 金{} 倒れ{} ランク{} GP{} 装{:?} 鉱{:?} ゼ{} 理由{} HP{} 薬{:?}", p.dives, p.lv, DUNGEON[d].name, dv.floor, p.derived().maxhp, p.derived().atk, p.derived().def, p.derived().mag, p.gold, p.faints, RANK[p.rank], p.gp, p.equip.iter().flatten().map(|g| (g.tier, g.plus)).collect::<Vec<_>>(), p.ore, p.goo, why, p.hp, p.items); }
    }
    (mile, p, st)
}
/// シナリオの決闘の手ごたえ。推奨の級になったばかりの冒険者が、支度をして挑む
pub fn duels(n: u32) {
    use slime_core::scenario::*;
    for b in PRESET { let s = unpack(b).unwrap(); let boss: Vec<usize> = s.needs.iter().flat_map(|n| &n.of).filter(|c| c.kind == C_BOSS).map(|c| c.a as usize).collect();
        for (i, q) in s.steps.iter().enumerate().filter(|x| x.1.duel.is_some()) { print!("{} 「{}」:", s.title, q.duel.as_ref().unwrap().name);
            for w in 0..5u8 { let hs: Vec<_> = (0..n).map(|k| { let (s, boss, t) = (s.clone(), boss.clone(), q.task.clone()); std::thread::spawn(move || { let (_, p, _) = play_until(500 + k * 91, w, 220, false, |p| p.rank >= s.rec && boss.iter().all(|b| p.boss[*b] > 0)); let mut r = Rng::new(k + 9); let (mut win, mut turns) = (0, 0); if p.rank < s.rec { return (0, 0, 0, 0); }
                    for _ in 0..10 { let mut p = p.clone(); start(&mut p, &s); p.ex.0.run.as_mut().unwrap().open[i] = true; let mut v = Dive::new(t.d as usize, &mut p, &mut r); v.enter(t.f, &mut p, &mut r); let f = v.foes.iter().position(|f| f.duel == Some(i)).unwrap(); let mut tn = 0; if fight(&mut v, f, 0, &mut p, &mut r, &mut tn) == Outcome::Win { win += 1; } turns += tn; } (win, turns, p.lv, 1) }) }).collect();
                let v: Vec<_> = hs.into_iter().map(|h| h.join().unwrap()).filter(|x| x.3 > 0).collect(); let c = v.len().max(1) as i32; print!("  {} Lv{} 勝{}% {}手", KIND[w as usize], v.iter().map(|x| x.2).sum::<i32>() / c, v.iter().map(|x| x.0).sum::<i32>() * 10 / c, v.iter().map(|x| x.1).sum::<i32>() / c / 10); } println!(); } }
}
pub fn run(n: u32, v: bool) {
    let only = std::env::var("BUKI").ok().and_then(|x| x.parse::<u8>().ok()); if v { play(7, only.unwrap_or(0), 250, true); return; }
    for w in (0..5u8).filter(|w| only.is_none_or(|o| o == *w)) { let mut ms = vec![vec![]; 8]; let (mut t, mut f, mut s, mut dv, mut fa) = (0, 0, 0, 0, 0); let mut ends = vec![];
        let hs: Vec<_> = (0..n).map(|i| std::thread::spawn(move || play(1000 + i * 77, w, 250, false))).collect(); for h in hs { let (m, p, st) = h.join().unwrap(); for k in 0..8 { if m[k].0 > 0 { ms[k].push(m[k]); } } t += st.turns; f += st.fights; s += st.steps; dv += p.dives; fa += p.faints; ends.push((p.lv, p.abyss)); }
        println!("== {} : 1冒険あたり 戦闘{:.1} 歩数{:.0} 戦闘ターン平均{:.1} 倒れ{:.1}%", KIND[w as usize], f as f32 / dv as f32, s as f32 / dv as f32, t as f32 / f as f32, fa as f32 * 100. / dv as f32);
        for k in 0..8 { let a = &mut ms[k]; if a.is_empty() { println!("  {:10} 撃破なし", SPECIES[BOSS0 + k].name); continue; } a.sort(); let c = a.len(); println!("  {} 達成{:3}% 冒険{:3}(中央) {}〜{} Lv{} 倒れ{}", SPECIES[BOSS0 + k].name, c * 100 / n as usize, a[c / 2].0, a[0].0, a[c - 1].0, a[c / 2].1, a[c / 2].2); } println!("  最終 {:?}", &ends[..ends.len().min(5)]); }
}
