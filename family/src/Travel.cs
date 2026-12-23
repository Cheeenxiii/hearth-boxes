using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>Why a creature cannot go to a game.</summary>
internal enum Refusal
{
    /// <summary>The game does not have this creature, or not in this form.</summary>
    Unknown,

    /// <summary>An egg only hatches in the generation that laid it.</summary>
    Egg,

    /// <summary>In generations 1 and 2, the games of Japan, of Korea and of the rest of the world do not mix.</summary>
    Alphabet,

    /// <summary>No road goes between generations 1 and 2 and the next ones.</summary>
    Generation,

    /// <summary>
    /// The number that generations 3 and 4 read the look of a creature from cannot show this one: a few shiny Unown.
    /// </summary>
    Look,
}

/// <summary>The characters that a game of generations 1 and 2 writes.</summary>
internal enum Alphabet
{
    Western,
    Japanese,
    Korean,
}

/// <summary>What a copy looked like when it last left a game, and what its original was then.</summary>
internal sealed record Stay(PKM Original, PKM Copy);

/// <summary>A copy of a creature for a game, and what of the original is not on it.</summary>
internal sealed record Departure(
    PKM Copy,
    ushort[] LostMoves,
    bool ItemStays,
    bool AbilityChanges,
    bool NicknameStays,
    bool TrainerChanges);

/// <summary>A creature back home, and what it could not take in.</summary>
/// <param name="StrandedItem">The object that only the copy has, under its number in the copy's generation, or 0.</param>
/// <param name="LeftItem">
/// The object that the creature had to put down to go up to a new generation, under its number in the former one, or 0.
/// </param>
internal sealed record Return(PKM Creature, ushort[] LearnedMoves, int StrandedItem, int LeftItem);

/// <summary>
/// Takes creatures from one generation to another. The original stays as it was: a game gets a copy, and what changes
/// on the copy is carried back.
/// </summary>
internal static class Travel
{
    static Travel() => EntityConverter.RetainMetDateTransfer45 = true;

    public static Refusal? Refuse(PKM creature, Game game, Alphabet alphabet)
    {
        if (creature.Format != game.Generation)
        {
            if (creature.Format <= 2 != game.Generation <= 2)
                return Refusal.Generation;
            if (creature.IsEgg)
                return Refusal.Egg;
        }
        if (!game.Knows(creature.Species, FormIn(creature, game)))
            return Refusal.Unknown;
        // Generation 5 refuses the Pichu that an event gave to generation 4.
        if (creature is PK4 { Species: (int)Species.Pichu, Form: not 0 } && game.Generation == 5)
            return Refusal.Unknown;
        if (creature.Format <= 2 && AlphabetOf(creature) != alphabet)
            return Refusal.Alphabet;
        if (creature.Format > game.Generation && game.Generation >= 3 && NumberIn(game.Generation, creature) is null)
            return Refusal.Look;
        return null;
    }

    /// <summary>The copy for a game: a new one, or the one that was there last with what the original lived since.</summary>
    public static Departure Depart(PKM original, Game game, Stay? last = null)
    {
        var copy = last is null ? Convert(original, game.Generation) : Carry(last.Original, original, last.Copy).Creature;
        if (copy.Format != game.Generation)
            throw new RequestException("the last copy is not of this game");
        SetForm(copy, FormIn(copy, game));
        if (!game.Holds(copy.HeldItem))
            copy.HeldItem = 0;
        if (copy.MoveCount == 0)
            Teach(copy);
        copy.HealPP();
        copy.RefreshChecksum();
        var known = MovesOf(copy);
        return new Departure(
            copy,
            [.. MovesOf(original).Where(move => !known.Contains(move))],
            ItemStays: original.HeldItem != 0 && (copy.HeldItem == 0 || copy.HeldItem != ItemIn(copy, original.HeldItem, original)),
            AbilityChanges: original.Format >= 3 && copy.Ability != original.Ability,
            NicknameStays: original.IsNicknamed && copy.Nickname != original.Nickname,
            TrainerChanges: copy.OriginalTrainerName != original.OriginalTrainerName);
    }

