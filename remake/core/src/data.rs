//! ゲームの数値と文章の表。調整はまずここを見る。

// ---- 属性 ----
pub const NONE: u8 = 0; pub const FIRE: u8 = 1; pub const WATER: u8 = 2; pub const BOLT: u8 = 3; pub const EARTH: u8 = 4;
pub const ELEM: [&str; 5] = ["無", "火", "水", "雷", "土"];
/// 物理の型
pub const SLASH: usize = 0; pub const BLUNT: usize = 1; pub const PIERCE: usize = 2; pub const ARCANE: usize = 3;
pub const PHYS: [&str; 4] = ["斬", "打", "突", "魔"];

// ---- スライム ----
pub struct Species {
    pub name: &'static str,
    pub hp: i32, pub atk: i32, pub def: i32, pub spd: i32, pub mag: i32, // すべて基準値に対する%
    pub elem: u8, pub weak: u8, pub resist: u8,
    pub phys: [i32; 4], // 斬・打・突・魔の通り(%)
    pub exp: i32, pub gold: i32,
    pub desc: &'static str,
    pub tip: &'static str,
}
#[allow(clippy::too_many_arguments)]
const fn sp(name: &'static str, s: [i32; 5], el: [u8; 3], phys: [i32; 4], exp: i32, gold: i32, desc: &'static str, tip: &'static str) -> Species {
    Species { name, hp: s[0], atk: s[1], def: s[2], spd: s[3], mag: s[4], elem: el[0], weak: el[1], resist: el[2], phys, exp, gold, desc, tip }
}
pub const GREEN: usize = 0; pub const BLUE: usize = 1; pub const RED: usize = 2; pub const YELLOW: usize = 3; pub const SOIL: usize = 4;
pub const POISON: usize = 5; pub const PUDDING: usize = 6; pub const RUBBER: usize = 7; pub const SPIKE: usize = 8; pub const SLEEPY: usize = 9;
pub const MIST: usize = 10; pub const ICE: usize = 11; pub const HEALER: usize = 12; pub const GOLD: usize = 13; pub const BOMB: usize = 14;
pub const MIMIC: usize = 15; pub const MAGE: usize = 16; pub const KNIGHT: usize = 17; pub const MIRROR: usize = 18; pub const SHADOW: usize = 19;
pub const JEWEL: usize = 20; pub const METAL: usize = 21; pub const BOSS0: usize = 22;
pub const N_SPECIES: usize = 30;
pub const N_CORES: usize = 20;
pub static SPECIES: [Species; N_SPECIES] = [
    sp("みどりスライム", [100,100,80,80,80], [NONE,FIRE,NONE], [100,100,100,100], 100, 100, "どこにでもいる ふつうのスライム。日なたが好き。", "特別な能力はない。まずはここから。"),
    sp("みずスライム", [100,90,80,100,110], [WATER,BOLT,WATER], [100,90,100,100], 110, 100, "雨の日にふえる。さわると つめたい。", "雷に弱い。水の魔法を使ってくる。"),
    sp("ほのおスライム", [90,120,70,110,120], [FIRE,WATER,FIRE], [100,100,100,100], 120, 110, "おこりっぽい。冬場は かいろがわりに人気。", "水に弱い。攻撃力が高い。"),
    sp("いかずちスライム", [80,100,60,170,120], [BOLT,EARTH,BOLT], [100,110,100,100], 130, 110, "せっかちで いつもピリピリしている。", "土に弱い。すばやく、しびれさせてくる。"),
    sp("つちスライム", [130,100,150,50,80], [EARTH,WATER,BOLT], [70,130,90,100], 130, 110, "頭の芽を抜くと ちょっと泣く。", "水と打撃に弱い。「ちから」をためたら防御。"),
    sp("どくスライム", [100,80,80,90,120], [NONE,FIRE,EARTH], [100,90,100,100], 130, 120, "体の泡は むらさきキャベツの味がするという。", "火に弱い。毒は宿か毒消しで治る。"),
    sp("プリンスライム", [150,90,60,60,80], [NONE,BOLT,WATER], [100,120,90,100], 110, 110, "ぷるぷるの正体は たまごと砂糖。", "斬ると分裂する。数をふやして稼ぐ手も。"),
    sp("ゴムスライム", [120,110,100,120,60], [NONE,FIRE,BOLT], [120,30,110,100], 140, 110, "はずみすぎて 天井に頭をぶつけがち。", "打撃は はね返される。斬撃で。"),
    sp("とげスライム", [90,130,120,80,60], [NONE,WATER,NONE], [90,90,130,100], 150, 120, "本当は なでてほしい。", "近づいて殴ると痛い。槍か魔法で。"),
    sp("ねむりスライム", [110,70,80,60,130], [NONE,BOLT,NONE], [100,110,100,100], 140, 120, "一日二十時間は寝ている。残りは うたたね。", "眠らされる前に たたこう。"),
    sp("きりスライム", [70,100,60,140,130], [WATER,FIRE,EARTH], [60,60,70,150], 160, 130, "朝もやに まぎれて おどかしに来る。", "物理はよくすり抜ける。魔法が効く。"),
    sp("こおりスライム", [110,110,160,70,130], [WATER,FIRE,WATER], [70,140,80,90], 170, 130, "かき氷にすると おいしいが 本人はいやがる。", "火と打撃に弱い。"),
    sp("いやしスライム", [90,50,80,110,140], [NONE,NONE,NONE], [100,100,100,100], 170, 140, "けがをした旅人を こっそり治すことがある。", "仲間を回復する。最優先で倒したい。"),
    sp("こがねスライム", [80,60,140,190,60], [NONE,EARTH,NONE], [80,80,80,80], 150, 900, "ぴかぴかの物を 集めずにいられない。", "お金を盗んで逃げる。倒せば大もうけ。"),
    sp("ばくだんスライム", [110,60,100,60,60], [FIRE,WATER,FIRE], [100,70,120,100], 190, 130, "かんしゃく持ち。三つ数えたら はなれること。", "数が0になると大爆発。急いで倒すか逃げる。"),
    sp("ミミックスライム", [160,160,110,100,100], [NONE,FIRE,NONE], [90,120,100,100], 260, 400, "宝箱に住む。家賃は はらっていない。", "強いが、宝物をかならず落とす。"),
    sp("まどうスライム", [90,60,70,110,170], [NONE,NONE,NONE], [110,110,110,50], 200, 150, "三角帽子は 師匠のおさがり。", "いろいろな魔法を使う。物理に弱い。"),
    sp("よろいスライム", [140,120,220,60,40], [NONE,BOLT,NONE], [50,140,70,110], 220, 160, "いちどかぶったら 脱げなくなった。", "仲間をかばう。打撃か雷で。"),
    sp("かがみスライム", [100,80,130,80,120], [NONE,NONE,NONE], [90,150,100,120], 220, 170, "のぞきこむと 少しだけ美人にうつる。", "魔法をはね返す。槌や杖でたたいて割ろう。"),
    sp("かげスライム", [110,170,80,150,120], [NONE,FIRE,NONE], [90,90,90,130], 250, 170, "夜の廊下の すみっこにいる あれ。", "一撃が重い。先手をとりたい。"),
    sp("ほうせきスライム", [90,70,170,170,100], [NONE,NONE,NONE], [70,120,80,80], 300, 300, "頭の石は 百年かけて育てたもの。", "すぐ逃げる。宝石を落とす。"),
    sp("メタルスライム", [35,90,900,200,80], [NONE,NONE,NONE], [100,130,100,30], 600, 200, "この世の金属は すべて この子たちから採れる。", "とても硬い。会心と、守りを無視する技で。"),
    // ---- ぬし ----
    sp("ビッグスライム", [620,125,90,70,100], [NONE,FIRE,NONE], [100,100,100,100], 900, 900, "洞の主。食べて寝ていたら こうなった。", "「ためる」の次は大技。かならず防御を。"),
    sp("うずしおスライム", [680,115,90,110,130], [WATER,BOLT,WATER], [100,90,100,100], 1000, 1000, "地下水道の水を 一人でかきまぜている。", "雷に弱い。水耐性があると楽。"),
    sp("ようがんスライム", [720,130,150,60,140], [FIRE,WATER,FIRE], [70,120,80,100], 1100, 1100, "鉱山が閉じられた原因。悪気はない。", "水に弱い。体がかたいので打撃もよい。"),
    sp("らいていスライム", [650,120,90,180,150], [BOLT,EARTH,BOLT], [100,110,100,100], 1200, 1200, "かみなりを ひげで受けとめて ごきげん。", "土に弱い。一度に二回動く。"),
    sp("ぬまのはは", [820,110,100,70,150], [NONE,FIRE,EARTH], [100,90,100,100], 1300, 1300, "子だくさん。みんなの名前を おぼえている。", "火に弱い。子どもを呼び、毒をまく。"),
    sp("すいしょうの女王", [760,120,170,110,170], [WATER,FIRE,WATER], [70,140,80,110], 1400, 1400, "鏡の宮殿で ひとり お茶会をひらく。", "鏡をはったら魔法は禁物。打撃と火。"),
    sp("スライムキング", [1000,140,130,110,150], [NONE,NONE,NONE], [100,100,100,100], 2000, 2500, "王さま。べつに 悪いことは考えていない。", "家来を呼ぶ。盾役から順にくずそう。"),
    sp("はじまりのしずく", [1400,150,140,150,170], [NONE,NONE,NONE], [100,100,100,100], 4000, 4000, "すべてのスライムが生まれた ひとしずく。", "弱点が毎ターン変わる。よく見ること。"),
];
/// 核の名前(種族0..19に対応)
pub const CORE_NAME: [&str; N_CORES] = ["若草","水","炎","雷","土","毒","カラメル","ゴム","とげ","眠り","霧","氷","癒し","黄金","爆弾","宝箱","魔導","鎧","鏡","影"];

