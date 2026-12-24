namespace Hearth.Boxes.Family.Pictures;

/// <summary>The compression of the games of generation 1, bit by bit from the highest.</summary>
internal sealed class FirstCompression
{
    private readonly byte[] from;
    private int at;

    private FirstCompression(byte[] from, int at) => (this.from, this.at) = (from, at * 8);

    /// <summary>The squares of the picture, one column of them after the other, and how many there are each way.</summary>
    public static (byte[] Sheet, int Columns, int Rows) Decompress(byte[] from, int at)
    {
        var bits = new FirstCompression(from, at);
        var (columns, rows) = (bits.Number(4), bits.Number(4));
        // One layer has the lower bit of each colour and the other the higher one. Either may come first.
        var isLowerFirst = bits.Next() == 0;
        var first = bits.Layer(columns, rows);
        var isMixed = bits.Next() == 1;
        var isSecondWhole = isMixed && bits.Next() == 0;
        var second = bits.Layer(columns, rows);

        Undo(first, rows);
        if (!isSecondWhole)
            Undo(second, rows);
        if (isMixed)
        {
            for (var index = 0; index < second.Length; index++)
                second[index] ^= first[index];
        }
        var (lower, higher) = isLowerFirst ? (first, second) : (second, first);
        return ([.. lower.Zip(higher).SelectMany(line => new[] { line.First, line.Second })], columns, rows);
    }

    /// <summary>
    /// The lines of one layer, a byte each, one column of squares after the other. The pixels come in pairs, down strips
    /// that are two pixels wide, and the empty pairs are only counted.
    /// </summary>
    private byte[] Layer(int columns, int rows)
    {
        const int pairsPerLine = 4;
        var height = rows * 8;
        var lines = new byte[columns * height];
        var pairs = lines.Length * pairsPerLine;
        var isEmpty = Next() == 0;
        for (var pair = 0; pair < pairs; isEmpty = !isEmpty)
        {
            if (isEmpty)
            {
                pair += EmptyPairs();
                continue;
            }
            for (var content = Number(2); content != 0; content = pair < pairs ? Number(2) : 0)
            {
                var (strip, y) = (pair / height, pair % height);
                lines[(strip / pairsPerLine * height) + y] |= (byte)(content << (6 - (strip % pairsPerLine * 2)));
                pair++;
            }
        }
        return lines;
    }

    /// <summary>As many ones as the count has digits after its first, then those digits, from one.</summary>
    private int EmptyPairs()
    {
        var digits = 1;
        while (Next() == 1)
            digits++;
        return (1 << digits) - 1 + Number(digits);
    }

    /// <summary>Along each line of the picture, a bit only says whether the pixel differs from the one before it.</summary>
    private static void Undo(byte[] layer, int rows)
    {
        var height = rows * 8;
        for (var y = 0; y < height; y++)
        {
            var pixel = 0;
            for (var line = y; line < layer.Length; line += height)
            {
                var changes = layer[line];
                layer[line] = 0;
                for (var bit = 7; bit >= 0; bit--)
                {
                    pixel ^= changes >> bit & 1;
                    layer[line] |= (byte)(pixel << bit);
                }
            }
        }
    }

    private int Number(int digits)
    {
        var number = 0;
        for (; digits > 0; digits--)
            number = (number << 1) | Next();
        return number;
    }

    private int Next()
    {
        var bit = from[at / 8] >> (7 - (at % 8)) & 1;
        at++;
        return bit;
    }
}
