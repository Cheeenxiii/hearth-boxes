using System.Buffers.Binary;
using System.Text;

namespace Hearth.Boxes.Family.Tests;

/// <summary>Games that hold nothing but pictures of three pixels, laid out as the real ones.</summary>
internal static class MadeUpGame
{
    private const int CreaturesInTables = 440, CreaturesInArchive = 494;

    public static byte[] Advance(ushort[] colours, ushort[] shinyColours)
    {
        const int sheets = 0x1000, palettes = 0x3000, shinyPalettes = 0x5000, sheet = 0x8000, palette = 0xA000, shiny = 0xA100;
        var game = new byte[0x100000];
        Encoding.ASCII.GetBytes("BPEE").CopyTo(game, 0xAC);
        Stored([0x10, 0, 0, 0, 2, .. new byte[(64 * 32) - 5]]).CopyTo(game, sheet);
        Stored(Palette(colours)).CopyTo(game, palette);
        Stored(Palette(shinyColours)).CopyTo(game, shiny);
        for (var index = 0; index < CreaturesInTables; index++)
        {
            Entry(sheets, sheet, 0x800 | (index << 16));
            Entry(palettes, palette, index);
            Entry(shinyPalettes, shiny, index + 500);

            void Entry(int table, int address, int mark)
            {
                Word(game, table + (8 * index), 0x08000000 + address);
                Word(game, table + (8 * index) + 4, mark);
            }
        }
        return game;
    }

    public static byte[] DualScreen(string code, string archive, bool isBackwards, ushort[] colours, ushort[] shinyColours)
    {
        byte[] sheet = Sheet(isBackwards), plain = Colours(colours), shiny = Colours(shinyColours);
        // Every other creature only has the picture of a female.
        var creatures = Enumerable.Range(0, CreaturesInArchive).SelectMany(number =>
            new[] { [], [], number % 2 == 0 ? sheet : [], number % 2 == 0 ? [] : sheet, plain, shiny });
        // Each sheet and each palette holds its place.
        var forms = Enumerable.Range(0, 248).Select(index => index < 154 ? Sheet(isBackwards: false, mark: index) : Colours([(ushort)index]));
        return Card(code, [(archive, Archive([.. creatures])), ("poketool/pokegra/pl_otherpoke.narc", Archive([.. forms]))]);
    }

    /// <summary>The colours of each creature and each form are its place, but the letters of Unown have those of the first.</summary>
    public static byte[] LaterDualScreen(string code, int forms)
    {
        const int creatures = 649, others = 3, letters = 27, unown = 201, female = 29, unchanged = creatures + others + 1 + letters;
        var pieces = new byte[96 * 96 / 2];
        // One pixel of each piece: the first, those of other squares, and the last.
        (pieces[0], pieces[(4096 + 256) / 2], pieces[(6144 + 512) / 2], pieces[^1]) = (0x01, 0x02, 0x30, 0x40);
        var sheet = Stored(Section("RAHC", 0x18, 20, pieces), mark: 0x11);
        var files = Enumerable.Range(0, creatures + 1 + others + forms).SelectMany(index =>
        {
            var place = index is > creatures + others and <= creatures + others + letters ? unown : index;
            byte[] male = index is female or unchanged ? [] : sheet, femaleOnly = index == female ? sheet : [];
            return new[] { male, femaleOnly }.Concat(Enumerable.Repeat(Array.Empty<byte>(), 16))
                .Append(Colours([(ushort)place])).Append(Colours([(ushort)(place + 1000)]));
        });
        return Card(code, [("a/0/0/4", Archive([.. files]))]);
    }

    /// <summary>What the console decompresses, without anything that repeats.</summary>
    private static byte[] Stored(byte[] content, byte mark = 0x10) =>
    [
        mark, (byte)content.Length, (byte)(content.Length >> 8), 0,
        .. content.Chunk(8).SelectMany(eight => (byte[])[0, .. eight]),
    ];

    private static byte[] Palette(ushort[] colours)
    {
        var palette = new byte[32];
        for (var index = 0; index < colours.Length; index++)
            BinaryPrimitives.WriteUInt16LittleEndian(palette.AsSpan(2 + (2 * index)), colours[index]);
        return palette;
    }