/// 変異(接頭辞): 名前, HP%, 攻%, 防%, 速%, 経験値%, 核ドロップ加算
pub static VARIANT: [(&str, i32, i32, i32, i32, i32, i32); 6] = [
    ("", 100, 100, 100, 100, 100, 0),
    ("でっかい", 220, 120, 100, 80, 220, 20),
    ("すばやい", 90, 100, 90, 200, 160, 10),
    ("かたい", 110, 100, 220, 90, 180, 10),
    ("おこった", 100, 160, 80, 120, 200, 10),
    ("ひかる", 130, 120, 120, 150, 400, 100),
];

// ---- 装備 ----
pub const SWORD: u8 = 0; pub const HAMMER: u8 = 1; pub const SPEAR: u8 = 2; pub const DAGGER: u8 = 3; pub const STAFF: u8 = 4; pub const ARMOR: u8 = 5; pub const CHARM: u8 = 6;
pub const KIND: [&str; 7] = ["剣", "槌", "槍", "短剣", "杖", "鎧", "お守り"];
pub const KIND_ICON: [&str; 7] = ["sword", "hammer", "spear", "dagger", "staff", "armor", "charm"];
pub const KIND_DESC: [&str; 7] = [
    "斬撃。すなおで扱いやすく、会心が出やすい。",
    "打撃。威力は高いが後手。敵をひるませる。",
    "突撃。後ろの一匹にも届き、とげの反撃を受けない。",
    "斬撃。かならず先手で二回攻撃。一発は軽い。",
    "たたくとMPが戻る。魔法の威力が大きく上がる。",
    "身を守る。核をはめると耐性がつく。",
    "魔力を高める。核をはめると魔法が使える。",
];
pub const TIER: [&str; 8] = ["木", "青銅", "鉄", "鋼", "銀", "ミスリル", "アダマン", "オリハルコン"];
pub const WATK: [i32; 8] = [5, 9, 14, 21, 30, 41, 55, 72];
pub const ADEF: [i32; 8] = [3, 6, 10, 15, 21, 29, 39, 50];
pub const CMAG: [i32; 8] = [3, 6, 10, 15, 21, 29, 38, 50];
pub const WSOCK: [usize; 8] = [0, 1, 1, 1, 2, 2, 2, 3];
pub const CSOCK: [usize; 8] = [1, 1, 2, 2, 2, 3, 3, 3];
/// 武器種ごとの一撃の威力(%)
pub const WPOW: [i32; 5] = [108, 125, 94, 54, 60];
pub const GEAR_PRICE: [i32; 8] = [40, 150, 400, 900, 2000, 4200, 8500, 18000];
/// 銘(ダンジョン産の装備につく)
pub static AFFIX: [(&str, &str); 13] = [
    ("", ""), ("鋭い", "会心+8%"), ("重い", "攻撃+12% 速さ-3"), ("軽い", "速さ+4"), ("貪欲な", "お金+30%"), ("学びの", "経験値+15%"),
    ("命の", "最大HP+12%"), ("賢者の", "魔力+12%"), ("狩人の", "核ドロップ+30%"), ("茨の", "受けた攻撃を15%返す"), ("飢えた", "与ダメージの5%を吸収"), ("静かな", "敵に気づかれにくい"), ("守りの", "防御+12%"),
];

