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
    Trainer,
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
        CheckIdentifier.Level or CheckIdentifier.Evolution or CheckIdentifier.EVs or CheckIdentifier.Form => Point.Level,
        CheckIdentifier.Ability => Point.Ability,
        CheckIdentifier.IVs or CheckIdentifier.PID or CheckIdentifier.EC or CheckIdentifier.Shiny
            or CheckIdentifier.Gender or CheckIdentifier.Nature => Point.Genes,
        CheckIdentifier.Trainer or CheckIdentifier.Nickname or CheckIdentifier.Language
            or CheckIdentifier.TrashBytes or CheckIdentifier.Handler => Point.Trainer,
        _ => Point.Encounter,
    };
}
