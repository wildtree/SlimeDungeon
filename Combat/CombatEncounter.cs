using SlimeDungeon.Core;
using SlimeDungeon.Domain;

namespace SlimeDungeon.Combat;

public enum ActionOutcome { Hit, Miss, Fled, FleeFailed, NotEnoughMp, NoEffect }

public sealed record ActionResult(ActionOutcome Outcome, int Amount, string Message);

/// <summary>Pure battle logic: turn order, damage formulas, poison, rewards. No rendering/input here.</summary>
public sealed class CombatEncounter
{
    public required Player Player { get; init; }
    public required List<Slime> Enemies { get; init; }
    public Element? DungeonElement { get; init; }
    public Rank? DungeonRank { get; init; }

    /// <summary>
    /// Poison is the character's, not the battle's — see <see cref="Domain.Player.Poisoned"/>. Kept as a
    /// property here so the battle reads the same way it always did while the state outlives it.
    /// </summary>
    public bool PlayerPoisoned
    {
        get => Player.Poisoned;
        private set => Player.Poisoned = value;
    }
    public List<string> Log { get; } = new();
    public bool BattleOver { get; private set; }
    public bool PlayerWon { get; private set; }
    public bool PlayerFled { get; private set; }
    public int ExpReward { get; private set; }

    /// <summary>What was actually brought down, for the end-of-battle summary.</summary>
    public List<Slime> Defeated { get; } = new();

    /// <summary>Slimes that got away — white ones mostly. They are worth nothing.</summary>
    public List<Slime> Escaped { get; } = new();

    /// <summary>Ore prised out of the metal slimes killed here, for the end-of-battle summary.</summary>
    public List<Metal> MaterialsFound { get; } = new();

    /// <summary>Stones cut out of the gem slimes killed here.</summary>
    public List<Gem> GemsFound { get; } = new();

    /// <summary>
    /// Loot that had nowhere to go because the bag was full. Held rather than discarded so the player can be
    /// asked what to throw away — deciding that in the middle of a fight is not something the game should do
    /// on their behalf.
    /// </summary>
    public List<Item> Overflow { get; } = new();

    /// <summary>Set on victory when the EXP award pushed the player up at least one level; null otherwise.</summary>
    public LevelUpSummary? LevelUp { get; private set; }

    /// <summary>Enemies still in the fight. A slime that has run away is as gone as a dead one.</summary>
    public List<Slime> AliveEnemies => Enemies.Where(e => e.IsEngaged).ToList();

    /// <summary>Sum of every (living or not) enemy's AGL — used only for the flee-chance formula, which the
    /// spec defines against the opposing side's combined AGL rather than any single enemy.</summary>
    public int EnemyAglSum => Enemies.Sum(e => e.Stats.Agl);

    /// <summary>
    /// Splits the currently-alive enemies into those faster than the player (act before the player's turn
    /// this round) and those slower-or-equal (act after) — a proper per-combatant initiative order, each
    /// compared individually against the player's own AGL, rather than the player vs. the enemies' AGL total.
    /// </summary>
    public (List<Slime> Before, List<Slime> After) SplitEnemiesByInitiative()
    {
        var alive = AliveEnemies;
        var playerAgl = Player.EffectiveAgl;
        var before = alive.Where(e => e.Stats.Agl > playerAgl).OrderByDescending(e => e.Stats.Agl).ToList();
        var after = alive.Where(e => e.Stats.Agl <= playerAgl).OrderByDescending(e => e.Stats.Agl).ToList();
        return (before, after);
    }

    private void AddLog(string msg) => Log.Add(msg);

    // ---- Damage -----------------------------------------------------------------------------

    private static string MatchupNote(Matchup matchup) => matchup switch
    {
        Matchup.Advantage => "（効果的だ！）",
        Matchup.Disadvantage => "（効きが悪い）",
        _ => "",
    };

