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
        Assert.Equal([0xFF, 0, 0, 0xFF, 0xFF, 0xFF], Colours("491-0.png")[3..9]);
        Assert.Equal([0xFF, 0xFF, 0xFF, 0xFF, 0, 0], Colours("491-0-shiny.png")[3..9]);
    }

    [Theory]
    [InlineData("201-27", 63, 156, 157)]
    [InlineData("351-3", 71, 161, 165)]
    [InlineData("386-0", 1, 154, 155)]
    [InlineData("413-2", 83, 176, 177)]
    [InlineData("421-0", 94, 186, 188)]
    [InlineData("421-1", 95, 187, 189)]
    [InlineData("479-5", 149, 242, 243)]
    [InlineData("493-17", 131, 224, 225)]
    public void PlatinumKeepsTheFormsApart(string name, int sheet, int colours, int shiny)
    {
        Extract(MadeUpGame.DualScreen("CPU", "poketool/pokegra/pl_pokegra.narc", isBackwards: false, [Red], [White]));

        var (width, pixels) = Read($"{name}.png");
        Assert.Equal(sheet, pixels[2 * 4 * width] | (pixels[(2 * 4 * width) + 4] << 4));
        Assert.Equal(Levels(colours), Colours($"{name}.png")[3..6]);
        Assert.Equal(Levels(shiny), Colours($"{name}-shiny.png")[3..6]);
    }

    [Fact]
    public void AFormThatIsNotKnownHasNoPicture()
    {
        Extract(MadeUpGame.DualScreen("ADA", "poketool/pokegra/pokegra.narc", isBackwards: true, [Red], [White]));

        Assert.True(File.Exists(Path.Combine(folder, "420-0.png")));
        Assert.False(File.Exists(Path.Combine(folder, "421-0.png")));
    }

    [Fact]
    public void ADamagedGameLeavesNothing()
    {
        var game = MadeUpGame.Advance([Red], [White]);
        // The last creature has nothing that the console can decompress.
        game.AsSpan(0x1000 + (8 * 439), 4).Clear();
        game[0x1000 + (8 * 439) + 3] = 0x08;

        Assert.Throws<RequestException>(() => Extract(game));
        Assert.Empty(Directory.GetFiles(folder, "*.png"));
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

    /// <summary>The three bytes of a colour of the console.</summary>
    private static byte[] Levels(int colour) => [.. new[] { colour, colour >> 5, colour >> 10 }.Select(level => (byte)((level & 31) * 255 / 31))];

    private byte[] Colours(string name) => Section(name, "PLTE");

    private byte[] Section(string name, string section)
    {
        var png = File.ReadAllBytes(Path.Combine(folder, name));
        var at = png.AsSpan().IndexOf(Encoding.ASCII.GetBytes(section));
        var length = BinaryPrimitives.ReadInt32BigEndian(png.AsSpan(at - 4));
        return png[(at + 4)..(at + 4 + length)];
    }
}