// ---- 魔法(核の種類ごとに一つ) ----
pub struct Spell { pub name: &'static str, pub mp: i32, pub elem: u8, pub pow: i32, pub all: bool, pub field: bool, pub desc: &'static str }
const fn m(name: &'static str, mp: i32, elem: u8, pow: i32, all: bool, field: bool, desc: &'static str) -> Spell { Spell { name, mp, elem, pow, all, field, desc } }
pub static SPELL: [Spell; N_CORES] = [
    m("ヒール", 4, 0, 0, false, true, "HPを回復する。"),
    m("ウォーター", 4, WATER, 80, true, false, "敵全体に水の魔法。"),
    m("ファイア", 4, FIRE, 80, true, false, "敵全体に火の魔法。"),
    m("サンダー", 4, BOLT, 80, true, false, "敵全体に雷の魔法。"),
    m("ストーン", 4, EARTH, 80, true, false, "敵全体に土の魔法。"),
    m("ポイズン", 5, 0, 50, true, false, "敵全体に毒を与える。毒はぬしにも効く。"),
    m("わけみ", 6, 0, 0, false, false, "分身を作り、次の攻撃を身代わりさせる。"),
    m("バウンド", 5, 0, 0, false, false, "3ターン、物理ダメージを半減する。"),
    m("ニードル", 5, 0, 190, false, false, "敵一体を貫く、守りの半分を無視する針。"),
    m("スリープ", 6, 0, 0, true, false, "敵全体を眠らせる。眠った敵には会心が出る。"),
    m("ミスト", 5, 0, 0, false, false, "3ターン、回避率を大きく上げる。"),
    m("ブリザード", 9, WATER, 110, true, false, "敵全体に氷の嵐。凍ると動けない。"),
    m("ハイヒール", 9, 0, 0, false, true, "HPを大きく回復し、毒なども治す。"),
    m("ゼニなげ", 0, 0, 0, true, false, "お金を投げて敵全体を攻撃する。"),
    m("エクスプロード", 14, FIRE, 190, true, false, "敵全体に大爆発。"),
    m("リターン", 8, 0, 0, false, true, "ダンジョンから町へ帰る。"),
    m("コンセントレ", 3, 0, 0, false, false, "次に使う魔法の威力を2倍以上にする。"),
    m("プロテク", 5, 0, 0, false, false, "5ターン、防御力を上げる。"),
    m("リフレク", 7, 0, 0, false, false, "4ターン、敵の魔法をはね返す。"),
    m("ドレイン", 7, 0, 130, false, false, "敵一体からHPを吸い取る。"),
];

