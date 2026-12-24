using PKHeX.Core;

namespace Hearth.Boxes.Family;

internal static class Describe
{
    private static readonly string[] Languages = ["en", "fr", "de", "es", "it", "ja", "ko"];

    // The order in which the games show them, and that in which PKHeX.Core counts them: speed comes fourth.
    public static readonly int[] StatOrder = [0, 1, 2, 4, 5, 3];
    private static readonly string[] TypeNames =
    [
        "normal", "fighting", "flying", "poison", "ground", "rock", "bug", "ghost", "steel",
        "fire", "water", "grass", "electric", "psychic", "ice", "dragon", "dark",
    ];

    public static Description Of(PKM creature, string language)
    {
        var names = GameInfo.GetStrings(Languages.Contains(language) ? language : "en");
        var (first, second) = Types(creature);
        var moves = creature.Moves.Where(move => move != 0).ToArray();
        return new Description(
            Identity(creature),
            creature.Species,
            creature.Form,
            names.Species[creature.Species],
            creature is { IsNicknamed: true, IsEgg: false } ? creature.Nickname : null,
            creature.CurrentLevel,
            first == second ? [TypeNames[first]] : [TypeNames[first], TypeNames[second]],
            creature.Format == 1 ? null : creature.Gender switch { 0 => "male", 1 => "female", _ => null },
            creature.Format <= 2 ? null : Name(names.Natures, (int)creature.Nature),
            creature.Format <= 2 ? null : Name(names.Ability, creature.Ability),
            creature.HeldItem == 0 ? null : Name(names.GetItemStrings(creature.Context), creature.HeldItem),
            creature.IsShiny,
            creature.IsEgg,
            Origin(creature),
            Met(creature, names),
            creature.OriginalTrainerName,
            [.. moves.Select(move => Name(names.Move, move))],
            [.. moves.Select(move => TypeNames[MoveInfo.GetType(move, creature.Context)])],
            Stats(creature),
            [.. StatOrder.Select(creature.GetIV)],
            creature.MaxIV,
            // Fewer in Japanese than what there is room for.
            Math.Min(creature.MaxStringLengthNickname, Legal.GetMaxLengthNickname(creature.Format, (LanguageID)creature.Language)),
            [.. StatOrder.Select(creature.GetEV)],
            Checkup.Of(creature),
            Evolution(creature, names));
    }

    /// <summary>Every move of the generation of a creature.</summary>
    public static MoveEntry[] MovesFor(PKM creature, string language)
    {
        var names = GameInfo.GetStrings(Languages.Contains(language) ? language : "en");
        return
        [
            // Struggle is what a creature does when it has no move left.
            .. Enumerable.Range(1, creature.MaxMoveID).Where(move => move != (int)Move.Struggle).Select(move =>
                new MoveEntry(move, Name(names.Move, move), TypeNames[MoveInfo.GetType((ushort)move, creature.Context)])),
        ];
    }

    private static Evolution? Evolution(PKM creature, GameStrings names) => TradeEvolution.Of(creature) is { } evolution
        ? new Evolution(
            names.Species[evolution.Species],
            evolution.Species,
            evolution.Form,
            evolution.UsedItem == 0 ? null : Name(names.GetItemStrings(creature.Context), evolution.UsedItem))
        : null;

    /// <summary>The game that a creature comes from. The first two generations do not write it.</summary>
    private static string? Origin(PKM creature) => creature.Format <= 2 ? null : creature.Version switch
    {
        GameVersion.CXD => "colosseum-xd",
        var version => Game.Of(version)?.Id,
    };

    /// <summary>Red, Blue and Yellow do not write it, and among the games of generation 2 only Crystal does.</summary>
    private static Meeting? Met(PKM creature, GameStrings names)
    {
        if (creature.IsEgg || creature.MetLocation == 0)
            return null;
        var place = names.GetLocationName(false, creature.MetLocation, creature.Format, creature.Generation, creature.Version);
        return place.Length == 0 ? null : new Meeting(place, creature.MetLevel);
    }

    /// <summary>Glitches and cheating devices leave numbers that name nothing.</summary>
    private static string Name(IReadOnlyList<string> names, int number) => number < names.Count ? names[number] : "???";

    /// <summary>
    /// What no game ever changes on a creature, so that it is known when it comes back. Two creatures of generations 1
    /// and 2 can share it, since these games give no number to each, and so do two that a glitch made from one.
    /// </summary>
    private static string Identity(PKM creature)
    {
        var genes = string.Join('.', StatOrder.Select(creature.GetIV));
        return creature.Format <= 2
            // The first of its line, among those of generation 2: an evolution does not change it.
            ? $"{creature.TID16}-{creature.OriginalTrainerName}-{EvolutionTree.Evolves2.GetBaseSpeciesForm(creature.Species, 0).Species}-{genes}"
            // The trainer of an egg is the player who hatches it, and the number is enough. What generation 5 no longer
            // reads from the number is told as well.
            // A Shedinja is what is left of the creature that became a Ninjask, down to its number.
            : $"{creature.PID:x8}-{genes}{(creature is PK5 modern ? $"-{(int)modern.Nature}-{modern.HiddenAbility}" : "")}{(creature.Species == (int)Species.Shedinja ? "-shedinja" : "")}";
    }

    private static int[] Stats(PKM creature)
    {
        Span<ushort> stats = stackalloc ushort[6];
        creature.LoadStats(creature.PersonalInfo, stats);
        var all = stats.ToArray();
        return [.. StatOrder.Select(stat => (int)all[stat])];
    }

    private static (int First, int Second) Types(PKM creature)
    {
        var info = creature.PersonalInfo;
        return creature.Format <= 2 ? (Modern(info.Type1), Modern(info.Type2)) : (info.Type1, info.Type2);
    }

    /// <summary>The first two generations number the types otherwise.</summary>
    private static int Modern(byte type) => (int)((MoveType)type).GetMoveTypeGeneration(2);
}