    /// <summary>How an elemental matchup moves an attack along the rank ladder.</summary>
    private static int MatchupSteps(Matchup matchup) => matchup switch
    {
        Matchup.Advantage => 1,
        Matchup.Disadvantage => -1,
        _ => 0,
    };

    // ---- Player actions ---------------------------------------------------------------------

    public ActionResult PlayerAttack(Slime target)
    {
        // A dragon slime's hide turns every blade ever forged but one. Nothing else is even worth swinging.
        if (target.IsDragon && !Player.WieldsSlimeSlayer)
        {
            var turned = $"{Player.Name}の攻撃！ しかし{target.DisplayLabel}の体には傷ひとつつかない";
            AddLog(turned);
            return new ActionResult(ActionOutcome.NoEffect, 0, turned);
        }

        // Steel finds nothing to bite on a white slime. It still counts as having been attacked, which is the
        // only thing that will make one turn and fight.
        if (target.IsWhite)
        {
            var noEffect = $"{Player.Name}の攻撃！ しかし{target.DisplayLabel}には武器が効かない";
            AddLog(noEffect);
            TryWhiteCounter(target);
            return new ActionResult(ActionOutcome.NoEffect, 0, noEffect);
        }

        var roll = CombatMath.Roll();
        if (roll.IsFailure)
        {
            var missed = $"{Player.Name}の攻撃は外れた";
            AddLog(missed);
            return new ActionResult(ActionOutcome.Miss, 0, missed);
        }

        var effectiveRank = Player.WeaponAttackRank + roll.RankSteps;
        var dmg = Math.Max(0,
            CombatMath.AttackDamage(effectiveRank, CombatMath.StatBonus(Player.EffectiveStr)) - target.Def);
        ApplyDamage(target, dmg);

        var crit = roll.IsCritical ? "会心の一撃！ " : "";
        var msg = $"{crit}{Player.Name}の攻撃！ {target.DisplayLabel}に{dmg}のダメージ";
        AddLog(msg);
        CheckVictory();
        return new ActionResult(ActionOutcome.Hit, dmg, msg);
    }

    /// <summary>
    /// A white slime does not start fights, but it will hit back — about half the time — at anything that has
    /// just struck at it, whether or not the blow actually did anything.
    /// </summary>
    private const double WhiteCounterChance = 0.5;

    private void TryWhiteCounter(Slime slime)
    {
        if (BattleOver || !slime.IsEngaged || RandomUtil.Shared.NextDouble() >= WhiteCounterChance)
            return;

        AddLog($"{slime.DisplayLabel}の反撃！");
        StrikePlayer(slime);
    }

