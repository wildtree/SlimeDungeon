//! 町でできること。買う・売る・作る・鍛える・調合・合成・投資・宿。
use crate::{data::*, dungeon::give_item, player::*, quest, rng::Rng};
use alloc::{format, string::{String, ToString}, vec::Vec};
type Res = Result<String, String>;
fn no(s: &str) -> Res { Err(s.to_string()) }
pub fn sell_rate(p: &Player, v: i32) -> i32 { v * 35 / 100 * (100 + p.mods().sell) / 100 }

pub fn craft_cost(tier: usize) -> (i32, i32, i32) { ([0, 3, 4, 4, 5, 5, 6, 8][tier], [4, 5, 8, 12, 16, 22, 30, 45][tier], GEAR_PRICE[tier] * 45 / 100) } // 鉱石, ゼリー, G
pub fn craft(p: &mut Player, kind: u8, tier: usize) -> Res {
    let (o, j, g) = craft_cost(tier); if tier > SMITH_TIER[p.town[SMITH] as usize] { return no("その金属は まだ うちでは扱えん。"); }
    if p.ore[tier] < o || p.goo < j { return no("材料が足りんぞ。"); } if p.gold < g { return no("お代が足りんぞ。"); } if p.bag.len() >= 40 { return no("荷物がいっぱいだ。"); }
    p.ore[tier] -= o; p.goo -= j; p.gold -= g; let w = Gear::new(kind, tier as u8); let n = w.name(); p.bag.push(w); Ok(format!("{}ができたぞ！ 装備を忘れるなよ。", n))
}
pub fn plus_cost(g: &Gear) -> (i32, i32, i32) { let n = g.plus as i32 + 1; (if g.tier == 0 { 0 } else { n }, 3 * n + g.tier as i32 * 2, GEAR_PRICE[g.tier as usize] * n * 12 / 100) }
pub fn strengthen(p: &mut Player, slot: Option<usize>, bag: usize) -> Res {
    let g = match slot { Some(s) => p.equip[s].clone(), None => p.bag.get(bag).cloned() }; let Some(mut g) = g else { return no("なにを鍛えるんだ？") }; if g.plus >= 5 { return no("これ以上は鍛えられん。最高の出来だ。"); }
    let (o, j, m) = plus_cost(&g); let t = g.tier as usize; if p.ore[t] < o || p.goo < j { return no("材料が足りんぞ。"); } if p.gold < m { return no("お代が足りんぞ。"); }
    p.ore[t] -= o; p.goo -= j; p.gold -= m; g.plus += 1; let n = g.name(); match slot { Some(s) => p.equip[s] = Some(g), None => p.bag[bag] = g } Ok(format!("{}になった！", n))
}
/// 装備をほどいて鉱石にもどす。はめてあった核はかえってくる。
pub fn melt(p: &mut Player, i: usize) -> Res { if i >= p.bag.len() { return no("なにもないぞ。"); } let g = p.bag.remove(i); back_cores(p, &g); let t = g.tier as usize; let n = if t == 0 { 0 } else { 1 + g.plus as i32 / 2 }; p.ore[t] += n; if t > 0 { p.ore_seen[t] = true; } p.goo += 2; Ok(if n > 0 { format!("{}の鉱石{}個とゼリー2個になった。", TIER[t], n) } else { "ゼリー2個になった。".to_string() }) }
pub fn back_cores(p: &mut Player, g: &Gear) { for (k, l) in g.cores.iter().flatten() { p.add_core(*k as usize, *l as usize); } }
pub fn sell_gear(p: &mut Player, i: usize) -> Res { if i >= p.bag.len() { return no("なにもないよ。"); } let g = p.bag.remove(i); back_cores(p, &g); let v = sell_rate(p, g.price()); p.gold += v; Ok(format!("{}を{}Gで買いとったよ。", g.name(), v)) }

pub fn shop_gear(p: &Player) -> Vec<Gear> { let t = [0, 0, 1, 2, 3, 4][p.town[SHOP] as usize]; let mut v: Vec<Gear> = (0..7).map(|k| Gear::new(k, t as u8)).collect(); if t > 0 { v.extend((0..5).map(|k| Gear::new(k, t as u8 - 1))); } v }
pub fn buy_gear(p: &mut Player, g: &Gear) -> Res { let c = g.price() * 13 / 10; if p.gold < c { return no("お金が足りないみたい。"); } if p.bag.len() >= 40 { return no("荷物がいっぱいだよ。"); } p.gold -= c; p.bag.push(g.clone()); Ok(format!("{}、まいどあり！", g.name())) }
pub fn buy_item(p: &mut Player, i: usize) -> Res { let c = ITEM[i].price; if p.gold < c { return no("お金が足りないみたい。"); } if !give_item(p, i) { return no("かばんがいっぱいだよ。"); } p.gold -= c; Ok(format!("{}、まいどあり！", ITEM[i].name)) }
pub fn bag_price(p: &Player) -> Option<i32> { match p.bag_size { 8 => Some(200), 10 => Some(600), 12 => Some(1800), 14 => Some(5000), 16 => Some(12000), 18 => Some(30000), _ => None } }
pub fn buy_bag(p: &mut Player) -> Res { let Some(c) = bag_price(p) else { return no("それがいちばん大きいかばんだよ。") }; if p.gold < c { return no("お金が足りないみたい。"); } p.gold -= c; p.bag_size += 2; Ok(format!("かばんに {}個まで入るようになったよ。", p.bag_size)) }

