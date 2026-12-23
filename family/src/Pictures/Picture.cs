using System.Buffers.Binary;
using System.IO.Compression;
using System.Text;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>A picture of 16 colours, the first of which is transparent.</summary>
/// <param name="Pixels">The colour of each pixel, line by line.</param>
/// <param name="Palette">Five bits each for red, green and blue, from the lowest.</param>
internal sealed record Picture(int Width, int Height, byte[] Pixels, ushort[] Palette)
{
    private static readonly byte[] Signature = [0x89, (byte)'P', (byte)'N', (byte)'G', 0x0D, 0x0A, 0x1A, 0x0A];

    /// <summary>The same without the empty lines and columns around it.</summary>
    public Picture Trimmed()
    {
        var drawn = Enumerable.Range(0, Pixels.Length).Where(at => Pixels[at] != 0).ToArray();
        if (drawn.Length == 0)
            return this;
        var (left, right) = (drawn.Min(at => at % Width), drawn.Max(at => at % Width));
        var (top, bottom) = (drawn[0] / Width, drawn[^1] / Width);
        var (width, height) = (right - left + 1, bottom - top + 1);
        return Drawn(width, height, (x, y) => Pixels[((top + y) * Width) + left + x]);
    }

    /// <summary>Each pixel becomes a square, so that a screen can show it at any size without a blur.</summary>
    public Picture Enlarged(int times) => Drawn(Width * times, Height * times, (x, y) => Pixels[(y / times * Width) + (x / times)]);

    private Picture Drawn(int width, int height, Func<int, int, byte> pixel) => this with
    {
        Width = width,
        Height = height,
        Pixels = [.. Enumerable.Range(0, width * height).Select(at => pixel(at % width, at / width))],
    };

    public byte[] ToPng()
    {
        var header = new byte[13];
        BinaryPrimitives.WriteInt32BigEndian(header, Width);
        BinaryPrimitives.WriteInt32BigEndian(header.AsSpan(4), Height);
        const byte bitsPerPixel = 8, indexed = 3;
        (header[8], header[9]) = (bitsPerPixel, indexed);

        using var png = new MemoryStream();
        png.Write(Signature);
        Chunk(png, "IHDR", header);
        Chunk(png, "PLTE", [.. Palette.SelectMany(colour => new[] { Level(colour), Level(colour >> 5), Level(colour >> 10) })]);
        Chunk(png, "tRNS", [0]);
        Chunk(png, "IDAT", Lines());
        Chunk(png, "IEND", []);
        return png.ToArray();
    }

    /// <summary>Five bits spread over eight, so that the brightest is white.</summary>
    private static byte Level(int colour) => (byte)((colour & 31) * 255 / 31);

    private byte[] Lines()
    {
        using var compressed = new MemoryStream();
        using (var lines = new ZLibStream(compressed, CompressionLevel.Optimal))
        {
            for (var y = 0; y < Height; y++)
            {
                const byte unfiltered = 0;
                lines.WriteByte(unfiltered);
                lines.Write(Pixels, y * Width, Width);
            }
        }
        return compressed.ToArray();
    }

    private static void Chunk(Stream png, string name, byte[] content)
    {
        Span<byte> number = stackalloc byte[4];
        BinaryPrimitives.WriteInt32BigEndian(number, content.Length);
        png.Write(number);
        byte[] named = [.. Encoding.ASCII.GetBytes(name), .. content];
        png.Write(named);
        BinaryPrimitives.WriteUInt32BigEndian(number, Crc(named));
        png.Write(number);
    }

    private static uint Crc(byte[] bytes)
    {
        var crc = uint.MaxValue;
        foreach (var one in bytes)
        {
            crc ^= one;
            for (var bit = 0; bit < 8; bit++)
                crc = (crc >> 1) ^ ((crc & 1) * 0xEDB88320);
        }
        return ~crc;
    }
}