    /// <param name="mark">What the first two pixels of the third line hold.</param>
    private static byte[] Sheet(bool isBackwards, int mark = 0)
    {
        const int width = 160, words = width * 80 / 4;
        var content = new ushort[words];
        content[1] = 0x0010;
        content[width / 4] = 0x0002;
        content[2 * width / 4] = (ushort)mark;
        // The first word, or the last one, is empty: once ciphered it is the key.
        uint key = 0x1234;
        var order = Enumerable.Range(0, words);
        foreach (var index in isBackwards ? order.Reverse() : order)
        {
            content[index] ^= (ushort)key;
            key = (key * 0x41C64E6D) + 0x6073;
        }
        return Section("RAHC", 0x18, 20, [.. content.SelectMany(BitConverter.GetBytes)]);
    }

    private static byte[] Colours(ushort[] colours) => Section("TTLP", 0x10, 12, Palette(colours));

    private static byte[] Section(string name, int headerLength, int offsetAt, byte[] content)
    {
        var header = new byte[headerLength];
        Word(header, offsetAt, headerLength);
        return [.. new byte[16], .. Encoding.ASCII.GetBytes(name), .. new byte[4], .. header, .. content];
    }

    private static byte[] Archive(byte[][] files)
    {
        var places = new byte[12 + (8 * files.Length)];
        Word(places, 4, places.Length);
        Word(places, 8, files.Length);
        var at = 0;
        for (var index = 0; index < files.Length; index++)
        {
            Word(places, 12 + (8 * index), at);
            at += files[index].Length;
            Word(places, 16 + (8 * index), at);
        }
        var names = new byte[8];
        Word(names, 4, names.Length);
        return [.. "NARC"u8, .. new byte[12], .. places, .. names, .. new byte[8], .. files.SelectMany(file => file)];
    }

    private static byte[] Card(string code, (string Path, byte[] Content)[] files)
    {
        // Each folder: its names, whose folders have a number from the root on.
        List<SortedDictionary<string, int?>> folders = [[]];
        var ordered = new List<(int Folder, string Name, byte[] Content)>();
        foreach (var (path, content) in files)
        {
            var folder = 0;
            var names = path.Split('/');
            foreach (var name in names[..^1])
            {
                if (!folders[folder].TryGetValue(name, out var next))
                {
                    folders.Add([]);
                    next = folders[folder][name] = folders.Count - 1;
                }
                folder = next!.Value;
            }
            folders[folder][names[^1]] = null;
            ordered.Add((folder, names[^1], content));
        }
        ordered = [.. ordered.OrderBy(file => file.Folder).ThenBy(file => file.Name)];

        const int namesAt = 0x200;
        var headers = new byte[8 * folders.Count];
        var list = new List<byte>();
        for (var folder = 0; folder < folders.Count; folder++)
        {
            Word(headers, 8 * folder, headers.Length + list.Count);
            Word(headers, (8 * folder) + 4, ordered.TakeWhile(file => file.Folder < folder).Count());
            foreach (var (name, number) in folders[folder])
            {
                list.Add((byte)(name.Length | (number is null ? 0 : 0x80)));
                list.AddRange(Encoding.ASCII.GetBytes(name));
                if (number is { } value)
                    list.AddRange(BitConverter.GetBytes((ushort)(0xF000 + value)));
            }
            list.Add(0);
        }
        var placesAt = namesAt + headers.Length + list.Count;
        var places = new byte[8 * ordered.Count];
        var at = placesAt + places.Length;
        for (var index = 0; index < ordered.Count; index++)
        {
            Word(places, 8 * index, at);
            at += ordered[index].Content.Length;
            Word(places, (8 * index) + 4, at);
        }
        var card = new byte[namesAt];
        Encoding.ASCII.GetBytes(code).CopyTo(card, 0x0C);
        Word(card, 0x40, namesAt);
        Word(card, 0x48, placesAt);
        return [.. card, .. headers, .. list, .. places, .. ordered.SelectMany(file => file.Content)];
    }

    private static void Word(byte[] bytes, int at, int value) => BinaryPrimitives.WriteInt32LittleEndian(bytes.AsSpan(at), value);
}
