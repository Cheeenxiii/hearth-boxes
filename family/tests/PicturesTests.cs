using System.Buffers.Binary;
using System.Globalization;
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

    [Theory]
    [InlineData("IRB", "25-0", 25)]
    [InlineData("IRB", "29-0", 29)]
    [InlineData("IRB", "201-27", 201)]
    [InlineData("IRB", "386-1", 683)]
    [InlineData("IRB", "648-1", 708)]
    [InlineData("IRE", "646-2", 712)]
    public void AGameOfGeneration5GivesItsPictures(string code, string name, int colours)
    {
        Extract(MadeUpGame.LaterDualScreen(code, forms: 66));

        var (width, pixels) = Read($"{name}.png");
        Assert.Equal(4 * 96, width);
        Assert.Equal([1, 2, 3, 4], new[] { (0, 0), (64, 8), (1, 72), (95, 95) }.Select(at => pixels[(4 * at.Item2 * width) + (4 * at.Item1)]));
        Assert.Equal(4 * 16, pixels.Count(pixel => pixel != 0));
        Assert.Equal(Levels(colours), Colours($"{name}.png")[3..6]);
        Assert.Equal(Levels(colours + 1000), Colours($"{name}-shiny.png")[3..6]);
    }

    [Fact]
    public void AFormWithoutAPictureOfItsOwnHasNone()
    {
        Extract(MadeUpGame.LaterDualScreen("IRB", forms: 57));

        // The first other form of Castform has an empty file, those of Arceus have no place, and the archive ends before the
        // last ones of Genesect.
        Assert.False(File.Exists(Path.Combine(folder, "351-1.png")));
        Assert.True(File.Exists(Path.Combine(folder, "351-2.png")));
        Assert.False(File.Exists(Path.Combine(folder, "493-1.png")));
        Assert.True(File.Exists(Path.Combine(folder, "649-1.png")));
        Assert.False(File.Exists(Path.Combine(folder, "649-2.png")));
    }

    [Theory]
    [InlineData(false)]
    [InlineData(true)]
    public void AGameOfGeneration1GivesItsPictures(bool isLater)
    {
        var count = Extract(MadeUpCartridge.First(isLater));

        // Their pictures are in several banks, compressed in each way that the games have.
        Assert.Equal(151, count);
        foreach (var number in Enumerable.Range(1, 151))
        {
            AssertDrawn($"{number}-0.png", MadeUpCartridge.Drawn);
            var colours = MadeUpCartridge.SharedColours(number);
            Assert.Equal([.. Levels(0x7FFF), .. Levels(colours), .. Levels(colours + 100), .. Levels(0x0C63)], Colours($"{number}-0.png")[3..]);
        }
    }

    [Theory]
    [InlineData("PM_CRYSTAL", 0x01, 0x37)]
    [InlineData("POKEMON_GLD", 0x13, 0x1F)]
    [InlineData("POKEMON_GLD", 0x14, 0x20)]
    [InlineData("POKEMON_SLV", 0x1F, 0x2E)]
    [InlineData("POKEMON_SLV", 0x15, 0x15)]
    public void AGameOfGeneration2GivesItsPictures(string title, byte written, int bank)
    {
        var count = Extract(MadeUpCartridge.Colour(title, written, bank));

        Assert.Equal(2 * (251 + 25), count);
        foreach (var name in new[] { "1-0", "201-0", "201-25", "251-0" })
        {
            var number = int.Parse(name.Split('-')[0], CultureInfo.InvariantCulture);
            AssertDrawn($"{name}.png", MadeUpCartridge.Drawn);
            Assert.Equal([.. Levels(0x7FFF), .. Levels(number), .. Levels(number + 300), .. Levels(0)], Colours($"{name}.png")[3..]);
            Assert.Equal([.. Levels(number + 600), .. Levels(number + 900)], Colours($"{name}-shiny.png")[6..12]);
        }
    }

    [Fact]
    public void TheCompressionOfGeneration2IsUndone()
    {
        byte[] compressed =
        [
            0x02, 1, 2, 3, // As they are.
            0x21, 9, // One, twice.
            0x42, 7, 8, // Two in turn, three times.
            0x61, // Nothing, twice.
            0x81, 0x00, 0x01, // Again from the second.
            0x81, 0x80 | 11, // Again from twelve back.
            0xA0, 0x00, 0x00, // The first in a mirror.
            0xC1, 0x00, 0x02, // From the third, backwards.
            0xE4, 0x20, 5, // One, thirty-three times.
            0xFF,
        ];

        Assert.Equal([1, 2, 3, 9, 9, 7, 8, 7, 0, 0, 2, 3, 1, 2, 0x80, 3, 2, .. Enumerable.Repeat((byte)5, 33)], ColourLz.Decompress(compressed, 0));
    }

    [Fact]
    public void TheCompressionOfGeneration5RepeatsLongerRuns()
    {
        byte[] compressed =
        [
            0x11, 0x2D, 0x01, 0,
            0b0010_1010, 1, 2, // Then each run repeats two bytes, and another follows it.
            0x20, 0x01, 3, // Three.
            0x00, 0x10, 0x01, 4, // Eighteen.
            0x10, 0x00, 0x20, 0x01, 5, // Two hundred and seventy-five.
        ];

        byte[] expected = [1, 2, 1, 2, 1, 3, .. Runs(1, 3, 18), 4, .. Runs(3, 4, 275), 5];
        Assert.Equal(expected, Lz.Decompress(compressed, 0));

        static IEnumerable<byte> Runs(byte one, byte other, int length) => Enumerable.Range(0, length).Select(at => at % 2 == 0 ? one : other);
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
