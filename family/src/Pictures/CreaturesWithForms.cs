using PKHeX.Core;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>
/// The creatures of generation 4 that have several forms. Their games keep them in an archive of their own, whose layout
/// is only known for Platinum, and leave outdated pictures of them among the others.
/// </summary>
internal static class CreaturesWithForms
{
    /// <summary>Where the forms of a creature are in the archive: the first one, and from one to the next.</summary>
    private sealed record Series(Species Species, int Forms, int Sheet, int SheetStep, int Colours, int ColoursStep, int Shiny);

    private static readonly Series[] All =
    [
        new(Species.Deoxys, 4, 1, 2, 154, 0, 1),
        new(Species.Unown, 28, 9, 2, 156, 0, 1),
        new(Species.Castform, 4, 68, 1, 158, 1, 4),
        new(Species.Burmy, 3, 73, 2, 166, 2, 1),
        new(Species.Wormadam, 3, 79, 2, 172, 2, 1),
        new(Species.Shellos, 2, 86, 1, 178, 2, 1),
        new(Species.Gastrodon, 2, 90, 1, 182, 2, 1),
        new(Species.Cherrim, 2, 94, 1, 186, 1, 2),
        new(Species.Arceus, 18, 97, 2, 190, 2, 1),
        new(Species.Shaymin, 2, 135, 2, 228, 2, 1),
        new(Species.Rotom, 6, 139, 2, 232, 2, 1),
        new(Species.Giratina, 2, 151, 2, 244, 2, 1),
    ];

    public static bool Has(int number) => All.Any(series => (int)series.Species == number);

    public static IEnumerable<Portrait> ReadPlatinum(byte[] game)
    {
        var files = Archive.Open(CardFiles.Read(game, "poketool/pokegra/pl_otherpoke.narc"));
        foreach (var series in All)
        {
            for (var form = 0; form < series.Forms; form++)
            {
                var sheet = files[series.Sheet + (form * series.SheetStep)];
                var colours = series.Colours + (form * series.ColoursStep);
                yield return new Portrait((int)series.Species, form, Shiny: false, DualScreenGame.Picture(sheet, files[colours]));
                yield return new Portrait((int)series.Species, form, Shiny: true, DualScreenGame.Picture(sheet, files[colours + series.Shiny]));
            }
        }
    }
}