pub fn brew(p: &mut Player, k: usize) -> Res { let (out, a, b, c, j, lv) = RECIPE[k]; if p.town[PHARM] < lv { return no("その調合は、設備がととのってからね。"); } if p.herb[0] < a || p.herb[1] < b || p.herb[2] < c || p.goo < j { return no("材料が足りないわ。"); } if !give_item(p, out) { return no("かばんがいっぱいよ。"); } p.herb[0] -= a; p.herb[1] -= b; p.herb[2] -= c; p.goo -= j; Ok(format!("{}ができたわ。", ITEM[out].name)) }
pub fn fuse_cost(l: usize) -> i32 { [0, 60, 250, 900, 3000][l] }
/// 同じ核2個を、一段上の核1個にする
pub fn fuse(p: &mut Player, k: usize, l: usize) -> Res { if l >= 5 { return no("これ以上は強くならないわ。"); } if l > p.town[PHARM] as usize { return no("もっと設備がととのわないと無理ね。"); } if p.cores[k][l - 1] < 2 { return no("同じ核が2個いるわ。"); } let c = fuse_cost(l); if p.gold < c { return no("お代が足りないわ。"); } p.gold -= c; p.cores[k][l - 1] -= 2; p.add_core(k, l + 1); Ok(format!("{}の核Lv{}ができたわ。きれいね。", CORE_NAME[k], l + 1)) }

pub fn invest(p: &mut Player, place: usize) -> Res { let l = p.town[place] as usize; if l >= 5 { return no("もうじゅうぶん立派ですよ。"); } if p.gold < UP_GOLD[l] || p.goo < UP_GOO[l] || p.gem < UP_GEM[l] { return no("材料かお金が足りないようです。"); } p.gold -= UP_GOLD[l]; p.goo -= UP_GOO[l]; p.gem -= UP_GEM[l]; p.town[place] += 1; Ok(format!("{}がLv{}になった！ {}", PLACE[place], l + 1, up_text(place, l + 1))) }
pub fn up_text(place: usize, l: usize) -> String { match place { GUILD => ["", "", "依頼の数+1 報酬+5%\n★1と★2のシナリオに挑める", "受注できる数+1 報酬+5%\n★3のシナリオに挑める", "依頼の数+1 報酬+5%\n★4のシナリオに挑める", "受注できる数+1 報酬+5%\n★5のシナリオに挑める"][l].to_string(), SHOP => format!("{}の装備と新しい道具", TIER[[0, 0, 1, 2, 3, 4][l]]), SMITH => format!("{}の装備まで作れる", TIER[SMITH_TIER[l]]), PHARM => format!("核をLv{}まで合成・新しい調合", (l + 1).min(5)), _ => format!("料理が{}品に 宿代が下がる", (l + 1).min(6)) } }

pub fn inn_price(p: &Player) -> i32 { (6 + p.lv * 3) * (110 - 10 * p.town[INN] as i32) / 100 }
/// 泊まる。日付が進み、経験が身につく。期限切れの依頼数を返す。
pub fn sleep(p: &mut Player, r: &mut Rng) -> usize { p.day += 1; p.sleeps += 1; p.absorb(); let d = p.derived(); p.hp = d.maxhp; p.mp = d.maxmp; quest::new_day(p, r) }
pub fn eat(p: &mut Player, m: usize) -> Res { if p.meal > 0 { return no("もうおなかいっぱいでしょう？ 次は冒険のあとに。"); } let c = MEAL[m].1; if p.gold < c { return no("お代が足りないようですよ。"); } p.gold -= c; let a = p.derived().maxhp; p.meal = m as u8 + 1; let b = p.derived().maxhp; p.hp += b - a; Ok(format!("{}をいただいた。 {}(次の冒険のあいだ)", MEAL[m].0, MEAL[m].2)) }
/// 冒険から帰る(料理の効果が切れる)
pub fn come_home(p: &mut Player) { p.meal = 0; p.in_dive = false; p.clamp(); }
/// たおれた。お金の1割と、身についていない経験の半分を失う。
pub fn faint(p: &mut Player, r: &mut Rng) -> (i32, i32) { let (g, e) = (p.gold / 10, p.drops / 2); p.gold -= g; p.drops -= e; p.faints += 1; p.meal = 0; p.in_dive = false; p.day += 1; quest::new_day(p, r); let d = p.derived(); p.hp = d.maxhp; p.mp = d.maxmp; (g, e) }
