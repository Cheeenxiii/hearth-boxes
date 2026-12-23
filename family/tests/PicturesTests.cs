using System.Buffers.Binary;
using System.IO.Compression;
using System.Text;
using Hearth.Boxes.Family.Pictures;
using Xunit;

namespace Hearth.Boxes.Family.Tests;

public sealed class PicturesTests : IDisposable
{
    private const int Red = 0x001F, White = 0x7FFF;

    private readonly string folder = Directory.CreateTempSubdirectory().FullName;

    public void Dispose() => Directory.Delete(folder, recursive: true);

    [Fact]
    public void AGameOfGeneration3GivesItsPictures()
    {
        var count = Extract(MadeUpGame.Advance([Red, White], [White, Red]));

        // 386 creatures and the 27 other letters of Unown, each in both colours.
        Assert.Equal(2 * (386 + 27), count);
        AssertDrawn("25-0.png", [0, 1], [2, 0]);
        Assert.Equal([0xFF, 0, 0, 0xFF, 0xFF, 0xFF], Colours("25-0.png")[3..9]);
        Assert.Equal([0xFF, 0xFF, 0xFF, 0xFF, 0, 0], Colours("201-27-shiny.png")[3..9]);
    }

    [Theory]
    [InlineData("CPU", "poketool/pokegra/pl_pokegra.narc", false)]
    [InlineData("ADA", "poketool/pokegra/pokegra.narc", true)]
    [InlineData("IPK", "a/0/0/4", false)]
    public void AGameOfGeneration4GivesItsPictures(string code, string archive, bool isBackwards)
    {
        Extract(MadeUpGame.DualScreen(code, archive, isBackwards, [Red, White], [White, Red]));

        AssertDrawn("25-0.png", [0, 0, 0, 0, 0, 1], [2, 0, 0, 0, 0, 0]);
        Assert.Equal([0xFF, 0, 0, 0xFF, 0xFF, 0xFF], Colours("493-0.png")[3..9]);
        Assert.Equal([0xFF, 0xFF, 0xFF, 0xFF, 0, 0], Colours("493-0-shiny.png")[3..9]);
        Assert.Equal(code == "CPU", File.Exists(Path.Combine(folder, "479-5.png")));
    }

    [Fact]
    public void AnotherFileIsRefused()
    {
        Assert.Throws<RequestException>(() => Extract(new byte[0x200000]));
        Assert.Throws<RequestException>(() => Extract([1, 2, 3]));
        Assert.Empty(Directory.GetFiles(folder, "*.png"));
    }

    private int Extract(byte[] game)
    {
        var path = Path.Combine(folder, "game");
        File.WriteAllBytes(path, game);
        return Gallery.Extract(path, folder);
    }

    /// <summary>The picture has these lines and nothing around them, and each pixel is a square of four by four.</summary>
    private void AssertDrawn(string name, params byte[][] lines)
    {
        var (width, pixels) = Read(name);
        Assert.Equal(4 * lines[0].Length, width);
        Assert.Equal(lines.SelectMany(line => Enumerable.Repeat(line.SelectMany(pixel => Enumerable.Repeat(pixel, 4)), 4).SelectMany(row => row)), pixels);
    }

    private (int Width, byte[] Pixels) Read(string name)
    {
        var width = BinaryPrimitives.ReadInt32BigEndian(Section(name, "IHDR"));
        using var lines = new ZLibStream(new MemoryStream(Section(name, "IDAT")), CompressionMode.Decompress);
        using var content = new MemoryStream();
        lines.CopyTo(content);
        return (width, [.. content.ToArray().Where((_, at) => at % (width + 1) != 0)]);
    }

    private byte[] Colours(string name) => Section(name, "PLTE");

    private byte[] Section(string name, string section)
    {
        var png = File.ReadAllBytes(Path.Combine(folder, name));
        var at = png.AsSpan().IndexOf(Encoding.ASCII.GetBytes(section));
        var length = BinaryPrimitives.ReadInt32BigEndian(png.AsSpan(at - 4));
        return png[(at + 4)..(at + 4 + length)];
    }
}