// ---- 技(武器ごとに三つ。熟練度2・5・8で習得) ----
pub struct Tech { pub name: &'static str, pub mp: i32, pub all: bool, pub hits: i32, pub pow: i32, pub pierce: bool, pub stun: i32, pub poison: i32, pub desc: &'static str }
#[allow(clippy::too_many_arguments)]
const fn t(name: &'static str, mp: i32, all: bool, hits: i32, pow: i32, pierce: bool, stun: i32, poison: i32, desc: &'static str) -> Tech { Tech { name, mp, all, hits, pow, pierce, stun, poison, desc } }
pub const TECH_LV: [i32; 3] = [2, 5, 8];
pub static TECH: [[Tech; 3]; 5] = [
    [t("横なぎ",3,true,1,75,false,0,0,"敵全体を斬りはらう。"), t("受け流し",4,false,0,0,false,0,0,"このターンの被害を大きくへらし、反撃する。"), t("一閃",9,false,1,320,false,0,0,"敵一体に渾身の一撃。")],
    [t("かち割り",4,false,1,130,true,0,0,"守りを無視する一撃。メタルにも効く。"), t("地ならし",6,true,1,70,false,35,0,"敵全体を攻撃し、ひるませる。"), t("大震撃",12,true,1,160,false,45,0,"大地をゆらす全体攻撃。")],
    [t("二段突き",3,false,2,90,false,0,0,"敵一体を二回突く。"), t("串刺し",6,true,1,100,true,0,0,"守りを無視して敵全体を貫く。"), t("流星槍",11,false,6,80,false,0,0,"ねらいを定めず六回突く。")],
    [t("目つぶし",3,false,1,80,false,85,0,"高い確率で行動を封じる。ぬしには効きにくい。"), t("毒刃",5,false,2,80,false,0,90,"毒をぬった刃で二回斬る。"), t("乱れ斬り",10,false,8,55,false,0,0,"ねらいを定めず八回斬る。")],
    [t("瞑想",0,false,0,0,false,0,0,"心をしずめ、MPを回復する。"), t("魔力撃",5,false,1,200,false,0,0,"魔力をこめた一撃。魔力で威力が決まる。"), t("魔力の輪",10,true,1,150,false,0,0,"魔力の輪で敵全体を攻撃する。")],
];