    /// <summary>
    /// Carries what changed between two states of a creature onto another state of it, which can be of another
    /// generation. Everything else on that one stays as it is.
    /// </summary>
    public static Return Carry(PKM before, PKM after, PKM onto)
    {
        // The creature went up to a new generation between the two states.
        if (before.Format < after.Format)
            before = Raise(before, after.Format).Creature;
        if (before.Format != after.Format)
            throw new RequestException("the second state of the creature is of an older generation");
        // Nothing is known of what is in an egg. Once hatched, it is the creature that the game made of it.
        if (before.IsEgg && !after.IsEgg)
            return new Return(after.Clone(), [], 0, 0);
        var (result, leftItem) = (onto.Clone(), 0);
        if (after.Species != before.Species)
        {
            // The creature became one that its first generation does not have: it goes on in the new one.
            if (after.Species > result.MaxSpeciesID)
                (result, leftItem) = Raise(result, after.Format);
            Evolve(result, after.Species, after.Form);
        }
        else if (after.Form != before.Form && (result.Format == after.Format || after.Form < result.PersonalInfo.FormCount))
        {
            SetForm(result, after.Form);
        }
        if (after.EXP != before.EXP)
            result.EXP = after.EXP;
        if (after.Nickname != before.Nickname && (after.IsNicknamed || before.IsNicknamed))
            Name(result, after);
        for (var stat = 0; stat < 6; stat++)
        {
            if (after.GetEV(stat) != before.GetEV(stat))
                result.SetEV(stat, Math.Min(after.GetEV(stat), result.MaxEV));
        }
        var friendship = after.OriginalTrainerFriendship - before.OriginalTrainerFriendship;
        result.OriginalTrainerFriendship = (byte)Math.Clamp(result.OriginalTrainerFriendship + friendship, 0, byte.MaxValue);
        if (after.PokerusStrain != before.PokerusStrain || after.PokerusDays != before.PokerusDays)
            (result.PokerusStrain, result.PokerusDays) = (after.PokerusStrain, after.PokerusDays);
        CarryContests(before, after, result);
        CarryBoosts(before, after, result);
        Ribbons.Carry(before, after, result);
        var strandedItem = CarryItem(before, after, result);
        result.RefreshChecksum();
        var known = MovesOf(before);
        return new Return(result, [.. MovesOf(after).Where(move => !known.Contains(move))], strandedItem, leftItem);
    }

    /// <summary>Turns a creature into its evolution, as the games do.</summary>
    public static void Evolve(PKM creature, ushort species, byte form)
    {
        var named = creature.IsNicknamed;
        // Generations 1 and 2 only tell the language through the name of the species.
        var language = creature.Language;
        var ability = creature.AbilityNumber >> 1;
        var ratio = creature.PersonalInfo.Gender;
        creature.Species = species;
        if (creature.Format >= 4)
        {
            creature.Form = form;
            SetAbility(creature, ability);
            // The same number can be of the other sex in a species that has more males.
            if (creature.PersonalInfo.Gender != ratio)
                creature.Gender = EntityGender.GetFromPIDAndRatio(creature.PID, creature.PersonalInfo.Gender);
        }
        if (named)
            return;
        if (creature is GBPKM old)
            old.SetNotNicknamed(language);
        else
            creature.SetDefaultNickname();
    }

    private static void SetForm(PKM creature, byte form)
    {
        if (creature.Form == form || creature.Format < 4)
            return;
        var ability = creature.AbilityNumber >> 1;
        creature.Form = form;
        SetAbility(creature, ability);
    }

    /// <summary>Generation 3 only writes the slot of the ability. The next ones also write the ability itself.</summary>
    private static void SetAbility(PKM creature, int slot) =>
        creature.Ability = creature.PersonalInfo.GetAbilityAtIndex(Math.Min(slot, creature.PersonalInfo.AbilityCount - 1));

    private static PKM Convert(PKM original, int generation) =>
        original.Format == generation ? original.Clone()
        : original.Format < generation || original.Format == 2 ? Official(original, generation)
        : Backwards(original, generation);

    /// <summary>
    /// Takes an original up for good. The way of the games makes a creature forget the moves that opened paths in the
    /// former generation; here it keeps them, since it did not choose to leave.
    /// </summary>
    private static (PKM Creature, int LeftItem) Raise(PKM creature, int generation)
    {
        var raised = Official(creature, generation);
        raised.SetMoves(creature.Moves);
        SetBoosts(raised, Boosts(creature));
        raised.HealPP();
        raised.HeldItem = ItemIn(raised, creature.HeldItem, creature);
        raised.RefreshChecksum();
        return (raised, raised.HeldItem == 0 ? creature.HeldItem : 0);
    }

    private static PKM Official(PKM creature, int generation)
    {
        Type format = generation switch
        {
            1 => typeof(PK1),
            2 => typeof(PK2),
            4 => typeof(PK4),
            5 => typeof(PK5),
            _ => throw new RequestException($"no game takes a creature up to generation {generation}"),
        };
        return EntityConverter.ConvertToType(creature, format, out var result)
            ?? throw new RequestException($"the creature cannot reach generation {generation}: {result}");
    }

