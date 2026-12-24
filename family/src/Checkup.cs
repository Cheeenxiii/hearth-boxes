using System.Runtime.CompilerServices;
using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>What is looked at to tell whether a real game could have made a creature.</summary>
internal enum Point
{
    Encounter,
    Level,
    Moves,
    Ability,
    Genes,
    Training,
    Trainer,

    /// <summary>What it holds and wears, its ball and its form.</summary>
    Belongings,
}

internal enum Verdict
{
    Possible,
    Impossible,

    /// <summary>It says that it was given at an event, which nothing here can confirm.</summary>
    Unsure,
}

internal sealed record Checkup(Verdict Verdict, Point[] Wrong)
{
    // PKHeX.Core also refuses what the online services do in a name, such as many digits. The games write it.
    // It checks a creature by itself when it looks for its first name, so this is said before anything else runs.
    [ModuleInitializer]
    internal static void AcceptWhatTheGamesWrite() => ParseSettings.Settings.WordFilter.CheckWordFilter = false;

    public static bool IsPossible(PKM creature) => new LegalityAnalysis(creature).Valid;

    public static Checkup Of(PKM creature)
    {
        var analysis = new LegalityAnalysis(creature);
        if (analysis.Valid)
            return new Checkup(Verdict.Possible, []);
        Point[] wrong =
        [
            .. analysis.Results.Where(result => !result.Valid).Select(result => PointOf(result.Identifier))
                .Concat(analysis.Info.Moves.Any(move => !move.Valid) ? [Point.Moves] : [])
                .DefaultIfEmpty(Point.Encounter)
                .Distinct()
                .Order(),
        ];
        return new Checkup(creature.FatefulEncounter ? Verdict.Unsure : Verdict.Impossible, wrong);
    }

    private static Point PointOf(CheckIdentifier identifier) => identifier switch
    {
        CheckIdentifier.CurrentMove or CheckIdentifier.RelearnMove => Point.Moves,
        CheckIdentifier.Level or CheckIdentifier.Evolution => Point.Level,
        CheckIdentifier.EVs => Point.Training,
        CheckIdentifier.Ability => Point.Ability,
        CheckIdentifier.IVs or CheckIdentifier.PID or CheckIdentifier.EC or CheckIdentifier.Shiny
            or CheckIdentifier.Gender or CheckIdentifier.Nature => Point.Genes,
        CheckIdentifier.Trainer or CheckIdentifier.Nickname or CheckIdentifier.Language
            or CheckIdentifier.TrashBytes or CheckIdentifier.Handler => Point.Trainer,
        CheckIdentifier.HeldItem or CheckIdentifier.Ball or CheckIdentifier.Ribbon or CheckIdentifier.RibbonMark
            or CheckIdentifier.Marking or CheckIdentifier.Form => Point.Belongings,
        _ => Point.Encounter,
    };
}