// ---- 道具 ----
pub struct Item { pub name: &'static str, pub price: i32, pub shop_lv: u8, pub field: bool, pub battle: bool, pub desc: &'static str }
const fn it(name: &'static str, price: i32, shop_lv: u8, field: bool, battle: bool, desc: &'static str) -> Item { Item { name, price, shop_lv, field, battle, desc } }
pub const N_ITEMS: usize = 12;
pub const POTION: usize = 0; pub const HIPOTION: usize = 1; pub const ELIXIR: usize = 2; pub const ETHER: usize = 3; pub const HIETHER: usize = 4; pub const ANTIDOTE: usize = 5;
pub const RETURN: usize = 6; pub const FIREBOTTLE: usize = 7; pub const SMOKE: usize = 8; pub const SLEEPDUST: usize = 9; pub const MAPSCROLL: usize = 10; pub const SNACK: usize = 11;
pub static ITEM: [Item; N_ITEMS] = [
    it("ポーション", 25, 1, true, true, "HPを40(または最大の4分の1)回復する。"),
    it("上ポーション", 120, 2, true, true, "HPを120(または最大の半分)回復する。"),
    it("万能薬", 700, 4, true, true, "HPとMPを全回復し、毒なども治す。"),
    it("魔力の小びん", 60, 1, true, true, "MPを15(または最大の4分の1)回復する。"),
    it("魔力の大びん", 280, 3, true, true, "MPを50(または最大の6割)回復する。"),
    it("毒消し", 15, 1, true, true, "毒やしびれを治す。"),
    it("帰還の巻物", 80, 1, true, false, "ダンジョンから町へ一瞬で帰る。"),
    it("火炎びん", 50, 1, false, true, "敵全体に火のダメージ。深い階ほど強く燃える。"),
    it("けむり玉", 40, 1, false, true, "ぬし以外の戦いから必ず逃げられる。"),
    it("ねむり粉", 90, 2, false, true, "敵全体を眠らせる。"),
    it("地図の巻物", 60, 2, true, false, "その階の地形と宝箱の場所がわかる。"),
    it("スライムのおやつ", 100, 2, false, true, "一匹がよろこんで帰り、おれいに核を置いていく。"),
];
/// 調合: 結果, 薬草, 解毒草, 魔力草, ゼリー, 必要な薬局レベル
pub static RECIPE: [(usize, i32, i32, i32, i32, u8); 8] = [
    (POTION, 2, 0, 0, 0, 1), (ANTIDOTE, 0, 1, 0, 0, 1), (ETHER, 0, 0, 2, 1, 1), (HIPOTION, 4, 1, 0, 3, 2), (SLEEPDUST, 0, 3, 2, 0, 2), (HIETHER, 1, 1, 5, 3, 3), (SNACK, 2, 1, 1, 8, 2), (ELIXIR, 8, 4, 8, 10, 4),
];
pub const HERB: [&str; 3] = ["薬草", "解毒草", "魔力草"];

