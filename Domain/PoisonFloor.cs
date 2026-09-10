namespace SlimeDungeon.Domain;

/// <summary>
/// Tiles of poisoned ground, which start appearing at rank D.
///
/// The floor itself is the hazard, and unlike a slime it cannot be fought, fled or bargained with — it can only
/// be walked around, which is the point. Below rank D there are none at all: the bottom of the ladder is where
/// an adventurer is learning the shape of a dungeon, and a floor that hurts to stand on is a lesson for later.
/// </summary>
public static class PoisonFloor
{
    /// <summary>
    /// The most that can appear on one floor, doubling every rank from a single tile at D to sixteen at S.
    ///
    /// The actual number is rolled anywhere from none up to this, so a rank-D floor is usually clean and an
    /// SS floor is usually a minefield — but neither is guaranteed, and an unlucky C floor can be worse than a
    /// lucky B one. A hazard that is always exactly as bad as its rank says stops being something to look at.
    /// </summary>
    public static int MaxTiles(Rank rank) => rank switch
    {
        Rank.D => 1,
        Rank.C => 2,
        Rank.B => 4,
        Rank.A => 8,
        Rank.S or Rank.SS => 16,
        _ => 0,
    };

    /// <summary>What crossing one costs, whether or not it poisons you. Always paid, never dodged.</summary>
    public const double StepFraction = 0.10;

    /// <summary>And the chance it leaves poison behind on top of that.</summary>
    public const double InfectChance = 0.30;

    /// <summary>
    /// The toll for one tile. A tenth of maximum health is heavy on purpose — heavy enough that crossing three
    /// of them to reach a chest is a decision rather than a detour — and the floor of one point keeps it real
    /// at the bottom of the ladder, the same way <see cref="PoisonDamage"/> does.
    /// </summary>
    public static int StepDamage(int maxHp) => Math.Max(1, (int)Math.Floor(maxHp * StepFraction));
}