    /// <summary>The way back that the games never had, from generations 4 and 5 to 3 and 4.</summary>
    private static PKM Backwards(PKM creature, int generation)
    {
        PKM copy = generation == 3 ? new PK3() : new PK4();
        copy.Species = creature.Species;
        copy.ID32 = creature.ID32;
        copy.Language = LanguageIn(generation, creature.Language);
        var second = HasSecondAbility(creature, copy.PersonalInfo);
        copy.PID = NumberIn(generation, creature)
            ?? throw new RequestException("no number gives the creature this look in an older generation");
        if (copy is PK3 old)
        {
            old.AbilityBit = second;
        }
        else
        {
            copy.Gender = creature.Gender;
            copy.Form = creature.Form;
            copy.Ability = copy.PersonalInfo.GetAbilityAtIndex(second ? 1 : 0);
        }
        copy.EXP = creature.EXP;
        for (var stat = 0; stat < 6; stat++)
        {
            copy.SetIV(stat, creature.GetIV(stat));
            copy.SetEV(stat, creature.GetEV(stat));
        }
        (copy.Move1, copy.Move2, copy.Move3, copy.Move4) =
            (MoveIn(copy, creature.Move1), MoveIn(copy, creature.Move2), MoveIn(copy, creature.Move3), MoveIn(copy, creature.Move4));
        SetBoosts(copy, Boosts(creature));
        copy.FixMoves();
        NameTrainer(copy, creature.OriginalTrainerName);
        copy.OriginalTrainerGender = creature.OriginalTrainerGender;
        copy.OriginalTrainerFriendship = creature.OriginalTrainerFriendship;
        Name(copy, creature);
        (copy.PokerusStrain, copy.PokerusDays) = (creature.PokerusStrain, creature.PokerusDays);
        copy.FatefulEncounter = creature.FatefulEncounter;
        copy.Ball = creature.Ball <= copy.MaxBallID ? creature.Ball : (byte)Ball.Poke;
        copy.HeldItem = ItemIn(copy, creature.HeldItem, creature);
        // The copy says that it comes from a trade, whatever game first caught the creature.
        copy.Version = creature.Version <= copy.MaxGameID ? creature.Version : 0;
        copy.MetLevel = creature.MetLevel;
        copy.MetLocation = generation == 3 ? Met.TradeInGeneration3 : Locations.LinkTrade4;
        if (copy is PK4)
            copy.MetDate = creature.MetDate;
        CarryContests(EntityBlank.GetBlank(creature.Format), creature, copy);
        Ribbons.Copy(creature, copy);
        return copy;
    }

    private static class Met
    {
        public const ushort TradeInGeneration3 = 0xFE;
    }

    /// <summary>The number that the creature has in an older generation, if there is one that shows the same creature.</summary>
    private static uint? NumberIn(int generation, PKM creature)
    {
        var older = Format.Blank(generation);
        older.Species = creature.Species;
        var info = older.PersonalInfo;
        return Personality.Fitting(creature.PID, new Personality.Look(
            creature.Species,
            creature.Nature,
            info.IsDualGender ? creature.Gender : null,
            HasTwoAbilities(info) ? HasSecondAbility(creature, info) : null,
            generation == 3 && creature.Species == (int)Species.Unown ? creature.Form : null,
            (ushort)(creature.TID16 ^ creature.SID16),
            creature.IsShiny));
    }

    private static bool HasTwoAbilities(IPersonalInfo info) => info is IPersonalAbility12 { IsAbility12Same: false };

    private static bool HasSecondAbility(PKM creature, IPersonalInfo older) =>
        HasTwoAbilities(older) && older.GetIndexOfAbility(creature.Ability) switch
        {
            0 => false,
            1 => true,
            // The older generation does not have the ability: the slot decides.
            _ => creature.AbilityNumber == 2,
        };

    private static Alphabet AlphabetOf(PKM creature) =>
        creature.Japanese ? Alphabet.Japanese : creature.Korean ? Alphabet.Korean : Alphabet.Western;

    private static int LanguageIn(int generation, int language) =>
        generation == 3 && language == (int)LanguageID.Korean ? (int)LanguageID.English : language;

    private static byte FormIn(PKM creature, Game game) => creature.Species switch
    {
        // The game decides these forms: from its version, an object or the place.
        (int)Species.Deoxys or (int)Species.Unown => creature.Form,
        _ when game.Knows(creature.Species, creature.Form) => creature.Form,
        (int)Species.Giratina or (int)Species.Shaymin or (int)Species.Rotom or (int)Species.Arceus => 0,
        (int)Species.Tornadus or (int)Species.Thundurus or (int)Species.Landorus or (int)Species.Kyurem or (int)Species.Keldeo => 0,
        _ => creature.Form,
    };

    private static ushort MoveIn(PKM copy, ushort move) => move <= copy.MaxMoveID ? move : (ushort)0;