    public ActionResult PlayerCastSpell(LearnedSpell spell, Slime? target)
    {
        var def = SpellDefinitions.All[spell.Id];
        var cost = SpellDefinitions.MpCost(spell.Rank);
        if (Player.Stats.Mp < cost)
            return new ActionResult(ActionOutcome.NotEnoughMp, 0, "MPが足りない！");

        Player.Stats.Mp -= cost;
        Player.Counters.SpellsCast++;

        switch (def.Effect)
        {
            case SpellEffect.Attack:
            {
                // Attack magic still covers the whole pack — that is what it buys for its MP. What it no
                // longer does is scale without limit: its damage is fixed by the spell's own rank, so a spell
                // kills slimes of its rank and no higher unless the element or a critical carries it up one.
                var targets = AliveEnemies;
                AddLog($"{Player.Name}の{def.Name}！");

                // One roll for the whole casting. A fizzled spell costs the MP anyway, which is the price of
                // reaching for magic instead of a weapon.
                var roll = CombatMath.Roll();
                if (roll.IsFailure)
                {
                    var failed = "しかし まほうは失敗した！";
                    AddLog(failed);
                    return new ActionResult(ActionOutcome.Miss, 0, failed);
                }

                if (roll.IsCritical)
                    AddLog("会心のまほう！");

                var total = 0;
                foreach (var enemy in targets)
                {
                    // Magic washes over a dragon slime and leaves nothing behind unless it was channelled
                    // through the one wand made of the same stuff the dragon is.
                    if (enemy.IsDragon && !Player.WieldsSlimeWand)
                    {
                        AddLog($"  {enemy.DisplayLabel}にはまったく効かない");
                        continue;
                    }

                    var vsMonster = Domain.ElementExtensions.GetMatchup(def.Element, ElementForDefense(enemy));
                    var matchupAdj = CombineWithDungeon(vsMonster, def.Element);
                    var effectiveRank = (int)spell.Rank + MatchupSteps(matchupAdj) + roll.RankSteps;
                    var dmg = Math.Max(0,
                        CombatMath.AttackDamage(effectiveRank, CombatMath.StatBonus(Player.EffectiveInt)) - enemy.Def);
                    ApplyDamage(enemy, dmg);
                    total += dmg;
                    AddLog($"  {enemy.DisplayLabel}に{dmg}のダメージ{MatchupNote(matchupAdj)}");
                }

                // Anything white that survived the blast gets its chance to hit back.
                foreach (var enemy in targets.Where(e => e.IsWhite && e.IsEngaged).ToList())
                    TryWhiteCounter(enemy);

                CheckVictory();
                return new ActionResult(ActionOutcome.Hit, total, $"{def.Name}で{targets.Count}体に合計{total}のダメージ");
            }
            case SpellEffect.Heal:
            {
                var amount = SpellDefinitions.HealAmount(spell.Rank, Player.Stats.MaxHp);
                Player.Stats.Hp = Math.Min(Player.Stats.MaxHp, Player.Stats.Hp + amount);
                var msg = $"{Player.Name}の{def.Name}！ HPが{amount}回復した";
                AddLog(msg);
                return new ActionResult(ActionOutcome.Hit, amount, msg);
            }
            case SpellEffect.Cure:
            {
                var success = RandomUtil.Shared.NextDouble() < SpellDefinitions.CureSuccessRate(spell.Rank);
                if (success && PlayerPoisoned)
                {
                    PlayerPoisoned = false;
                    var msg = $"{Player.Name}の{def.Name}！ 毒が治った";
                    AddLog(msg);
                    return new ActionResult(ActionOutcome.Hit, 0, msg);
                }
                var failMsg = $"{Player.Name}の{def.Name}！ しかし効果がなかった";
                AddLog(failMsg);
                return new ActionResult(ActionOutcome.NoEffect, 0, failMsg);
            }
            default:
                return new ActionResult(ActionOutcome.NoEffect, 0, "");
        }
    }

    public ActionResult PlayerUseItem(Item item, Slime? target)
    {
        switch (item.Category)
        {
            case ItemCategory.Herb:
            {
                var amount = ConsumableEffects.HerbHealAmount(item.Rank, Player.Stats.MaxHp);
                Player.Stats.Hp = Math.Min(Player.Stats.MaxHp, Player.Stats.Hp + amount);
                RemoveOneFromBag(item);
                var msg = $"{item.Name}を使った。HPが{amount}回復した";
                AddLog(msg);
                return new ActionResult(ActionOutcome.Hit, amount, msg);
            }
            case ItemCategory.Potion:
            {
                var amount = ConsumableEffects.PotionRestoreAmount(
                    item.Rank,
                    item.PotionKind == PotionKind.Hp ? Player.Stats.MaxHp : Player.Stats.MaxMp);

                if (item.PotionKind == PotionKind.Hp)
                    Player.Stats.Hp = Math.Min(Player.Stats.MaxHp, Player.Stats.Hp + amount);
                else
                    Player.Stats.Mp = Math.Min(Player.Stats.MaxMp, Player.Stats.Mp + amount);

                RemoveOneFromBag(item);
                var msg = $"{item.Name}を使った。{(item.PotionKind == PotionKind.Hp ? "HP" : "MP")}が{amount}回復した";
                AddLog(msg);
                return new ActionResult(ActionOutcome.Hit, amount, msg);
            }
            case ItemCategory.Antidote:
            {
                var success = RandomUtil.Shared.NextDouble() < ConsumableEffects.AntidoteSuccessRate(item.Rank);
                RemoveOneFromBag(item);
                if (success && PlayerPoisoned)
                {
                    PlayerPoisoned = false;
                    var msg = $"{item.Name}を使った。毒が治った";
                    AddLog(msg);
                    return new ActionResult(ActionOutcome.Hit, 0, msg);
                }
                var failMsg = $"{item.Name}を使った。しかし効果がなかった";
                AddLog(failMsg);
                return new ActionResult(ActionOutcome.NoEffect, 0, failMsg);
            }
            case ItemCategory.Firecracker:
            case ItemCategory.Caltrops:
                return ThrowAtPack(item);

            default:
                return new ActionResult(ActionOutcome.NoEffect, 0, "使えない");
        }
    }

