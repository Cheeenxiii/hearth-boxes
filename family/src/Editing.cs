using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>What the player can change on a creature that no game lets them change.</summary>
internal enum Trait
{
    Shiny,
    Nature,
    Ability,

    /// <summary>One of the values that it was born with.</summary>
    Gene,
}

/// <summary>
/// Changes what a creature was born with. Generations 3 and 4 read most of it from one number, and generations 1 and 2
/// read the colour from the genes: everything else that the player reads stays the same when it can.
/// </summary>
internal static class Editing
{
    private const int NatureCount = 25;
    private const int HiddenSlot = 2;

    /// <summary>
    /// Changes a trait by so many steps. A gene stops at its ends, and the others come round. Returns null when no
    /// creature looks like this.
    /// </summary>
    /// <param name="stat">The gene, in the order of <see cref="Describe"/>.</param>
    public static PKM? Change(PKM creature, Trait trait, int stat, int by)
    {
        if (creature.IsEgg)
            return null;
        var edited = creature.Clone();
        if (edited is GBPKM old)
        {
            ChangeOld(old, trait, stat, by);
        }
        else
        {
            var traits = Traits.Of(edited);
            var changed = trait switch
            {
                Trait.Shiny => traits with { Shiny = !traits.Shiny },
                Trait.Nature => traits with { Nature = (Nature)Around((int)traits.Nature + by, NatureCount) },
                Trait.Ability => traits with { AbilitySlot = NextSlot(edited, traits.AbilitySlot, by) },
                _ => traits.WithGene(Describe.StatOrder[stat], by, edited.MaxIV),
            };
            if (NumberFor(edited, changed, edited.PID) is not { } number)
                return null;
            Write(edited, changed, number);
        }
        edited.RefreshChecksum();
        return edited;
    }

    /// <summary>Gives a creature back what it was born with and its moves, from one of its former states.</summary>
    public static PKM Restore(PKM creature, PKM former)
    {
        former = Travel.In(creature.Format, former);
        var restored = creature.Clone();
        var traits = Traits.Of(former);
        // An evolution takes the ability from the number.
        if (former.Species != creature.Species)
            traits = traits with { AbilitySlot = former.AbilityNumber >> 1 };
        Write(restored, traits, former.PID);
        var boosts = former.Moves.Select((move, slot) =>
        {
            var place = Array.IndexOf(creature.Moves, move);
            return Math.Max(Travel.Boosts(former)[slot], place >= 0 ? Travel.Boosts(creature)[place] : 0);
        }).ToArray();
        restored.SetMoves(former.Moves);
        Travel.SetBoosts(restored, boosts);
        restored.HealPP();
        restored.RefreshChecksum();
        return restored;
    }

    /// <summary>Puts a move in a slot. If the creature knows it already, the two slots change places.</summary>
    public static PKM Teach(PKM creature, int slot, ushort move)
    {
        var taught = creature.Clone();
        var former = move == 0 ? -1 : Array.IndexOf(creature.Moves, move);
        var boosts = Travel.Boosts(creature);
        if (former >= 0)
            Put(taught, former, creature.GetMove(slot), boosts[slot]);
        Put(taught, slot, move, former >= 0 ? boosts[former] : 0);
        taught.FixMoves();
        taught.HealPP();
        taught.RefreshChecksum();
        return taught;
    }

    /// <summary>
    /// Changes on the last copy of a creature what the player changed on the creature since. No game changes any of this,
    /// so a copy that comes back has nothing to tell of it.
    /// </summary>
    public static void Carry(PKM before, PKM after, PKM onto)
    {
        before = Travel.In(after.Format, before);
        CarryTraits(before, after, onto);
        CarryMoves(before, after, onto);
    }

    private static void CarryTraits(PKM before, PKM after, PKM onto)
    {
        var (then, now, traits) = (Traits.Of(before), Traits.Of(after), Traits.Of(onto));
        if (then.IsSameAs(now) && before.PID == after.PID)
            return;
        if (now.Shiny != then.Shiny)
            traits = traits with { Shiny = now.Shiny };
        if (now.Nature != then.Nature)
            traits = traits with { Nature = now.Nature };
        if (now.AbilitySlot != then.AbilitySlot)
            traits = traits with { AbilitySlot = now.AbilitySlot == HiddenSlot && onto.Format < 5 ? 0 : now.AbilitySlot };
        var genes = traits.Genes.ToArray();
        for (var stat = 0; stat < genes.Length; stat++)
        {
            if (now.Genes[stat] != then.Genes[stat])
                genes[stat] = now.Genes[stat];
        }
        traits = traits with { Genes = genes };
        var number = before.PID == after.PID ? onto.PID : after.PID;
        // A number of the same generation shows the same creature already.
        if ((onto.Format == after.Format ? number : NumberFor(onto, traits, number)) is { } fitting)
            Write(onto, traits, fitting);
    }

