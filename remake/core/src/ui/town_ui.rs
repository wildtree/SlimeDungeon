//! 町。左に絵、右に一覧。どの店も同じ作りで、rows(一覧)・info(説明)・act(実行)だけが違う。
use super::*; use crate::{data::*, dungeon::Dive, player::*, quest};
#[derive(Clone, Copy, PartialEq, Debug)]
enum M { Walk, Place, Quests, Report, Titles, BuyItem, BuyGear, Sell, Craft, CraftKind(usize), Plus, Melt, Brew, Fuse, Meal, Gate }
pub struct Town { st: Vec<(M, Cur)>, pub place: usize, say: String }
const MENU: [&[&str]; 5] = [&["依頼を受ける", "依頼を報告する", "昇級の相談", "称号をえらぶ", "ギルドを支援する"], &["道具を買う", "装備を買う", "売る", "大きいかばん", "店を支援する"], &["装備を作る", "装備を鍛える", "装備をほどく", "工房を支援する"], &["薬を調合する", "核を合成する", "薬局を支援する"], &["泊まる", "食事をする", "うわさ話を聞く", "宿を支援する"]];
const HELLO: [&str; 6] = ["いらっしゃいませ！ 今日はどうされますか？", "いらっしゃい！ しっぽはさわらないでね。", "おう、よく来たな。金属はあるか？", "あら、いらっしゃい。核の調子はどう？", "おかえりなさい。お部屋、空いてますよ。", "ひんやりとした風が吹いてくる……。"];
const RUMOR: [&str; 16] = ["眠っている敵にはかならず会心が出るそうですよ。", "敵の頭の上のしるし、あれは次にやることなんですって。", "「ためる」を見たら防御。ひるませれば止められるとか。", "プリンスライムは斬るとふえるの。経験値もふえるのよ。", "はがねよりかたいメタルスライムも「かち割り」ならいちころだとか。", "同じ核でも、武器・鎧・お守りで はたらきがちがうそうですよ。", "お守りに核をはめると魔法が使えるんですって。杖なら威力もぐんと上がるとか。", "眠っている敵に触れると先制できるの。うしろから来られると逆ですけど。", "経験は、ひと晩眠らないと身につかないんですよ。", "ギルドのお触れは毎日変わるから、出かける前に見るといいわ。", "とげのある子には槍がいいそうですよ。とどくから。", "きりスライムには霧の核をはめた武器が効くんですって。", "おやつをあげると、おれいに核をくれるの。かわいいでしょう？", "町を支援してくださると、お店の品ぞろえがよくなるんですよ。", "たおした数だけ図鑑がくわしくなって、その相手に強くなれるそうよ。", "いらない装備は鍛冶屋でほどくと鉱石にもどりますよ。"];
impl Town {
    pub fn new(_g: &mut G, place: usize) -> Self { Town { st: vec![(M::Walk, Cur { i: place, top: 0 })], place, say: String::new() } }
    fn rows(&self, m: M, g: &G) -> Vec<Row> {
        let p = &g.p; match m {
            M::Walk => { let mut v: Vec<Row> = PLACE.iter().enumerate().map(|(i, s)| { let r = Row::new(*s); if i < 5 { r.r(format!("Lv{}", p.town[i])) } else { r } }).collect(); if p.quests.iter().any(|q| q.taken && q.done(p)) || quest::rank_ready(p) { v[0].mark = true; } v }
            M::Place => MENU[self.place].iter().enumerate().map(|(i, s)| { let r = Row::new(*s); let l = MENU[self.place].len(); if i == l - 1 { let t = p.town[self.place] as usize; return r.off(t >= 5); } if self.place == GUILD && i == 1 { return r.mark(p.quests.iter().any(|q| q.taken && q.done(p))); } if self.place == GUILD && i == 2 { return r.mark(quest::rank_ready(p)); } if self.place == INN && i == 0 { return r.r(format!("{}G", town::inn_price(p))); } if self.place == SHOP && i == 3 { return match town::bag_price(p) { Some(c) => r.r(format!("{}G", c)), None => r.off(true) }; } r }).collect(),
            M::Quests => p.quests.iter().map(|q| Row::new(q.title()).icon("quest").r(if q.taken { "受注中".to_string() } else { format!("{}G", q.gold) }).mark(q.taken)).collect(),
            M::Report => p.quests.iter().filter(|q| q.taken).map(|q| Row::new(q.title()).icon("quest").r(if q.done(p) { "達成！".to_string() } else { format!("{}/{}", q.have(p).min(q.n), q.n) }).mark(q.done(p)).off(!q.done(p))).collect(),
            M::Titles => (0..N_TITLES).map(|i| Row::new(if p.titles[i] { TITLE[i].0 } else { "？？？" }).off(!p.titles[i]).mark(p.title as usize == i)).collect(),
            M::BuyItem => (0..N_ITEMS).filter(|i| ITEM[*i].shop_lv <= p.town[SHOP]).map(|i| Row::new(ITEM[i].name).r(format!("{}G", ITEM[i].price)).off(p.gold < ITEM[i].price)).collect(),
            M::BuyGear => town::shop_gear(p).iter().map(|x| Row::new(x.name()).icon(KIND_ICON[x.kind as usize]).r(format!("{}G", x.price() * 13 / 10)).off(p.gold < x.price() * 13 / 10)).collect(),
            M::Sell => { let mut v: Vec<Row> = p.bag.iter().map(|x| Row::new(x.name()).icon(KIND_ICON[x.kind as usize]).r(format!("{}G", town::sell_rate(p, x.price())))).collect(); v.extend((0..N_ITEMS).filter(|i| p.items[*i] > 0).map(|i| Row::new(format!("{}×{}", ITEM[i].name, p.items[i])).icon("tool").r(format!("{}G", town::sell_rate(p, ITEM[i].price))))); if p.goo > 0 { v.push(Row::new(format!("ゼリー×{}", p.goo)).icon("goo").r(format!("{}G", town::sell_rate(p, 9)))); } if p.gem > 0 { v.push(Row::new(format!("宝石×{}", p.gem)).icon("gem").r(format!("{}G", town::sell_rate(p, 1500)))); } v }
            M::Craft => (1..8).map(|t| Row::new(format!("{}の装備", TIER[t])).icon("ore").r(format!("鉱石{}", p.ore[t])).off(t > SMITH_TIER[p.town[SMITH] as usize] || p.ore[t] < town::craft_cost(t).0)).collect(),
            M::CraftKind(t) => (0..7).map(|k| { let x = Gear::new(k, t as u8); Row::new(x.name()).icon(KIND_ICON[k as usize]).r(format!("{}{}", x.stat_name(), x.power())) }).collect(),
            M::Plus => gear_all(p).iter().map(|(s, x)| Row::new(x.name()).icon(KIND_ICON[x.kind as usize]).r(if s.is_some() { "装備中" } else { "" }).off(x.plus >= 5)).collect(),
            M::Melt => p.bag.iter().map(|x| Row::new(x.name()).icon(KIND_ICON[x.kind as usize])).collect(),
            M::Brew => RECIPE.iter().map(|r| Row::new(ITEM[r.0].name).icon("potion").r(format!("所持{}", p.items[r.0])).off(p.town[PHARM] < r.5 || p.herb[0] < r.1 || p.herb[1] < r.2 || p.herb[2] < r.3 || p.goo < r.4)).collect(),
            M::Fuse => cores(p).iter().map(|(k, l, n)| Row::new(format!("{}の核Lv{}", CORE_NAME[*k], l)).icon("core").r(format!("×{}", n)).off(*n < 2 || *l >= 5 || *l > p.town[PHARM] as usize)).collect(),
            M::Meal => MEAL.iter().take(1 + p.town[INN] as usize).map(|m| Row::new(m.0).r(format!("{}G", m.1)).off(p.gold < m.1 || p.meal > 0)).collect(),
            M::Gate => (0..N_DUNGEONS).map(|d| if p.dungeon_open(d) { Row::new(DUNGEON[d].name).r(if d < 7 && p.boss[d] > 0 { "★" } else { "" }).mark(p.omens[d] > 0) } else { Row::new("？？？").r(format!("{}級から", RANK[DUNGEON[d].rank])).off(true) }).collect(),
        }
    }
    fn info(&self, m: M, k: usize, g: &G) -> String {
        let p = &g.p; match m {
            M::Walk => if k == GUILD && p.quests.iter().any(|q| q.taken && q.done(p)) { "達成した依頼を報告しよう。".into() } else { ["依頼を受けたり、報告したりする場所。", "道具や初歩の装備を売っている。", "鉱石から武器や防具を作ってくれる。", "薬草を調合し、核を合成してくれる。", "眠ると経験が身につき、一日が進む。", "支度ができたら、もぐろう。"][k].into() },
            M::Place => { let l = MENU[self.place].len(); if k == l - 1 { let t = p.town[self.place] as usize; if t >= 5 { "これ以上ないほど立派になった！".into() } else { format!("Lv{}→{}：{}\n費用 {}G ゼリー{}{}", t, t + 1, town::up_text(self.place, t + 1), UP_GOLD[t], UP_GOO[t], if UP_GEM[t] > 0 { format!(" 宝石{}", UP_GEM[t]) } else { String::new() }) } } else if self.place == GUILD && k == 2 { match quest::rank_req(p.rank) { None => "最高ランクの冒険者です！".into(), Some((n, b)) => format!("{}級への条件：ポイント{}/{}{}", RANK[p.rank + 1], p.gp, n, match b { Some(b) => format!("\n{}のぬしに勝つ{}", DUNGEON[b].name, if p.boss[b] > 0 { "(済)" } else { "" }), None => String::new() }) } } else if self.place == INN && k == 0 && p.drops > 0 { format!("経験のしずく{}が身につきます。\n(いまLv{} つぎまで{})", p.drops, p.lv, (p.exp_need() - p.exp).max(0)) } else if self.say.is_empty() { HELLO[self.place].into() } else { self.say.clone() } }
            M::Quests => match p.quests.get(k) { Some(q) => format!("{}「{}」\n{}\n期限 あと{}日  報酬 {}  +{}pt", q.client(), q.flavor(), q.goal(), q.limit - p.day, q.reward_text(), q.gp), None => String::new() },
            M::Report => match p.quests.iter().filter(|q| q.taken).nth(k) { Some(q) => format!("{}\n期限 あと{}日  報酬 {}", q.goal(), q.limit - p.day, q.reward_text()), None => "受けている依頼はありません。".into() },
            M::Titles => format!("条件：{}\n効果：{}", TITLE[k].1, if p.titles[k] { TITLE[k].2 } else { "？？？" }),
            M::BuyItem => { let i = (0..N_ITEMS).filter(|i| ITEM[*i].shop_lv <= p.town[SHOP]).nth(k).unwrap_or(0); format!("{}\n所持 {}個  かばん {}/{}", ITEM[i].desc, p.items[i], p.item_count(), p.bag_size) }
            M::BuyGear => town::shop_gear(p).get(k).map_or(String::new(), |x| gear_info(p, x)),
            M::Sell => if let Some(x) = p.bag.get(k) { gear_info(p, x) } else { "売っても核は手もとにもどります。\n鉱石と核は売れません。".into() },
            M::Craft => { let t = k + 1; let c = town::craft_cost(t); if t > SMITH_TIER[p.town[SMITH] as usize] { "その金属は まだうちの炉では溶かせん。工房を支援してくれ。".into() } else { format!("{}の鉱石{}/{}  ゼリー{}/{}\n手間賃 {}G", TIER[t], p.ore[t], c.0, p.goo, c.1, c.2) } }
            M::CraftKind(t) => gear_info(p, &Gear::new(k as u8, t as u8)),
            M::Plus => gear_all(p).get(k).map_or("鍛える装備がない。".into(), |(_, x)| if x.plus >= 5 { "最高の出来だ。".into() } else { let c = town::plus_cost(x); let mut y = x.clone(); y.plus += 1; format!("{} {}→{}\n{}の鉱石{}/{}  ゼリー{}/{}  {}G", x.stat_name(), x.power(), y.power(), TIER[x.tier as usize], p.ore[x.tier as usize], c.0, p.goo, c.1, c.2) }),
            M::Melt => p.bag.get(k).map_or("ほどく装備がない。".into(), |x| format!("{}\nほどくと鉱石にもどる。核は返ってくる。", gear_line(x))),
            M::Brew => { let r = &RECIPE[k]; if p.town[PHARM] < r.5 { return "まだ作れないの。設備をととのえてくれたらね。".into(); } let mut s = format!("{}\n", ITEM[r.0].desc); for (n, a, b) in [("薬草", r.1, p.herb[0]), ("解毒草", r.2, p.herb[1]), ("魔力草", r.3, p.herb[2]), ("ゼリー", r.4, p.goo)] { if a > 0 { s += &format!("{}{}/{} ", n, b, a); } } s }
            M::Fuse => cores(p).get(k).map_or("核を持っていないわ。スライムがたまに落とすの。".into(), |(k, l, _)| if *l >= 5 { "これが核のいちばん美しい姿よ。".into() } else { let n = *l as u8 + 1; format!("2個→Lv{} ({}G) Lv{}の効果\n武器:{}\n鎧:{}", n, town::fuse_cost(*l), n, core_effect(*k as u8, n, 0), core_effect(*k as u8, n, 1)) }),
            M::Meal => format!("{}\n次の冒険のあいだ効果がつづきます。", MEAL[k].2),
            M::Gate => if p.dungeon_open(k) { let d = &DUNGEON[k]; let o = &OMEN[p.omens[k] as usize]; format!("{}\n{}  推奨Lv{}〜\n今日のお触れ「{}」{}", d.desc, if k == 7 { format!("最深{}階", p.abyss) } else { format!("全{}階", d.floors) }, d.lv, o.0, o.1) } else { "まだ立ち入りを許されていない。".into() },
        }
    }
    fn result(&mut self, g: &mut G, r: Result<String, String>, se: &'static str) -> Go { match r { Ok(s) => { g.se(se); self.say = s.clone(); let mut v = titles_pages(g); if !v.is_empty() { v.insert(0, s); return Go::Push(Msg::new(v)); } } Err(s) => { g.se("no"); self.say = s; } } Go::Stay }
    fn act(&mut self, m: M, k: usize, g: &mut G) -> Go {
        let push = |s: &mut Self, g: &mut G, m: M| { g.se("ok"); s.say.clear(); s.st.push((m, Cur::default())); Go::Stay };
        match m {
            M::Walk => { self.place = k; if k == GATE { push(self, g, M::Gate) } else { push(self, g, M::Place) } }
            M::Place => { if k == MENU[self.place].len() - 1 { let r = town::invest(&mut g.p, self.place); return self.result(g, r, "rank"); }
                match (self.place, k) {
                    (GUILD, 0) => push(self, g, M::Quests), (GUILD, 1) => push(self, g, M::Report), (GUILD, 3) => push(self, g, M::Titles),
                    (GUILD, _) => if quest::rank_ready(&g.p) { g.p.rank += 1; g.se("rank"); let mut v = vec![format!("昇級おめでとうございます！ きょうから{}級冒険者です。", RANK[g.p.rank])]; for d in &DUNGEON { if d.rank == g.p.rank { v.push(format!("「{}」に入れるようになりました。\n{}", d.name, d.desc)); } } Go::Push(Msg::new(v)) } else { g.se("no"); Go::Stay },
                    (SHOP, 0) => push(self, g, M::BuyItem), (SHOP, 1) => push(self, g, M::BuyGear), (SHOP, 2) => push(self, g, M::Sell), (SHOP, _) => { let r = town::buy_bag(&mut g.p); self.result(g, r, "buy") }
                    (SMITH, 0) => push(self, g, M::Craft), (SMITH, 1) => push(self, g, M::Plus), (SMITH, _) => push(self, g, M::Melt), (PHARM, 0) => push(self, g, M::Brew), (PHARM, _) => push(self, g, M::Fuse),
                    (INN, 0) => { let c = town::inn_price(&g.p); g.p.gold = (g.p.gold - c).max(0); /* 足りなければ まけてくれる */ let lost = town::sleep(&mut g.p, &mut g.rng); g.se("heal"); g.fade = 12; let mut v = vec![format!("{}日目の朝。よく眠れた。 HPとMPが全回復した。", g.p.day)]; if lost > 0 { v.push(format!("期限のすぎた依頼が{}件 取り下げられた。まあ、そんな日もある。", lost)); } v.extend(titles_pages(g)); let mut m = Msg::new(v); if g.p.pending_lv > 0 { m.then = Some(Box::new(Later)); } g.save(); Go::Push(m) }
                    (INN, 1) => push(self, g, M::Meal), _ => { g.se("ok"); self.say = g.rng.pick(&RUMOR).to_string(); Go::Stay } } }
            M::Quests => { let cap = quest::quest_cap(&g.p); let n = g.p.quests.iter().filter(|q| q.taken).count(); let Some(q) = g.p.quests.get_mut(k) else { return Go::Stay }; if q.taken { g.tmp = k; g.se("ok"); return Go::Push(Ask::new("この依頼を取り消しますか？ とくに罰はありません。", vec!["やめる", "取り消す"], |g, a| { if a == 1 { let k = g.tmp; g.p.quests.remove(k); } Go::Pop })); } if n >= cap { g.se("no"); return Go::Push(Msg::one(format!("一度に受けられるのは{}件までです。", cap))); } q.taken = true; g.se("quest"); Go::Stay }
            M::Report => { let Some(i) = g.p.quests.iter().enumerate().filter(|(_, q)| q.taken).nth(k).map(|x| x.0) else { return Go::Stay }; if !g.p.quests[i].done(&g.p) { g.se("no"); return Go::Stay; } let mut v = vec![quest::report(&mut g.p, i).join("\n")]; g.se("quest"); if quest::rank_ready(&g.p) { v.push("昇級の条件がそろいました！「昇級の相談」へどうぞ。".into()); } v.extend(titles_pages(g)); g.save(); Go::Push(Msg::new(v)) }
            M::Titles => { if g.p.titles[k] { g.p.title = k as u8; g.p.clamp(); g.se("ok"); } else { g.se("no"); } Go::Stay }
            M::BuyItem => { let i = (0..N_ITEMS).filter(|i| ITEM[*i].shop_lv <= g.p.town[SHOP]).nth(k).unwrap(); let r = town::buy_item(&mut g.p, i); let bad = r.as_ref().err().cloned(); let x = self.result(g, r, "buy"); if let Some(b) = bad { return Go::Push(Msg::one(b)); } x }
            M::BuyGear => { let x = town::shop_gear(&g.p)[k].clone(); let r = town::buy_gear(&mut g.p, &x); match r { Err(e) => { g.se("no"); Go::Push(Msg::one(e)) } Ok(_) => { g.se("buy"); Go::Push(Ask::new(format!("{}を買った。すぐに装備しますか？", x.name()), vec!["装備する", "あとで"], |g, k| { if k == 0 { let i = g.p.bag.len() - 1; menu::equip(&mut g.p, i); } Go::Pop })) } } }
            M::Sell => { let n = g.p.bag.len(); if k < n { let r = town::sell_gear(&mut g.p, k); return self.result(g, r, "buy"); } let its: Vec<usize> = (0..N_ITEMS).filter(|i| g.p.items[*i] > 0).collect(); let j = k - n; let p = &mut g.p; let v = if j < its.len() { p.items[its[j]] -= 1; town::sell_rate(p, ITEM[its[j]].price) } else if j == its.len() && p.goo > 0 { p.goo -= 1; town::sell_rate(p, 9) } else { p.gem -= 1; town::sell_rate(p, 1500) }; p.gold += v; g.se("buy"); Go::Stay }
            M::Craft => { let t = k + 1; if t > SMITH_TIER[g.p.town[SMITH] as usize] || g.p.ore[t] < town::craft_cost(t).0 { g.se("no"); Go::Stay } else { push(self, g, M::CraftKind(t)) } }
            M::CraftKind(t) => { match town::craft(&mut g.p, k as u8, t) { Err(e) => { g.se("no"); Go::Push(Msg::one(e)) } Ok(_) => { g.se("forge"); let mut a = Ask::new(format!("{}ができたぞ！ すぐに装備するか？", g.p.bag.last().unwrap().name()), vec!["装備する", "あとで"], |g, k| { if k == 0 { let i = g.p.bag.len() - 1; menu::equip(&mut g.p, i); } let v = titles_pages(g); if v.is_empty() { Go::Pop } else { Go::To(Msg::new(v)) } }); a.c.i = 0; Go::Push(a) } } }
            M::Plus => { let v = gear_all(&g.p); let Some((s, _)) = v.get(k) else { return Go::Stay }; let n = v.iter().filter(|x| x.0.is_some()).count(); let r = town::strengthen(&mut g.p, *s, k.saturating_sub(n)); let e = r.as_ref().err().cloned(); let x = self.result(g, r, "forge"); if let Some(e) = e { return Go::Push(Msg::one(e)); } x }
            M::Melt => { let r = town::melt(&mut g.p, k); let s = r.clone().unwrap_or_else(|e| e); g.se("hit"); Go::Push(Msg::one(s)) }
            M::Brew => { let r = town::brew(&mut g.p, k); match r { Ok(_) => { g.se("heal"); Go::Stay } Err(e) => { g.se("no"); Go::Push(Msg::one(e)) } } }
            M::Fuse => { let Some((c, l, _)) = cores(&g.p).get(k).copied() else { return Go::Stay }; match town::fuse(&mut g.p, c, l) { Ok(s) => { g.se("magic"); let mut v = vec![s]; v.extend(titles_pages(g)); Go::Push(Msg::new(v)) } Err(e) => { g.se("no"); Go::Push(Msg::one(e)) } } }
            M::Meal => match town::eat(&mut g.p, k) { Ok(s) => { g.se("heal"); Go::Push(Msg::one(s)) } Err(e) => { g.se("no"); Go::Push(Msg::one(e)) } },
            M::Gate => { if !g.p.dungeon_open(k) { g.se("no"); return Go::Stay; } if g.p.equip[0].is_none() { g.se("no"); return Go::Push(Msg::one("武器を持っていない。雑貨店で買って、装備してから出かけよう。")); } g.se("stairs"); g.p.in_dive = true; g.save(); let d = Dive::new(k, &mut g.p, &mut g.rng); g.dive = Some(d); Go::Reset(Box::new(field::Field::new())) }
        }
    }
}
/// 眠ったあとのレベルアップを順に出す
struct Later; impl Scene for Later { fn overlay(&self) -> bool { true } fn tick(&mut self, g: &mut G, _: &Input) -> Go { if g.p.pending_lv > 0 { Go::To(Box::new(misc::LevelUp::new(g))) } else { Go::Pop } } fn draw(&self, _: &G, _: &mut Frame) {} }
pub fn gear_all(p: &Player) -> Vec<(Option<usize>, Gear)> { let mut v: Vec<(Option<usize>, Gear)> = p.equip.iter().enumerate().filter_map(|(i, g)| g.clone().map(|g| (Some(i), g))).collect(); v.extend(p.bag.iter().map(|g| (None, g.clone()))); v }
pub fn cores(p: &Player) -> Vec<(usize, usize, u8)> { let mut v = vec![]; for k in 0..N_CORES { for l in 1..=5 { let n = p.cores[k][l - 1]; if n > 0 { v.push((k, l, n)); } } } v }
pub fn gear_line(x: &Gear) -> String { let mut s = format!("{}{}", x.stat_name(), x.power()); if !x.cores.is_empty() { s += &format!(" 核穴{}", x.cores.len()); } if x.affix > 0 { s += &format!(" {}", AFFIX[x.affix as usize].1); } s }
pub fn gear_info(p: &Player, x: &Gear) -> String { let c = p.equip[x.slot()].as_ref(); format!("{}\n{}\n今の装備：{}", gear_line(x), KIND_DESC[x.kind as usize], c.map_or("なし".to_string(), |g| format!("{} {}{}", g.name(), g.stat_name(), g.power()))) }
impl Scene for Town {
    fn tick(&mut self, g: &mut G, i: &Input) -> Go {
        g.song = "town"; if i.on.menu { g.se("ok"); return Go::Push(Box::new(menu::Menu::new(g))); }
        let (m, mut c) = self.st.last().cloned().unwrap(); let n = self.rows(m, g).len(); let r = c.step(g, i, n, 11); let moved = c.i != self.st.last().unwrap().1.i; self.st.last_mut().unwrap().1 = c.clone(); if moved { self.say.clear(); } if m == M::Walk { self.place = c.i; }
        match r { Pick::Ok(k) => self.act(m, k, g), Pick::Back => { self.say.clear(); if self.st.len() > 1 { self.st.pop(); if self.st.len() == 1 { g.save(); } Go::Stay } else { Go::Push(Ask::new("題名の画面にもどりますか？(記録は残ります)", vec!["やめる", "もどる"], |g, k| if k == 1 { g.save(); Go::Reset(Box::new(misc::Title::new())) } else { Go::Pop })) } } _ => Go::Stay }
    }
    fn draw(&self, g: &G, f: &mut Frame) {
        let (m, c) = self.st.last().unwrap(); let p = &g.p; f.pic(PLACE_PIC[self.place], 0, 0, true);
        let s = self.info(*m, c.i, g); let l = wrap(&s, 46); let small = l.len() > 4; let l = if small { wrap(&s, 62) } else { l }; let lh = if small { 15 } else { 19 }; let h = (24 + lh * l.len() as i32).max(66);
        f.win(4, 396 - h, 392, h); for (k, s) in l.iter().enumerate() { let y = 396 - h + 13 + k as i32 * lh; if small { f.text12(16, y, s.trim_start(), 4); } else { f.text(16, y, s.trim_start(), 4); } }
        f.rect(400, 0, 240, 400, 0); f.win(400, 0, 240, 62); f.text(412, 11, &format!("{}日目", p.day), 4); f.spr("coin", 510, 10); f.text_r(628, 11, &format!("{}G", p.gold), 8); f.text12(412, 34, &format!("{}pt  依頼{}/{}  かばん{}/{}", p.gp, p.quests.iter().filter(|q| q.taken).count(), quest::quest_cap(p), p.item_count(), p.bag_size), 4);
        f.win(400, 62, 240, 236); let t = match m { M::Walk => "町を歩く", M::Place => PLACE[self.place], M::Quests => "依頼を受ける", M::Report => "報告", M::Titles => "称号", M::BuyItem | M::BuyGear => "買う", M::Sell => "売る", M::Craft | M::CraftKind(_) => "作る", M::Plus => "鍛える", M::Melt => "ほどく", M::Brew => "調合", M::Fuse => "核の合成", M::Meal => "食事", M::Gate => "どこへ行く？" }; f.title(412, 66, t);
        let v = self.rows(*m, g); if v.is_empty() { f.text(416, 100, "なにもありません。", 2); } list(f, g, 408, 90, 220, 11, &v, c, true);
        f.win(400, 298, 240, 102); status_panel(f, g, 412, 309); f.text12(412, 366, &format!("経験 {}/{}  しずく {}", p.exp, p.exp_need(), p.drops), 4); f.text12(412, 381, &format!("称号 {}", TITLE[p.title as usize].0), 8); f.text12(570, 381, "S:手帳", 2);
    }
}