    /// <summary>
    /// Throws a firecracker or scatters caltrops over the whole pack. Unlike a spell these never fizzle and
    /// never land a critical — being reliable is what a consumable buys you for its gold, where magic is free
    /// to re-cast but can waste its MP on a bad roll.
    /// </summary>
    private ActionResult ThrowAtPack(Item item)
    {
        var isFirecracker = item.Category == ItemCategory.Firecracker;
        var targets = AliveEnemies;

        AddLog(isFirecracker
            ? $"{item.Name}を投げつけた！"
            : $"{item.Name}をばらまいた！");
        RemoveOneFromBag(item);

        var total = 0;
        foreach (var enemy in targets)
        {
            // A dragon slime is untouched by anything that is not slime-forged, and a shop-bought firecracker
            // is about as far from that as it is possible to get.
            if (enemy.IsDragon)
            {
                AddLog($"  {enemy.DisplayLabel}にはまったく効かない");
                continue;
            }

            // Steel slides off a white slime and so do spikes — both are simply things with points on them.
            // A firecracker is a burst of fire, which is another matter entirely.
            if (enemy.IsWhite && !isFirecracker)
            {
                AddLog($"  {enemy.DisplayLabel}には効かない");
                continue;
            }

            // Firecrackers carry Fire and so ride the elemental matchup; caltrops carry nothing, which makes
            // them the dependable choice against a colour your magic is weak into.
            var steps = 0;
            if (isFirecracker)
            {
                var vsMonster = Domain.ElementExtensions.GetMatchup(Element.Fire, ElementForDefense(enemy));
                steps = MatchupSteps(CombineWithDungeon(vsMonster, Element.Fire));
            }

            var effectiveRank = (int)item.Rank + steps - (isFirecracker ? 0 : 1);
            var dmg = Math.Max(0, CombatMath.AttackDamage(effectiveRank, 0) - enemy.Def);
            ApplyDamage(enemy, dmg);
            total += dmg;

            var note = isFirecracker
                ? MatchupNote(CombineWithDungeon(
                    Domain.ElementExtensions.GetMatchup(Element.Fire, ElementForDefense(enemy)), Element.Fire))
                : "";
            AddLog($"  {enemy.DisplayLabel}に{dmg}のダメージ{note}");

            // Caltrops leave the ground unusable: whatever walks out of them is slowed for the rest of the fight.
            if (!isFirecracker && !enemy.Stats.IsDead)
            {
                var before = enemy.Stats.Agl;
                enemy.Stats.Agl = Math.Max(1, before / 2);
                if (enemy.Stats.Agl < before)
                    AddLog($"  {enemy.DisplayLabel}の動きが鈍った");
            }
        }

        foreach (var enemy in targets.Where(e => e.IsWhite && e.IsEngaged).ToList())
            TryWhiteCounter(enemy);

        CheckVictory();
        return new ActionResult(ActionOutcome.Hit, total, $"{item.Name}で{targets.Count}体に合計{total}のダメージ");
    }

