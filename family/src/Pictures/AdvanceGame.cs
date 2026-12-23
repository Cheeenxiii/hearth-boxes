using System.Buffers.Binary;
using System.Text;
using PKHeX.Core;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>The games of generation 3.</summary>
internal static class AdvanceGame
{
    private const int Side = 64, Address = 0x08000000;

    /// <summary>What a sheet of pixels takes once decompressed, which the tables repeat for each creature.</summary>
    private const int SheetLength = Side * Side / 2;

    /// <summary>The tables of palettes number the shiny ones from here.</summary>
    private const int ShinyTag = 500;

    /// <summary>The other letters of Unown come after all the creatures and the egg.</summary>
    private const int FirstLetter = 413, Letters = 28;

    private static readonly string[] Codes = ["AXV", "AXP", "BPR", "BPG", "BPE"];

    /// <summary>The pictures, or null when this is not one of these games.</summary>
    public static IEnumerable<Portrait>? Read(byte[] game)
    {
        if (game.Length < 0x100000 || !Codes.Contains(Encoding.ASCII.GetString(game, 0xAC, 3)))
            return null;
        var sheets = Table(game, (entry, index) => Half(game, entry + 4) == SheetLength && Half(game, entry + 6) == index);
        var palettes = Table(game, (entry, index) => Word(game, entry + 4) == index);
        var shinyPalettes = Table(game, (entry, index) => Word(game, entry + 4) == index + ShinyTag);
        return Portraits(game, sheets, palettes, shinyPalettes);
    }

    private static IEnumerable<Portrait> Portraits(byte[] game, int sheets, int palettes, int shinyPalettes)
    {
        for (ushort index = 1; index < FirstLetter + Letters - 1; index++)
        {
            var isLetter = index >= FirstLetter;
            var number = isLetter ? (ushort)Species.Unown : SpeciesConverter.GetNational3(index);
            if (number == 0)
                continue;
            var form = isLetter ? index - FirstLetter + 1 : 0;
            var pixels = Pixels(Lz.Decompress(game, Pointer(game, sheets + (8 * index))));
            // Every letter has the colours of the first one.
            var coloured = isLetter ? SpeciesConverter.GetInternal3(number) : index;
            yield return new Portrait(number, form, Shiny: false, new Picture(Side, Side, pixels, Palette(game, palettes, coloured)));
            yield return new Portrait(number, form, Shiny: true, new Picture(Side, Side, pixels, Palette(game, shinyPalettes, coloured)));
        }
    }

    /// <summary>
    /// Finds a table by what it looks like, since each language of each game has it elsewhere: an address in the game,
    /// then a mark that counts the entries. The pictures seen from the front come before those from the back.
    /// </summary>
    private static int Table(byte[] game, Func<int, int, bool> isMarked)
    {
        for (var at = 0; at + (8 * FirstLetter) <= game.Length; at += 4)
        {
            if (Enumerable.Range(0, FirstLetter - 1).All(index =>
                isMarked(at + (8 * index), index) && (uint)Pointer(game, at + (8 * index)) < game.Length))
                return at;
        }
        throw new RequestException("the pictures are not where these games keep them");
    }

    private static ushort[] Palette(byte[] game, int table, int index)
    {
        var bytes = Lz.Decompress(game, Pointer(game, table + (8 * index)));
        return [.. Enumerable.Range(0, 16).Select(colour => Half(bytes, 2 * colour))];
    }

    /// <summary>The sheet is made of squares of 8 pixels, one after the other.</summary>
    private static byte[] Pixels(byte[] sheet)
    {
        var pixels = new byte[Side * Side];
        for (var at = 0; at < pixels.Length; at++)
        {
            var (x, y) = (at % Side, at / Side);
            var square = (y / 8 * (Side / 8)) + (x / 8);
            var pair = sheet[(square * 32) + (y % 8 * 4) + (x % 8 / 2)];
            pixels[at] = (byte)(x % 2 == 0 ? pair & 15 : pair >> 4);
        }
        return pixels;
    }

    private static int Pointer(byte[] game, int at) => Word(game, at) - Address;

    private static int Word(byte[] bytes, int at) => BinaryPrimitives.ReadInt32LittleEndian(bytes.AsSpan(at));

    private static ushort Half(byte[] bytes, int at) => BinaryPrimitives.ReadUInt16LittleEndian(bytes.AsSpan(at));
}
