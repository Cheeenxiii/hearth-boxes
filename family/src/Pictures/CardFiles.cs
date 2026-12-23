using System.Buffers.Binary;
using System.Text;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>The files of a game card, by their path.</summary>
internal static class CardFiles
{
    private const int NamesAt = 0x40, PlacesAt = 0x48, Root = 0xF000;

    public static byte[] Read(byte[] game, string path)
    {
        var names = Word(game, NamesAt);
        var folder = Root;
        foreach (var name in path.Split('/'))
        {
            folder = Find(game, names, folder, name)
                ?? throw new RequestException($"the game does not have the file {path}");
        }
        var place = Word(game, PlacesAt) + (8 * folder);
        return game[Word(game, place)..Word(game, place + 4)];
    }

    /// <summary>The number of a file or of a folder within a folder.</summary>
    private static int? Find(byte[] game, int names, int folder, string name)
    {
        var header = names + (8 * (folder - Root));
        var at = names + Word(game, header);
        int file = BinaryPrimitives.ReadUInt16LittleEndian(game.AsSpan(header + 4));
        while (game[at] != 0)
        {
            var (length, isFolder) = (game[at] & 0x7F, game[at] >= 0x80);
            var isIt = Encoding.ASCII.GetString(game, at + 1, length) == name;
            at += 1 + length;
            if (isIt)
                return isFolder ? BinaryPrimitives.ReadUInt16LittleEndian(game.AsSpan(at)) : file;
            if (isFolder)
                at += 2;
            else
                file++;
        }
        return null;
    }

    private static int Word(byte[] bytes, int at) => BinaryPrimitives.ReadInt32LittleEndian(bytes.AsSpan(at));
}

/// <summary>A file of a game that holds others, by their number.</summary>
internal static class Archive
{
    private const int HeaderLength = 16;

    public static ReadOnlyMemory<byte>[] Open(byte[] archive)
    {
        if (!archive.AsSpan().StartsWith("NARC"u8))
            throw new RequestException("a file of the game is not an archive");
        var names = HeaderLength + Word(archive, HeaderLength + 4);
        var contents = names + Word(archive, names + 4) + 8;
        return
        [
            .. Enumerable.Range(0, Word(archive, HeaderLength + 8)).Select(index =>
            {
                var place = HeaderLength + 12 + (8 * index);
                return new ReadOnlyMemory<byte>(archive)[(contents + Word(archive, place))..(contents + Word(archive, place + 4))];
            }),
        ];
    }

    private static int Word(byte[] bytes, int at) => BinaryPrimitives.ReadInt32LittleEndian(bytes.AsSpan(at));
}