    public ActionResult PlayerFlee()
    {
        double chance;
        if (Player.EffectiveAgl > EnemyAglSum)
        {
            chance = 1.0;
        }
        else
        {
            var diff = Player.EffectiveAgl - EnemyAglSum;
            chance = Math.Clamp(0.5 + diff * 0.05, 0.1, 0.9);
        }

        if (RandomUtil.Shared.NextDouble() < chance)
        {
            PlayerFled = true;
            BattleOver = true;
            // Poison is deliberately not cleared: running away saves your life, not your bloodstream.
            Player.Counters.TimesFled++;
            AddLog($"{Player.Name}は逃げ出した！");
            return new ActionResult(ActionOutcome.Fled, 0, "逃げ出した！");
        }

        AddLog($"{Player.Name}は逃げられなかった！");
        return new ActionResult(ActionOutcome.FleeFailed, 0, "逃げられなかった！");
    }

    // ---- Enemy turn --------------------------------------------------------------------------

    /// <summary>How often a white slime succeeds in slipping away on its turn.</summary>
    private const double WhiteFleeChance = 0.6;

    public ActionResult EnemyTurn(Slime enemy)
    {
        if (!enemy.IsEngaged)
            return new ActionResult(ActionOutcome.NoEffect, 0, "");

        // A white slime has no interest in a fight and spends its turns looking for a way out.
        if (enemy.IsWhite)
        {
            if (RandomUtil.Shared.NextDouble() < WhiteFleeChance)
            {
                enemy.HasFled = true;
                Escaped.Add(enemy);
                var gone = $"{enemy.DisplayLabel}は逃げていった…";
                AddLog(gone);
                CheckVictory();
                return new ActionResult(ActionOutcome.Fled, 0, gone);
            }

            var hesitated = $"{enemy.DisplayLabel}は逃げ道を探している";
            AddLog(hesitated);
            return new ActionResult(ActionOutcome.NoEffect, 0, hesitated);
        }

        return StrikePlayer(enemy);
    }

    /// <summary>
    /// A slime's blow. Rank H dungeons used to halve incoming damage; that was a workaround for an older
    /// formula where armour barely mitigated anything. Slimes roll for a critical or a fumble on the same
    /// curve the player does — luck cuts both ways.
    /// </summary>
    /// <summary>
    /// What a dragon's blow costs someone wearing the full slime-forged set, as a share of their maximum HP.
    ///
    /// This is a fraction rather than a number because the alternative does not work: the dragon has to kill
    /// outright through anything less than the full set, and be survivable through it, at whatever level the
    /// player happens to arrive at. Any fixed figure either evaporates against a high-level HP pool or kills a
    /// properly equipped adventurer who simply levelled less. Pinning it to max HP makes the fight the same
    /// fight for everyone: about five blows to the grave, so you will be drinking potions and you cannot
    /// afford to waste turns.
    /// </summary>
    private const double DragonBlowFraction = 0.25;

    /// <summary>The same blow when it lands well.</summary>
    private const double DragonCriticalFraction = 0.40;

    private ActionResult DragonStrike(Slime enemy)
    {
        var roll = CombatMath.Roll();
        if (roll.IsFailure)
        {
            var missed = $"{enemy.DisplayLabel}の攻撃を辛くもかわした！";
            AddLog(missed);
            return new ActionResult(ActionOutcome.Miss, 0, missed);
        }

        // No amount of ordinary armour is between you and this. Only the set is.
        if (!Player.HasFullSlimeArmour)
        {
            var lethal = Player.Stats.Hp;
            Player.Stats.Hp = 0;
            var killed = $"{enemy.DisplayLabel}の一撃！ 装備ごと消し飛ばされた…";
            AddLog(killed);
            CheckDefeat();
            return new ActionResult(ActionOutcome.Hit, lethal, killed);
        }

        var fraction = roll.IsCritical ? DragonCriticalFraction : DragonBlowFraction;
        var dmg = Math.Max(1, (int)Math.Ceiling(Player.Stats.MaxHp * fraction));
        Player.Stats.Hp = Math.Max(0, Player.Stats.Hp - dmg);

        var crit = roll.IsCritical ? "痛恨の一撃！ " : "";
        var msg = $"{crit}{enemy.DisplayLabel}の攻撃！ スライムの防具が受け止めた。{dmg}のダメージ";
        AddLog(msg);
        CheckDefeat();
        return new ActionResult(ActionOutcome.Hit, dmg, msg);
    }

