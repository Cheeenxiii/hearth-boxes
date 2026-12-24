using PKHeX.Core;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>The games of generation 1. They have no shiny creature.</summary>
internal static class FirstGame
{
    private const int Creatures = (int)Species.Mew;

    /// <summary>What the games know of a creature starts with its number and its stats, and says where its front is.</summary>
    private const int TraitsLength = 28, FrontAt = 11;

    private static readonly byte[] FirstTraits = [1, 45, 49, 49, 45, 65], LastTraits = [Creatures, 100, 100, 100, 100, 100];

    /// <summary>
    /// The colours that creatures share, four each, among all those of the game. The lightest and the darkest are the same
    /// for all of them.
    /// </summary>
    private const int FirstColours = 0x10, Green = 0x16, LastColours = 0x19, ColoursLength = 8;

    /// <summary>The pictures, or null when this is not one of these games.</summary>
    public static IEnumerable<Portrait>? Read(byte[] game)
    {
        if (!Cartridge.HasTitle(game, "POKEMON RED", "POKEMON GREEN", "POKEMON BLUE", "POKEMON YEL"))
            return null;
        // The first games keep the last creature apart from the others.
        var traits = Cartridge.Find(game, Creatures * TraitsLength, at => game.AsSpan(at).StartsWith(FirstTraits));
        var lastTraits = Cartridge.Find(game, TraitsLength, at => game.AsSpan(at).StartsWith(LastTraits));
        // One place for each number, from that of no creature.
        var chosen = Cartridge.Find(game, Creatures + 1, at =>
            game[at] == FirstColours && game[at + 1] == Green && game[at + Creatures] == FirstColours
            && game.AsSpan(at, Creatures + 1).IndexOfAnyExceptInRange((byte)FirstColours, (byte)LastColours) < 0
            && game.AsSpan(at, Creatures + 1).ToArray().Distinct().Count() == LastColours - FirstColours + 1);
        var colours = Cartridge.Find(game, (LastColours + 1) * ColoursLength, at => AreColours(game, at));
        return Portraits(game, number => number == Creatures ? lastTraits : traits + ((number - 1) * TraitsLength), PictureBanks.Of(game), chosen, colours);
    }

    private static IEnumerable<Portrait> Portraits(byte[] game, Func<int, int> traits, PictureBanks banks, int chosen, int colours)
    {
        for (ushort number = 1; number <= Creatures; number++)
        {
            var bank = banks.For(SpeciesConverter.GetInternal1(number));
            var (sheet, columns, rows) = FirstCompression.Decompress(game, Cartridge.Place(bank, Cartridge.Half(game, traits(number) + FrontAt)));
            var own = colours + (game[chosen + number] * ColoursLength);
            ushort[] shades = [.. Enumerable.Range(0, 4).Select(shade => Cartridge.Half(game, own + (2 * shade)))];
            yield return new Portrait(number, 0, Shiny: false, FourColours.Picture(sheet, columns, rows, shades));
        }
    }

    private static bool AreColours(byte[] game, int at)
    {
        var (lightest, darkest) = (Shade(0, 0), Shade(0, 3));
        var all = Enumerable.Range(FirstColours, LastColours - FirstColours + 1).ToArray();
        return lightest != darkest
            && all.All(index => Shade(index, 0) == lightest && Shade(index, 3) == darkest)
            && all.Select(index => (Shade(index, 1), Shade(index, 2))).Distinct().Count() == all.Length
            && all.All(index => (Shade(index, 0) | Shade(index, 1) | Shade(index, 2) | Shade(index, 3)) < 0x8000);

        ushort Shade(int index, int shade) => Cartridge.Half(game, at + (index * ColoursLength) + (2 * shade));
    }
}
