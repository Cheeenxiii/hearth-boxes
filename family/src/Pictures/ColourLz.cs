namespace Hearth.Boxes.Family.Pictures;

/// <summary>The compression of the games of generation 2.</summary>
internal static class ColourLz
{
    private const byte End = 0xFF;

    private enum Kind
    {
        Literal,
        OneByte,
        TwoBytes,
        Zeros,
        Again,
        Mirrored,
        Backwards,
        Longer,
    }

    public static byte[] Decompress(byte[] from, int at)
    {
        var bytes = new List<byte>();
        while (from[at] != End)
        {
            var head = from[at++];
            var (kind, length) = ((Kind)(head >> 5), (head & 31) + 1);
            if (kind == Kind.Longer)
                (kind, length) = ((Kind)(head >> 2 & 7), ((head & 3) << 8 | from[at++]) + 1);
            switch (kind)
            {
                case Kind.Literal:
                    bytes.AddRange(from.AsSpan(at, length));
                    at += length;
                    break;
                case Kind.OneByte:
                case Kind.TwoBytes:
                    var each = kind == Kind.OneByte ? 1 : 2;
                    for (var index = 0; index < length; index++)
                        bytes.Add(from[at + (index % each)]);
                    at += each;
                    break;
                case Kind.Zeros:
                    bytes.AddRange(new byte[length]);
                    break;
                case Kind.Again:
                case Kind.Mirrored:
                case Kind.Backwards:
                    // From the end when the first bit is set, or else from the start.
                    var start = (from[at] & 0x80) != 0 ? bytes.Count - (from[at++] & 0x7F) - 1 : from[at++] << 8 | from[at++];
                    for (var index = 0; index < length; index++)
                        bytes.Add(kind switch
                        {
                            Kind.Again => bytes[start + index],
                            Kind.Mirrored => Mirror(bytes[start + index]),
                            _ => bytes[start - index],
                        });
                    break;
                default:
                    throw new RequestException("a picture is not compressed as expected");
            }
        }
        return [.. bytes];
    }

    private static byte Mirror(byte line)
    {
        var mirrored = 0;
        for (var bit = 0; bit < 8; bit++)
            mirrored |= (line >> bit & 1) << (7 - bit);
        return (byte)mirrored;
    }
}
