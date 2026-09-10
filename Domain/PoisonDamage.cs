namespace SlimeDungeon.Domain;

/// <summary>
/// What poison costs, in one place.
///
/// Two rates, because poison is felt in two different currencies. In a fight the unit is the round, and five
/// percent of maximum HP a round is a clock the player can count: a poisoned adventurer has twenty rounds in
/// them at the outside, and rather fewer than that with slimes also swinging. Walking, the unit is the step,
/// and a step is a far smaller commitment than a round — at one percent a poisoned adventurer can cross a
/// floor to the stairs, but not cross it, sweep it for chests, and fight their way out.
///
/// Both are proportions of <em>maximum</em> HP rather than current. Scaling off current HP is the mistake the
/// old rule made: the damage shrinks exactly as the danger grows, so it asymptotes towards never killing
/// anyone, and an affliction that cannot kill is one nobody bothers to cure.
/// </summary>
public static class PoisonDamage
{
    /// <summary>Per round of combat.</summary>
    public const double CombatFraction = 0.05;

    /// <summary>Per step taken in a dungeon.</summary>
    public const double StepFraction = 0.01;

    /// <summary>
    /// How often a poison slime's blow leaves poison behind. Flat rather than scaled by rank: the species is
    /// rare wherever it appears, and a rank-H poison slime is exactly as poisonous as an SS one — what differs
    /// between them is how hard they hit and how much of you a percent of your health is.
    /// </summary>
    public const double BiteChance = 0.5;

    public static int PerRound(int maxHp) => Amount(maxHp, CombatFraction);

    public static int PerStep(int maxHp) => Amount(maxHp, StepFraction);

    /// <summary>
    /// The floor of one point is what makes this bite at all at low levels. A rank-H adventurer has around
    /// twenty maximum HP, so a percent of it rounds to nothing — and poison that does nothing for the first
    /// ten levels teaches the player it can be ignored, which is precisely the habit this change exists to
    /// break.
    /// </summary>
    private static int Amount(int maxHp, double fraction) =>
        Math.Max(1, (int)Math.Floor(maxHp * fraction));
}