    private ActionResult StrikePlayer(Slime enemy)
    {
        if (enemy.IsDragon)
            return DragonStrike(enemy);

        var roll = CombatMath.Roll();
        if (roll.IsFailure)
        {
            var missed = $"{enemy.DisplayLabel}の攻撃は外れた";
            AddLog(missed);
            return new ActionResult(ActionOutcome.Miss, 0, missed);
        }

        var power = roll.IsCritical
            ? (int)Math.Round(enemy.Stats.Str * CombatMath.RankStep)
            : enemy.Stats.Str;
        var dmg = CombatMath.Mitigated(power, Player.TotalDef);
        Player.Stats.Hp = Math.Max(0, Player.Stats.Hp - dmg);

        var crit = roll.IsCritical ? "痛恨の一撃！ " : "";
        var msg = $"{crit}{enemy.DisplayLabel}の攻撃！ {dmg}のダメージ";

        // A poison slime's bite poisons, and that is the whole of it.
        //
        // The old roll was `gaussian(0.5, 0.25) * rank / 10 > 0.5`, which is not a chance so much as an
        // accident of arithmetic: at rank H it needs a sample above 5.0 from a distribution centred on 0.5
        // with a standard deviation of 0.25 — roughly eighteen sigma, which is never. It only becomes a real
        // probability around rank C and reaches 50% at SS. So the species whose entire identity is poison
        // could not inflict any at the ranks where a player first meets one.
        //
        // Flat, and high, because a poison slime is rare enough to be an event when it turns up and poison is
        // now something that has to be cured rather than waited out.
        if (enemy.IsPoison && !PlayerPoisoned && RandomUtil.Shared.NextDouble() < PoisonDamage.BiteChance)
        {
            PlayerPoisoned = true;
            msg += "。毒を浴びた！";
        }

        AddLog(msg);
        CheckDefeat();
        return new ActionResult(ActionOutcome.Hit, dmg, msg);
    }

    /// <summary>
    /// The poison's bite for one round, taken the instant the player's command is locked in and before any of
    /// that round's actions play out.
    ///
    /// It used to be a tenth of *current* HP, applied after the player had acted. Both of those were wrong.
    /// Scaling off current HP meant the poison faded exactly as it became dangerous — the lower you got, the
    /// less it took — so it could never actually kill anyone, and a status that cannot kill is a status nobody
    /// spends a slot on curing. Five percent of the maximum is a flat, predictable drain that does not care
    /// how the fight is going, which is what turns "I am poisoned" into a clock.
    ///
    /// The minimum of one point matters at the bottom of the ladder: a rank-H adventurer has around twenty max
    /// HP, and five percent of that floors to one anyway — but a level-one character with an unlucky roll would
    /// otherwise take nothing at all.
    /// </summary>
    public void ApplyPoisonTick()
    {
        if (!PlayerPoisoned || BattleOver)
            return;

        var dmg = PoisonDamage.PerRound(Player.Stats.MaxHp);
        Player.Stats.Hp = Math.Max(0, Player.Stats.Hp - dmg);
        AddLog($"毒のダメージ！ {dmg}");
        CheckDefeat();
    }

    // ---- End-of-battle bookkeeping -----------------------------------------------------------

