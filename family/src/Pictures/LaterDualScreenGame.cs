using PKHeX.Core;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>The games of generation 5.</summary>
internal static class LaterDualScreenGame
{
    private const int Creatures = (int)Species.Genesect;

    /// <summary>For each creature and each form: its front, male then female, the pieces that move, its back in the same way, and its colours.</summary>
    private const int FilesEach = 20, MaleFront = 0, FemaleFront = 1, Colours = 18, ShinyColours = 19;

    /// <summary>
    /// The front is cut into pieces that the console puts side by side, each of which is made of squares of 8 pixels.
    /// </summary>
    private static readonly (int Left, int Top, int Width, int Height)[] Pieces =
        [(0, 0, 64, 64), (64, 0, 32, 64), (0, 64, 64, 32), (64, 64, 32, 32)];

    private const int Side = 96;

    public static IEnumerable<Portrait> ReadFirst(byte[] game) =>
        Portraits(game, number => (PersonalTable.BW[number].FormSprite, PersonalTable.BW[number].FormCount));

    public static IEnumerable<Portrait> ReadSecond(byte[] game) =>
        Portraits(game, number => (PersonalTable.B2W2[number].FormSprite, PersonalTable.B2W2[number].FormCount));

    /// <param name="forms">Where the pictures of the forms of a creature are among those of all forms, and how many forms it has.</param>
    private static IEnumerable<Portrait> Portraits(byte[] game, Func<int, (int First, int Count)> forms)
    {
        var files = Archive.Open(CardFiles.Read(game, "a/0/0/4"));
        for (ushort number = 1; number <= Creatures; number++)
        {
            foreach (var portrait in Both(files, number, number, 0))
                yield return portrait;
        }
        if (FirstForm(files) is not { } firstForm)
            yield break;
        for (ushort number = 1; number <= Creatures; number++)
        {
            var (first, count) = forms(number);
            // Those of Unown are the first. For another creature, this means that its forms have none of their own.
            if (first == 0 && number != (int)Species.Unown)
                continue;
            for (var form = 1; form < count; form++)
            {
                foreach (var portrait in Both(files, firstForm + first + form - 1, number, form))
                    yield return portrait;
            }
        }
    }

    /// <summary>
    /// The pictures of the forms come after those of the creatures and of a few things that are not creatures. They start
    /// with the letters of Unown, which all have its colours.
    /// </summary>
    private static int? FirstForm(ReadOnlyMemory<byte>[] files)
    {
        const int letters = 27;
        var colours = files[((int)Species.Unown * FilesEach) + Colours].Span;
        for (var at = Creatures + 1; (at + letters) * FilesEach <= files.Length; at++)
        {
            var isIt = true;
            for (var letter = 0; isIt && letter < letters; letter++)
                isIt = files[((at + letter) * FilesEach) + Colours].Span.SequenceEqual(colours);
            if (isIt)
                return at;
        }
        return null;
    }

    private static IEnumerable<Portrait> Both(ReadOnlyMemory<byte>[] files, int index, int number, int form)
    {
        // Some forms only change what the creature does.
        if ((index + 1) * FilesEach > files.Length)
            yield break;
        var of = files.AsMemory(index * FilesEach, FilesEach);
        var front = of.Span[MaleFront].Length > 0 ? of.Span[MaleFront] : of.Span[FemaleFront];
        if (front.Length == 0)
            yield break;
        var pixels = Pixels(front);
        yield return new Portrait(number, form, Shiny: false, new Picture(Side, Side, pixels, DualScreenGame.Palette(of.Span[Colours])));
        yield return new Portrait(number, form, Shiny: true, new Picture(Side, Side, pixels, DualScreenGame.Palette(of.Span[ShinyColours])));
    }

    private static byte[] Pixels(ReadOnlyMemory<byte> front)
    {
        var sheet = Lz.Decompress(front.ToArray(), 0);
        var at = DualScreenGame.Content(sheet, "RAHC"u8, 20) * 2;
        var pixels = new byte[Side * Side];
        foreach (var (left, top, width, height) in Pieces)
        {
            for (var pixel = 0; pixel < width * height; pixel++, at++)
            {
                var (square, x, y) = (pixel / 64, pixel % 8, pixel / 8 % 8);
                var column = left + (square % (width / 8) * 8) + x;
                var line = top + (square / (width / 8) * 8) + y;
                pixels[(line * Side) + column] = (byte)(sheet[at / 2] >> (at % 2 * 4) & 15);
            }
        }
        return pixels;
    }
}