    /// <summary>The number that an object of another creature has for this one, or 0 if its generation does not have it.</summary>
    private static int ItemIn(PKM creature, int item, PKM holder)
    {
        if (creature.Format == holder.Format)
            return item;
        var translated = creature.Format == 3
            ? ItemConverter.GetItemOld3((ushort)item)
            : ItemConverter.GetItemForFormat(item, holder.Context, creature.Context);
        return ItemRestrictions.IsHeldItemAllowed(translated, creature.Context) ? translated : 0;
    }

    /// <summary>
    /// The creature holds what the other state of it holds now, unless each had an object of its own: then both keep
    /// theirs. Returns the object that could not be carried.
    /// </summary>
    private static int CarryItem(PKM before, PKM after, PKM onto)
    {
        if (after.HeldItem == before.HeldItem)
            return 0;
        if (onto.HeldItem != ItemIn(onto, before.HeldItem, before))
            return after.HeldItem;
        onto.HeldItem = ItemIn(onto, after.HeldItem, after);
        return onto.HeldItem == 0 ? after.HeldItem : 0;
    }

    /// <summary>What was done to raise the number of uses of a move that both states know.</summary>
    private static void CarryBoosts(PKM before, PKM after, PKM onto)
    {
        var (then, now, boosts) = (Boosts(before), Boosts(after), Boosts(onto));
        for (var slot = 0; slot < boosts.Length; slot++)
        {
            var move = onto.GetMove(slot);
            var (old, current) = (Array.IndexOf(before.Moves, move), Array.IndexOf(after.Moves, move));
            if (move != 0 && old >= 0 && current >= 0 && now[current] > then[old])
                boosts[slot] = Math.Max(boosts[slot], now[current]);
        }
        SetBoosts(onto, boosts);
    }

    private static int[] Boosts(PKM creature) =>
        [creature.Move1_PPUps, creature.Move2_PPUps, creature.Move3_PPUps, creature.Move4_PPUps];

    private static void SetBoosts(PKM creature, int[] boosts) =>
        (creature.Move1_PPUps, creature.Move2_PPUps, creature.Move3_PPUps, creature.Move4_PPUps) =
            (boosts[0], boosts[1], boosts[2], boosts[3]);

    private static void CarryContests(PKM before, PKM after, PKM onto)
    {
        if (before is not IContestStats old || after is not IContestStats now || onto is not IContestStats target)
            return;
        if (now.ContestCool != old.ContestCool) target.ContestCool = now.ContestCool;
        if (now.ContestBeauty != old.ContestBeauty) target.ContestBeauty = now.ContestBeauty;
        if (now.ContestCute != old.ContestCute) target.ContestCute = now.ContestCute;
        if (now.ContestSmart != old.ContestSmart) target.ContestSmart = now.ContestSmart;
        if (now.ContestTough != old.ContestTough) target.ContestTough = now.ContestTough;
        if (now.ContestSheen != old.ContestSheen) target.ContestSheen = now.ContestSheen;
    }

    /// <summary>Gives a creature the name of another, or that of its species when it has none or cannot be written.</summary>
    private static void Name(PKM creature, PKM named)
    {
        creature.SetDefaultNickname();
        if (!named.IsNicknamed)
            return;
        var name = creature.Nickname;
        creature.IsNicknamed = true;
        creature.Nickname = named.Nickname;
        if (creature.Nickname == named.Nickname)
            return;
        creature.Nickname = name;
        creature.IsNicknamed = false;
    }

    /// <summary>Writes the name of a trainer, with a question mark for each character that the generation does not have.</summary>
    private static void NameTrainer(PKM creature, string name)
    {
        creature.OriginalTrainerName = name;
        if (creature.OriginalTrainerName == name)
            return;
        creature.OriginalTrainerName = string.Concat(name.Select(character =>
        {
            creature.OriginalTrainerName = character.ToString();
            return creature.OriginalTrainerName == character.ToString() ? character : '?';
        }));
    }

    /// <summary>Gives a creature that would know nothing the moves that it knows at its level.</summary>
    private static void Teach(PKM creature)
    {
        Span<ushort> moves = stackalloc ushort[4];
        GameData.GetLearnSource(creature.Format switch
        {
            1 => GameVersion.YW,
            2 => GameVersion.C,
            3 => GameVersion.E,
            4 => GameVersion.Pt,
            _ => GameVersion.B2W2,
        }).GetLearnset(creature.Species, creature.Form).SetEncounterMoves(creature.CurrentLevel, moves);
        creature.SetMoves(moves);
    }

    private static ushort[] MovesOf(PKM creature) => [.. creature.Moves.Where(move => move != 0)];
}