// ---- ダンジョン ----
pub struct Dungeon { pub name: &'static str, pub floors: i32, pub lv: i32, pub rank: usize, pub style: usize, pub env: [u16; 3], pub hazard: u8, pub table: &'static [(usize, i32)], pub desc: &'static str }
pub const HZ_NONE: u8 = 0; pub const HZ_WATER: u8 = 1; pub const HZ_LAVA: u8 = 2; pub const HZ_WARP: u8 = 3; pub const HZ_POISON: u8 = 4; pub const HZ_ICE: u8 = 5; pub const HZ_SPIKE: u8 = 6;
pub const N_DUNGEONS: usize = 8;
pub static DUNGEON: [Dungeon; N_DUNGEONS] = [
    Dungeon { name: "はじまりの洞", floors: 3, lv: 1, rank: 0, style: 0, env: [0x332, 0x654, 0x986], hazard: HZ_NONE, table: &[(GREEN,60),(BLUE,18),(SOIL,12),(GOLD,3),(PUDDING,8)], desc: "町のすぐそばの洞。新人はみなここから始める。" },
    Dungeon { name: "水びたしの地下道", floors: 4, lv: 4, rank: 1, style: 1, env: [0x133, 0x355, 0x799], hazard: HZ_WATER, table: &[(BLUE,40),(GREEN,15),(POISON,15),(SLEEPY,12),(PUDDING,14),(GOLD,4)], desc: "水の中では足をとられ、敵に気づかれやすい。" },
    Dungeon { name: "燃える坑道", floors: 5, lv: 8, rank: 2, style: 0, env: [0x311, 0x632, 0xa64], hazard: HZ_LAVA, table: &[(RED,35),(SOIL,20),(BOMB,14),(RUBBER,14),(SPIKE,13),(GOLD,4)], desc: "閉山した鉱山。溶岩の床は歩くと熱い。" },
    Dungeon { name: "雷鳴の遺構", floors: 5, lv: 13, rank: 3, style: 1, env: [0x223, 0x556, 0xaa8], hazard: HZ_WARP, table: &[(YELLOW,34),(RUBBER,14),(KNIGHT,14),(HEALER,12),(SPIKE,12),(MAGE,8),(GOLD,4)], desc: "古い塔のあと。光る輪にのると別の場所へ飛ぶ。" },
    Dungeon { name: "うたかたの毒沼", floors: 6, lv: 19, rank: 4, style: 0, env: [0x213, 0x435, 0x768], hazard: HZ_POISON, table: &[(POISON,30),(SLEEPY,16),(MIST,18),(PUDDING,10),(HEALER,12),(SHADOW,8),(GOLD,4)], desc: "毒の泡がわく沼地。毒消しを忘れずに。" },
    Dungeon { name: "鏡の水晶宮", floors: 7, lv: 26, rank: 5, style: 2, env: [0x225, 0x559, 0x9be], hazard: HZ_ICE, table: &[(ICE,28),(MIRROR,18),(MIST,14),(BLUE,8),(MAGE,14),(KNIGHT,12),(GOLD,4)], desc: "氷の床はとまるまで滑る。魔法は返されやすい。" },
    Dungeon { name: "王さまの寝所", floors: 8, lv: 34, rank: 6, style: 3, env: [0x313, 0x635, 0xc95], hazard: HZ_SPIKE, table: &[(KNIGHT,20),(MAGE,20),(SHADOW,16),(HEALER,12),(BOMB,12),(MIRROR,10),(RUBBER,6),(GOLD,5)], desc: "スライムの王が昼寝をしている、豪華な地下宮殿。" },
    Dungeon { name: "底なしの穴", floors: 999, lv: 42, rank: 8, style: 1, env: [0x112, 0x334, 0x667], hazard: HZ_NONE, table: &[(GREEN,6),(BLUE,6),(RED,8),(YELLOW,8),(SOIL,6),(POISON,8),(PUDDING,6),(RUBBER,8),(SPIKE,8),(SLEEPY,8),(MIST,8),(ICE,8),(HEALER,8),(BOMB,8),(MAGE,9),(KNIGHT,9),(MIRROR,8),(SHADOW,9),(GOLD,4)], desc: "どこまで続くのか、誰も知らない。" },
];
pub const TRUE_BOSS_FLOOR: i32 = 30;

/// 今日のお触れ
pub static OMEN: [(&str, &str); 9] = [
    ("平穏", "いつもどおりの一日。"),
    ("黄金の日", "手に入るお金が2倍。"),
    ("繁殖期", "スライムが多く、経験値+20%。"),
    ("金属日和", "メタルスライムが出やすい。"),
    ("霧の日", "視界はせまいが、核がよく落ちる。"),
    ("変異注意", "変わったスライムが出やすい。"),
    ("宝のうわさ", "宝箱が多い。"),
    ("満月", "薬草がたくさん生える。"),
    ("宝石の夜", "ほうせきスライムが出るらしい。"),
];

// ---- 成長 ----
pub static CARD: [(&str, &str); 6] = [("力", "力+2 武器の威力"), ("技", "技+2 会心と回避"), ("速さ", "速さ+2 先手と逃走"), ("知恵", "知恵+2 魔法の威力"), ("体力", "最大HP+10"), ("精神", "最大MP+5")];
pub const N_PERKS: usize = 16;
pub static PERK: [(&str, &str); N_PERKS] = [
    ("薬草学", "薬の回復量+50%"), ("鷹の目", "視界が広がる"), ("忍び足", "敵に気づかれにくい"), ("連撃", "15%でもう一回攻撃"),
    ("鉄壁", "防御中の被害がさらに半分"), ("魔力循環", "敵を倒すとMP+2"), ("不屈", "一冒険に一度、HP1で耐える"), ("幸運", "宝の落ちる率+25%"),
    ("商才", "売値+30%"), ("早足", "戦闘の最初は必ず先手"), ("会心の極意", "会心+10%"), ("属性の心得", "弱点へのダメージ+25%"),
    ("歩き上手", "歩くとHPが少しずつ回復"), ("核ひろい", "核の落ちる率+50%"), ("背水", "HP3割以下で威力+50%"), ("罠よけ", "床の仕掛けで傷つかない"),
];

pub const RANK: [&str; 10] = ["H", "G", "F", "E", "D", "C", "B", "A", "S", "SS"];
/// そのランクに上がるのに必要なギルドポイント(累計)
pub const RANK_GP: [i32; 10] = [0, 6, 22, 50, 95, 160, 240, 340, 480, 700];

// ---- 町 ----
pub const GUILD: usize = 0; pub const SHOP: usize = 1; pub const SMITH: usize = 2; pub const PHARM: usize = 3; pub const INN: usize = 4; pub const GATE: usize = 5;
pub const PLACE: [&str; 6] = ["冒険者ギルド", "雑貨店", "鍛冶屋", "薬局", "宿屋", "ダンジョン"];
pub const PLACE_PIC: [&str; 6] = ["guild", "shop", "smith", "pharmacy", "hotel", "dungeon"];
pub const UP_GOLD: [i32; 5] = [0, 600, 2500, 8000, 24000];
pub const UP_GOO: [i32; 5] = [0, 20, 60, 140, 300];
pub const UP_GEM: [i32; 5] = [0, 0, 1, 3, 8];
pub const SMITH_TIER: [usize; 6] = [0, 2, 3, 5, 6, 7];
pub static MEAL: [(&str, i32, &str); 6] = [
    ("日替わり定食", 30, "最大HP+15%"), ("ほのお鍋", 80, "攻撃力+12%"), ("冷やしスライム麺", 80, "魔力+12%"),
    ("黄金プリン", 200, "お金+40% 宝+15%"), ("薬膳がゆ", 150, "毎ターンHPが少し回復"), ("王さまのフルコース", 1200, "HP・攻撃・魔力+12% 経験値+15%"),
];

// ---- 称号 ----
pub const N_TITLES: usize = 26;
pub static TITLE: [(&str, &str, &str); N_TITLES] = [
    ("駆け出し", "冒険者になる", "最大HP+3%"),
    ("スライムハンター", "通算100匹たおす", "攻撃+3%"),
    ("スライムスレイヤー", "通算1000匹たおす", "攻撃+8%"),
    ("研究者", "図鑑に10種を記す", "経験値+5%"),
    ("スライム博士", "図鑑に全30種を記す", "経験値+15%"),
    ("よき隣人", "クエストを10件達成", "お金+10%"),
    ("町の英雄", "クエストを60件達成", "お金+30%"),
    ("剣聖", "剣の熟練度10", "会心+8%"),
    ("地をゆらす者", "槌の熟練度10", "攻撃+8%"),
    ("流星", "槍の熟練度10", "攻撃+8%"),
    ("疾風", "短剣の熟練度10", "速さ+6"),
    ("大賢者", "杖の熟練度10", "魔力+10%"),
    ("金属コレクター", "全種の金属を手にする", "宝の落ちる率+20%"),
    ("名工の友", "オリハルコンの装備を作る", "防御+8%"),
    ("核づくし", "20種の核をすべて手にする", "核の落ちる率+25%"),
    ("まばゆい出会い", "ひかるスライムをたおす", "核の落ちる率+15%"),
    ("花火職人", "爆発に耐えて勝つ", "火耐性+25%"),
    ("王の友人", "スライムキングに勝つ", "最大HP+10%"),
    ("深みをのぞく者", "底なしの穴10階", "防御+6%"),
    ("奈落の住人", "底なしの穴50階", "すべて+5%"),
    ("はじまりを知る者", "はじまりのしずくに会う", "すべて+8%"),
    ("町おこし名人", "施設をすべて最高にする", "売値+20%"),
    ("大富豪", "所持金10万G", "お金+20%"),
    ("迷子さがし", "迷子を5人たすける", "視界+1"),
    ("ねぼすけ", "宿に50回泊まる", "最大MP+10%"),
    ("七転び八起き", "8回たおれる", "最大HP+8%"),
];

pub const ENV_IDX: [usize; 3] = [3, 14, 15];
pub static MASTER_PAL: &[u8; 48] = include_bytes!("../assets/master.pal");
