mod bot; mod shot;
fn main() {
    let a: Vec<String> = std::env::args().collect(); let s = |i: usize| a.get(i).map(|s| s.as_str());
    match s(1) {
        Some("sim") => bot::run(s(2).and_then(|x| x.parse().ok()).unwrap_or(20), s(3).is_some()),
        Some("monkey") => shot::monkey(s(2).and_then(|x| x.parse().ok()).unwrap_or(8)),
        Some("shot") => shot::shots(s(2).unwrap_or("shots")),
        _ => eprintln!("使い方: devtools sim [回数] | monkey [本数] | shot [出力先]"),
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
