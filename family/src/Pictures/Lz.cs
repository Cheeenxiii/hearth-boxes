namespace Hearth.Boxes.Family.Pictures;

/// <summary>The compression that the console itself undoes.</summary>
internal static class Lz
{
    /// <summary>The later one repeats longer runs. Only the games of generation 5 have it.</summary>
    private const byte Mark = 0x10, LaterMark = 0x11;

    public static byte[] Decompress(byte[] from, int at)
    {
        var isLater = from[at] == LaterMark;
        if (!isLater && from[at] != Mark)
            throw new RequestException("a picture is not compressed as expected");
        var bytes = new byte[from[at + 1] | (from[at + 2] << 8) | (from[at + 3] << 16)];
        at += 4;
        for (var written = 0; written < bytes.Length;)
        {
            var kinds = from[at++];
            for (var bit = 7; bit >= 0 && written < bytes.Length; bit--)
            {
                if ((kinds >> bit & 1) == 0)
                {
                    bytes[written++] = from[at++];
                    continue;
                }
                // The length and, on twelve bits, how far back the run starts.
                var length = (from[at] >> 4) + (isLater ? 1 : 3);
                if (isLater && length == 1)
                    length = ((from[at++] & 15) << 4 | from[at] >> 4) + 0x11;
                else if (isLater && length == 2)
                    length = ((from[at++] & 15) << 12 | from[at++] << 4 | from[at] >> 4) + 0x111;
                var back = ((from[at] & 15) << 8 | from[at + 1]) + 1;
                at += 2;
                for (; length > 0 && written < bytes.Length; length--, written++)
                    bytes[written] = bytes[written - back];
            }
        }
        return bytes;
    }
}