    /// <summary>
    /// The battle ends once nothing is left facing the player, whether it died or ran. Only the dead count
    /// for EXP and for the guild's bounty — a white slime that got away leaves you with nothing to show.
    /// </summary>
    private void CheckVictory()
    {
        if (BattleOver || Enemies.Any(e => e.IsEngaged))
            return;

        BattleOver = true;
        // Nor by winning. Poison outlives the fight now — that is what makes 毒消し草 worth carrying.

        foreach (var e in Enemies.Where(e => e.Stats.IsDead))
        {
            Defeated.Add(e);
            Player.RecordKill(e.Color, e.Rank);
            ExpReward += e.ExpValue(DungeonElement);

            // Most of a metal slime is slime. Only sometimes is there a usable piece of ore left in the mess.
            if (Metals.ForSlime(e.Color) is { } ore && RandomUtil.Shared.NextDouble() < Metals.MaterialDropChance)
            {
                if (Player.TryTakeMaterial(ore.Metal))
                {
                    MaterialsFound.Add(ore.Metal);
                    AddLog($"{ore.OreName}を手に入れた！");
                }
                else
                {
                    // No room. Rather than drop it on the floor, it is held back for the player to decide about
                    // once the fighting is over — see CombatScreen's overflow prompt.
                    Overflow.Add(ItemFactory.CreateMaterial(ore.Metal));
                    AddLog($"{ore.OreName}が出てきたが、鞄がいっぱいだ");
                }
            }

            // A gem is a solid thing in the middle of a creature that has just been hit hard, so it does not
            // always survive.
            if (e.Gem is { } gem && RandomUtil.Shared.NextDouble() < Gems.DropChance)
            {
                if (Player.BagHasRoom)
                {
                    Player.Bag.Add(ItemFactory.CreateGem(gem));
                    Player.RecordGem(gem);
                    GemsFound.Add(gem);
                    AddLog($"{Gems.NameOf(gem)}を手に入れた！");
                }
                else
                {
                    Overflow.Add(ItemFactory.CreateGem(gem));
                    AddLog($"{Gems.NameOf(gem)}が出てきたが、鞄がいっぱいだ");
                }
            }
        }

        PlayerWon = Defeated.Count > 0;
        if (PlayerWon)
            Player.Counters.BattlesWon++;

        // No purse comes off a slime. The tally goes to the guild, which pays for the trip's work at the desk.
        LevelUp = Player.AddExp(ExpReward);
        AddLog(Defeated.Count > 0 ? $"勝利！ EXP {ExpReward} 獲得" : "スライムは逃げ去った…");
        if (LevelUp is { } up)
            AddLog($"レベルが{up.ToLevel}に上がった！");
    }

    private void CheckDefeat()
    {
        if (Player.Stats.IsDead)
        {
            BattleOver = true;
            // (Nothing to clear on death; the character is archived as they fell.)
            AddLog($"{Player.Name}は倒れてしまった…");
        }
    }

    private Element ElementForDefense(Slime target) => target.Element;

    /// <summary>
    /// Combines the spell-vs-monster matchup with the dungeon's own ambient elemental bias (a dungeon
    /// amplifies the spell element that beats it and dampens the one it beats, independent of the target).
    /// Conflicting signals (one favorable, one unfavorable) cancel out to neutral.
    /// </summary>
    private Matchup CombineWithDungeon(Matchup vsMonster, Element spellElement)
    {
        var vsDungeon = Matchup.Neutral;
        if (DungeonElement is { } de && de != Element.None)
        {
            if (Domain.ElementExtensions.StrongSpellElementIn(de) == spellElement) vsDungeon = Matchup.Advantage;
            else if (Domain.ElementExtensions.WeakElementIn(de) == spellElement) vsDungeon = Matchup.Disadvantage;
        }

        if (vsMonster == vsDungeon) return vsMonster;
        if (vsMonster == Matchup.Neutral) return vsDungeon;
        if (vsDungeon == Matchup.Neutral) return vsMonster;
        return Matchup.Neutral;
    }

    private static void ApplyDamage(Slime target, int dmg) =>
        target.Stats.Hp = Math.Max(0, target.Stats.Hp - dmg);

    /// <summary>Spends one of a consumable, whether it was readied in an item slot or loose in the bag.</summary>
    private void RemoveOneFromBag(Item item) => Player.ConsumeOne(item);
}
