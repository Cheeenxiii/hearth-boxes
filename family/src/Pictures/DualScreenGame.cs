using System.Buffers.Binary;
using System.Text;
using PKHeX.Core;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>The games of generation 4, and what those of generation 5 share with them.</summary>
internal static class DualScreenGame
{
    private const int Side = 80;

    /// <summary>A sheet has the creature twice, side by side, for its movement.</summary>
    private const int SheetWidth = 2 * Side, SheetWords = SheetWidth * Side / 4;

    /// <summary>For each creature: its back and its front, female then male, and its colours.</summary>
    private const int FilesEach = 6, FemaleFront = 2, MaleFront = 3, Colours = 4, ShinyColours = 5;

    /// <summary>The pictures, or null when this is not one of these games.</summary>
    public static IEnumerable<Portrait>? Read(byte[] game)
    {
        if (game.Length < 0x200)
            return null;
        return Encoding.ASCII.GetString(game, 0x0C, 3) switch
        {
            "ADA" or "APA" => Portraits(game, "poketool/pokegra/pokegra.narc", isBackwards: true),
            "CPU" => Portraits(game, "poketool/pokegra/pl_pokegra.narc").Concat(CreaturesWithForms.ReadPlatinum(game)),
            "IPK" or "IPG" => Portraits(game, "a/0/0/4"),
            "IRB" or "IRA" => LaterDualScreenGame.ReadFirst(game),
            "IRE" or "IRD" => LaterDualScreenGame.ReadSecond(game),
            _ => null,
        };
    }

    /// <summary>The picture that a sheet and its colours make.</summary>
    public static Picture Picture(ReadOnlyMemory<byte> sheetFile, ReadOnlyMemory<byte> coloursFile, bool isBackwards = false)
    {
        var sheet = sheetFile.Span;
        var words = new ushort[SheetWords];
        var at = Content(sheet, "RAHC"u8, 20);
        for (var index = 0; index < words.Length; index++)
            words[index] = BinaryPrimitives.ReadUInt16LittleEndian(sheet[(at + (2 * index))..]);
        Decipher(words, isBackwards);
        var pixels = new byte[Side * Side];
        for (var pixel = 0; pixel < pixels.Length; pixel++)
        {
            var (x, y) = (pixel % Side, pixel / Side);
            pixels[pixel] = (byte)(words[((y * SheetWidth) + x) / 4] >> (x % 4 * 4) & 15);
        }
        return new Picture(Side, Side, pixels, Palette(coloursFile));
    }

    /// <summary>The sixteen colours that a file holds.</summary>
    public static ushort[] Palette(ReadOnlyMemory<byte> file)
    {
        var at = Content(file.Span, "TTLP"u8, 12);
        return [.. Enumerable.Range(0, 16).Select(index => BinaryPrimitives.ReadUInt16LittleEndian(file.Span[(at + (2 * index))..]))];
    }

    private static IEnumerable<Portrait> Portraits(byte[] game, string archive, bool isBackwards = false)
    {
        var files = Archive.Open(CardFiles.Read(game, archive));
        for (var number = 1; number <= (int)Species.Arceus; number++)
        {
            if (CreaturesWithForms.Has(number))
                continue;
            var of = files.AsSpan(number * FilesEach, FilesEach);
            // A creature that is always female only has that one.
            var sheet = of[MaleFront].Length > 0 ? of[MaleFront] : of[FemaleFront];
            var (plain, shiny) = (Picture(sheet, of[Colours], isBackwards), Picture(sheet, of[ShinyColours], isBackwards));
            yield return new Portrait(number, 0, Shiny: false, plain);
            yield return new Portrait(number, 0, Shiny: true, shiny);
        }
    }

    /// <summary>
    /// The sheets are ciphered with a series of numbers that begins with the first word, or the last one in the first
    /// games: it is the colour of an empty corner, so nothing is lost.
    /// </summary>
    private static void Decipher(ushort[] words, bool isBackwards)
    {
        if (isBackwards)
            Array.Reverse(words);
        uint key = words[0];
        for (var index = 0; index < words.Length; index++)
        {
            words[index] ^= (ushort)key;
            key = (key * 0x41C64E6D) + 0x6073;
        }
        if (isBackwards)
            Array.Reverse(words);
    }

    /// <summary>Where the content of a section starts. Its header says it, from the end of its name and length.</summary>
    public static int Content(ReadOnlySpan<byte> file, ReadOnlySpan<byte> section, int offsetAt)
    {
        var at = file.IndexOf(section);
        if (at < 0)
            throw new RequestException("a picture is not laid out as expected");
        return at + 8 + BinaryPrimitives.ReadInt32LittleEndian(file[(at + 8 + offsetAt)..]);
    }
}
