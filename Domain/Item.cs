using System.Text.Json.Serialization;

namespace SlimeDungeon.Domain;

/// <summary>
/// Saves carry these as the dictionary keys of <see cref="Player.Equipment"/>, which System.Text.Json writes
/// by name — so entries may be added freely, but an existing name must never be changed or a save would load
/// with that piece of gear silently missing.
/// </summary>
// Serialised as integers, so entries may only be appended. Item3..Item8 arrived with the belt: how many of
// them are actually usable is the belt's business, not this enum's.
public enum EquipSlot
{
    RightHand, LeftHand, Arm, Body, Head, Feet,
    Item1, Item2, Item3, Item4, Item5, Item6, Item7, Item8,
}

/// <summary>
/// Serialised as integers in existing saves, so entries may only ever be appended — inserting one would turn
/// every saved herb into a helmet.
/// </summary>
public enum ItemCategory
{
    Weapon, Shield, Armor, Helmet, Gauntlet, Shoes, Bag, Herb, Antidote, Potion, Scroll, FullMapReveal,

    /// <summary>Thrown, bursts, burns the whole pack.</summary>
    Firecracker,

    /// <summary>Scattered underfoot: hurts everything standing on it and slows what survives.</summary>
    Caltrops,

    /// <summary>A stone cut out of a gem slime's core. Not used for anything — sold, or handed to whoever
    /// commissioned it.</summary>
    Gemstone,

    /// <summary>Ore prised out of a metal slime. Carried like anything else, forged with, sold or delivered.</summary>
    Material,

    /// <summary>Worn, and holds the consumables that can be reached mid-fight. See <see cref="Player.EquippedBelt"/>.</summary>
    Belt,
}

public enum WeaponKind { Sword, Wand }

public enum PotionKind { Hp, Mp }

/// <summary>
/// A single flat item model covering every item category in the spec (equipment, consumables, scrolls, the bag).
/// Kind-specific data lives in optional fields rather than a class hierarchy, which keeps JSON save/load simple.
/// </summary>
public sealed class Item
{
    public required string Name { get; set; }
    public required ItemCategory Category { get; init; }
    public Rank Rank { get; init; } = Rank.H;

    /// <summary>Shop buy price.</summary>
    public int Value { get; init; }
    public int Quantity { get; set; } = 1;

    /// <summary>Shop sell price — a shop wouldn't buy back at the same price it sells for, so this is a
    /// fraction of <see cref="Value"/> (never less than 1G, so even junk is worth something).</summary>
    [JsonIgnore]
    public int SellValue => Math.Max(1, Value / 2);

    public WeaponKind WeaponKind { get; init; }

    /// <summary>Weapon: STR (Sword) or INT (Wand). Gauntlet: DEX. Shoes: AGL.</summary>
    public int StatBonus { get; init; }

    /// <summary>Shield/Armor/Helmet damage reduction.</summary>
    public int Def { get; init; }

    /// <summary>Bag: number of inventory slots it grants.</summary>
    public int BagCapacity { get; init; }

    /// <summary>Belt: how many consumables it can hold ready. Zero on everything else, which is also what a
    /// save written before belts existed loads with — see <see cref="Player.ItemSlotCount"/>.</summary>
    public int BeltSlots { get; init; }

    /// <summary>Scroll: the spell it teaches.</summary>
    public SpellId SpellTaught { get; init; }

    /// <summary>Potion: which resource it restores.</summary>
    public PotionKind PotionKind { get; init; }

    /// <summary>
    /// Set on anything that came off the guild's anvil, to the id of the recipe that made it. It is what tells
    /// the dragon's hide apart from an ordinary sword, and what the collector titles count. Null on everything
    /// bought, found or started with.
    /// </summary>
    public string? ForgeId { get; init; }

    /// <summary>Which stone this is, for <see cref="ItemCategory.Gemstone"/>. Null on everything else.</summary>
    public Gem? Gem { get; init; }

    /// <summary>Which ore this is, for <see cref="ItemCategory.Material"/>. Null on everything else.</summary>
    public Metal? Metal { get; init; }

    /// <summary>Gear that occupies one of the six body slots.
    /// Weapon/Shield may go in either hand (the player picks); everything else has one fixed slot.</summary>
    [JsonIgnore]
    public bool IsEquippable => Category is ItemCategory.Weapon or ItemCategory.Shield or ItemCategory.Armor
        or ItemCategory.Helmet or ItemCategory.Gauntlet or ItemCategory.Shoes;

    /// <summary>
    /// Consumables that can be readied in one of the two item slots. Only readied items can be reached in the
    /// middle of a fight — rummaging through a pack while a slime is on you is not something the spec allows —
    /// and in exchange a readied item is off the bag's books, freeing a slot for loot.
    /// </summary>
    [JsonIgnore]
    public bool IsPocketable => Category is ItemCategory.Herb or ItemCategory.Potion or ItemCategory.Antidote
        or ItemCategory.Firecracker or ItemCategory.Caltrops;

    /// <summary>Thrown at the enemy rather than used on yourself — the offensive half of the item slots.</summary>
    [JsonIgnore]
    public bool IsThrowable => Category is ItemCategory.Firecracker or ItemCategory.Caltrops;

    /// <summary>
    /// True for anything the player can wear or carry in a slot of its own — body gear, a readied consumable,
    /// or the bag itself. The bag has no <see cref="EquipSlot"/> (it lives in <see cref="Player.EquippedBag"/>),
    /// but it is still equipment as far as the inventory screen is concerned, and leaving it out of this meant a
    /// bag picked up in a dungeon could only ever be thrown away.
    /// </summary>
    [JsonIgnore]
    public bool HasEquipSlot => IsEquippable || IsPocketable
                                || Category is ItemCategory.Bag or ItemCategory.Belt;

    /// <summary>
    /// Which slot this item belongs in. The consumable case is answered from <see cref="IsPocketable"/> rather
    /// than by listing categories again: the list used to be spelled out separately here and in three places
    /// in the inventory screen, and adding firecrackers updated some of them and not others — which left the
    /// new items with an "equip" option that silently did nothing at all.
    /// </summary>
    public bool CanEquipToSlot(EquipSlot slot)
    {
        // Any item slot will do as far as the item is concerned. How many of them the adventurer actually has
        // depends on the belt they are wearing, which is a fact about the person and not about the herb — see
        // <see cref="Player.TryEquip"/>, where the capacity is enforced.
        if (IsPocketable)
            return Player.AllItemSlots.Contains(slot);

        return Category switch
        {
            ItemCategory.Weapon or ItemCategory.Shield => slot is EquipSlot.RightHand or EquipSlot.LeftHand,
            ItemCategory.Armor => slot == EquipSlot.Body,
            ItemCategory.Helmet => slot == EquipSlot.Head,
            ItemCategory.Gauntlet => slot == EquipSlot.Arm,
            ItemCategory.Shoes => slot == EquipSlot.Feet,
            _ => false,
        };
    }

    public Item Clone() => new()
    {
        Name = Name,
        Category = Category,
        Rank = Rank,
        Value = Value,
        Quantity = Quantity,
        WeaponKind = WeaponKind,
        StatBonus = StatBonus,
        Def = Def,
        BagCapacity = BagCapacity,
        BeltSlots = BeltSlots,
        SpellTaught = SpellTaught,
        PotionKind = PotionKind,
        ForgeId = ForgeId,
        Gem = Gem,
        Metal = Metal,
    };
}
