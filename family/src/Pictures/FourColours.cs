namespace Hearth.Boxes.Family.Pictures;

/// <summary>The pictures of the first two generations: four colours, drawn on a white page.</summary>
internal static class FourColours
{
    private const byte Backdrop = 0, White = 1;

    /// <param name="sheet">Squares of 8 pixels, one column of them after the other, each line of which is two bytes.</param>
    /// <param name="columns">How many squares wide the picture is.</param>
    /// <param name="rows">How many squares high it is.</param>
    /// <param name="colours">From the lightest to the darkest.</param>
    public static Picture Picture(ReadOnlySpan<byte> sheet, int columns, int rows, ushort[] colours)
    {
        const int square = 8, bytesPerLine = 2;
        var (width, height) = (columns * square, rows * square);
        if (sheet.Length < width * height / 4)
            throw new RequestException("a picture is smaller than the game says");
        var pixels = new byte[width * height];
        for (var at = 0; at < pixels.Length; at++)
        {
            var (x, y) = (at % width, at / width);
            var line = ((x / square * height) + y) * bytesPerLine;
            var bit = 7 - (x % square);
            pixels[at] = (byte)(White + (sheet[line] >> bit & 1) + ((sheet[line + 1] >> bit & 1) << 1));
        }
        ClearAround(pixels, width);
        return new Picture(width, height, pixels, [0, .. colours]);
    }

    /// <summary>The white that touches the edge is the page; what the creature encloses is its own.</summary>
    private static void ClearAround(byte[] pixels, int width)
    {
        var next = new Stack<int>(Enumerable.Range(0, pixels.Length)
            .Where(at => at < width || at >= pixels.Length - width || at % width == 0 || at % width == width - 1));
        while (next.TryPop(out var at))
        {
            if (pixels[at] != White)
                continue;
            pixels[at] = Backdrop;
            if (at % width > 0)
                next.Push(at - 1);
            if (at % width < width - 1)
                next.Push(at + 1);
            if (at >= width)
                next.Push(at - width);
            if (at < pixels.Length - width)
                next.Push(at + width);
        }
    }
}
