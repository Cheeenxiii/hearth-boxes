using PKHeX.Core;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>The games of generation 2.</summary>
internal static class ColourGame
{
    private const string Crystal = "PM_CRYSTAL", Gold = "POKEMON_GLD", Silver = "POKEMON_SLV";

    private const int Creatures = (int)Species.Celebi, Letters = 26;

    /// <summary>For each creature, the bank and the address of its front, then of its back.</summary>
    private const int EntryLength = 6;

    private const int TraitsLength = 32, SizeAt = 17;

    /// <summary>The number and the stats of the first creature.</summary>
    private static readonly byte[] FirstTraits = [1, 45, 49, 49, 45, 65, 65];

    /// <summary>Two colours, then two for the shiny one.</summary>
    private const int ColoursLength = 8;

    private const ushort White = 0x7FFF, Black = 0;

    /// <summary>The pictures, or null when this is not one of these games.</summary>
    public static IEnumerable<Portrait>? Read(byte[] game)
    {
        if (!Cartridge.HasTitle(game, Crystal, Gold, Silver))
            return null;
        var traits = Cartridge.Find(game, Creatures * TraitsLength, at => game.AsSpan(at).StartsWith(FirstTraits));
        // Unown has no picture among the creatures: its letters have a table of their own, at the start of a later bank.
        var fronts = Cartridge.Find(game, Creatures * EntryLength, at =>
            Enumerable.Range(1, Creatures).All(number => number == (int)Species.Unown || IsEntry(game, at + ((number - 1) * EntryLength))));
        var letters = Cartridge.Find(game, Letters * EntryLength, step: Cartridge.BankLength, isIt: at =>
            at > fronts && Enumerable.Range(0, Letters).All(letter => IsEntry(game, at + (letter * EntryLength))));
        return Portraits(game, traits, fronts, letters, Colours(game));
    }

    private static IEnumerable<Portrait> Portraits(byte[] game, int traits, int fronts, int letters, int colours)
    {
        for (var number = 1; number <= Creatures; number++)
        {
            var isUnown = number == (int)Species.Unown;
            for (var form = 0; form < (isUnown ? Letters : 1); form++)
            {
                var entry = isUnown ? letters + (form * EntryLength) : fronts + ((number - 1) * EntryLength);
                var sheet = ColourLz.Decompress(game, Cartridge.Place(Bank(game, game[entry]), Cartridge.Half(game, entry + 1)));
                var size = game[traits + ((number - 1) * TraitsLength) + SizeAt] & 15;
                foreach (var isShiny in new[] { false, true })
                {
                    var own = colours + (number * ColoursLength) + (isShiny ? 4 : 0);
                    var picture = FourColours.Picture(sheet, size, size, [White, Cartridge.Half(game, own), Cartridge.Half(game, own + 2), Black]);
                    yield return new Portrait(number, form, isShiny, picture);
                }
            }
        }
    }

    /// <summary>The back is not read, but tells a table of pictures from anything else.</summary>
    private static bool IsEntry(byte[] game, int at) =>
        Cartridge.IsAddress(Cartridge.Half(game, at + 1)) && Cartridge.IsAddress(Cartridge.Half(game, at + 4))
        && Cartridge.Place(Bank(game, game[at]) + 1, 0) <= game.Length;

    /// <summary>The tables were not kept up to date when the pictures moved: the games correct them as they read.</summary>
    private static int Bank(byte[] game, byte bank)
    {
        if (Cartridge.HasTitle(game, Crystal))
            return bank + 0x36;
        return bank switch
        {
            0x13 => 0x1F,
            0x14 => 0x20,
            0x1F => 0x2E,
            _ => bank,
        };
    }

    /// <summary>
    /// The colours are in a table with a place for each number that a byte can hold. Those without a creature are filled
    /// with colours that are the same for a shiny one: the first and those after the last creature. Few creatures are like this.
    /// </summary>
    private static int Colours(byte[] game)
    {
        const int places = 256, fewCreatures = 10;
        return Cartridge.Find(game, places * ColoursLength, at =>
        {
            return IsFiller(0) && Enumerable.Range(Creatures + 1, places - Creatures - 1).All(IsFiller)
                && Enumerable.Range(1, Creatures).Count(IsFiller) < fewCreatures
                && Enumerable.Range(0, places * ColoursLength / 2).All(colour => Cartridge.Half(game, at + (2 * colour)) <= White);

            bool IsFiller(int number)
            {
                var colours = game.AsSpan(at + (number * ColoursLength), ColoursLength);
                return colours[..4].SequenceEqual(colours[4..]);
            }
        });
    }
}