    /// <summary>The moves that the copy learned stay as long as there is a place.</summary>
    private static void CarryMoves(PKM before, PKM after, PKM onto)
    {
        var (then, now, boosts) = (before.Moves, after.Moves, Travel.Boosts(after));
        var forgotten = then.Where(move => move != 0 && !now.Contains(move)).ToArray();
        for (var slot = 0; slot < now.Length; slot++)
        {
            var move = now[slot];
            if (move == 0 || move > onto.MaxMoveID || then.Contains(move) || onto.Moves.Contains(move))
                continue;
            var place = Array.FindIndex(onto.Moves, forgotten.Contains);
            if (place < 0)
                place = Array.IndexOf(onto.Moves, (ushort)0);
            if (place < 0)
                place = Array.FindIndex(onto.Moves, learned => !now.Contains(learned));
            // A glitch can make a creature know the same move twice.
            Put(onto, place < 0 ? slot : place, move, boosts[slot]);
        }
        for (var slot = 0; slot < now.Length; slot++)
        {
            if (forgotten.Contains(onto.GetMove(slot)))
                Put(onto, slot, 0, 0);
        }
        onto.FixMoves();
    }

    private static void Put(PKM creature, int slot, ushort move, int boost)
    {
        var boosts = Travel.Boosts(creature);
        boosts[slot] = boost;
        creature.SetMove(slot, move);
        Travel.SetBoosts(creature, boosts);
    }

    /// <summary>What a creature was born with, but for what the number decides alone.</summary>
    /// <param name="Genes">In the order of PKHeX.Core.</param>
    private readonly record struct Traits(bool Shiny, Nature Nature, int AbilitySlot, int[] Genes)
    {
        public static Traits Of(PKM creature) => new(
            creature.IsShiny,
            creature.Nature,
            SlotOf(creature),
            [.. Enumerable.Range(0, 6).Select(creature.GetIV)]);

        public bool LooksLike(Traits other) => this with { Genes = other.Genes } == other;

        public bool IsSameAs(Traits other) => LooksLike(other) && Genes.SequenceEqual(other.Genes);

        public Traits WithGene(int stat, int by, int most)
        {
            var genes = Genes.ToArray();
            genes[stat] = Math.Clamp(genes[stat] + by, 0, most);
            return this with { Genes = genes };
        }
    }

    /// <summary>
    /// Evolving can leave a creature of generation 4 or 5 with an ability that is not the one of its number.
    /// </summary>
    private static int SlotOf(PKM creature)
    {
        if (creature is PK3 { AbilityBit: var second })
            return second ? 1 : 0;
        var slot = creature.PersonalInfo.GetIndexOfAbility(creature.Ability);
        return creature is PK5 { HiddenAbility: true } ? HiddenSlot : slot >= 0 ? slot : creature.AbilityNumber >> 1;
    }

    /// <summary>The number of a creature with these traits: this one if it can be, and null if there is none.</summary>
    private static uint? NumberFor(PKM creature, Traits traits, uint number)
    {
        var isAlike = traits.LooksLike(Traits.Of(creature));
        return creature.Format <= 2 || (isAlike && number == creature.PID) ? number : Personality.Fitting(number, LookOf(creature, traits));
    }

    private static void Write(PKM creature, Traits traits, uint number)
    {
        if (creature.Format >= 3)
        {
            creature.PID = number;
            if (creature is PK5 modern)
                (modern.Nature, modern.HiddenAbility) = (traits.Nature, traits.AbilitySlot == HiddenSlot);
            if (creature is PK3 old)
                old.AbilityBit = Travel.HasTwoAbilities(old.PersonalInfo) && traits.AbilitySlot == 1;
            else
                Travel.SetAbility(creature, traits.AbilitySlot);
        }
        for (var stat = 0; stat < 6; stat++)
            creature.SetIV(stat, traits.Genes[stat]);
    }

    private static Personality.Look LookOf(PKM creature, Traits traits)
    {
        var info = creature.PersonalInfo;
        return new Personality.Look(
            creature.Species,
            creature.Format == 5 ? null : traits.Nature,
            info.IsDualGender ? creature.Gender : null,
            Travel.EvolvedGenderOf(creature),
            creature.Version != GameVersion.CXD && Travel.HasTwoAbilities(info) && traits.AbilitySlot != HiddenSlot ? traits.AbilitySlot == 1 : null,
            creature is PK3 { Species: (int)Species.Unown } ? creature.Form : null,
            (ushort)(creature.TID16 ^ creature.SID16),
            traits.Shiny,
            AbilityBit: creature.Gen5 ? 16 : 0);
    }

    /// <summary>The next place among the abilities of a species that are not the same.</summary>
    private static int NextSlot(PKM creature, int slot, int by)
    {
        var info = creature.PersonalInfo;
        var slots = Enumerable.Range(0, info.AbilityCount)
            .Where(index => info.GetAbilityAtIndex(index) != 0)
            .DistinctBy(info.GetAbilityAtIndex)
            .ToArray();
        var place = Array.FindIndex(slots, index => info.GetAbilityAtIndex(index) == info.GetAbilityAtIndex(slot));
        return slots[Around(place + by, slots.Length)];
    }

    private static void ChangeOld(GBPKM creature, Trait trait, int stat, int by)
    {
        switch (trait)
        {
            case Trait.Shiny when creature.IsShiny:
                creature.IV_DEF++;
                break;
            case Trait.Shiny:
                creature.SetShiny();
                break;
            case Trait.Gene:
                // The one of health comes from the others, and the two special ones are the same.
                var index = Describe.StatOrder[stat] == 5 ? 4 : Describe.StatOrder[stat];
                creature.SetIV(index, Math.Clamp(creature.GetIV(index) + by, 0, creature.MaxIV));
                break;
        }
    }

    private static int Around(int index, int count) => ((index % count) + count) % count;
}
