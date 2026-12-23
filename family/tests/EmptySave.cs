using System.Buffers.Binary;
using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

/// <summary>
/// Saves with nothing in them but the marks that tell the games apart, built here so that no save of a real game is
/// ever needed.
/// </summary>
internal static class EmptySave
{
    public static byte[] Of(string game)
    {
        var bytes = game switch
        {
            "red-blue" => Cartridge(0x2F2C, 0x30C0),
            "red-blue in Japanese" => Cartridge(0x2ED5, 0x302D),
            "yellow" => Yellow(),
            "gold-silver" => Cartridge(0x288A, 0x2D6C, boxes: 14, perBank: 7, boxLength: 0x450),
            "crystal" => Cartridge(0x2865, 0x2D10, boxes: 14, perBank: 7, boxLength: 0x450),
            "ruby-sapphire" => Flash(version: 0, extra: 0),
            "emerald" => Flash(version: 0x1234, extra: 1),
            "firered-leafgreen" => Flash(version: 1, extra: 0),
            "diamond-pearl" => Blocks(0xC100, 0xC100, 0x121E0),
            "platinum" => Blocks(0xCF2C, 0xCF2C, 0x121E4),
            "heartgold-soulsilver" => Blocks(0xF628, 0xF700, 0x12310, (byte)GameVersion.HG),
            "black-white" => BlankSaveFile.Get(GameVersion.B, "").Write().ToArray(),
            "black-2-white-2" => BlankSaveFile.Get(GameVersion.B2, "").Write().ToArray(),
            _ => throw new ArgumentOutOfRangeException(nameof(game), game, null),
        };
        // The marks are in place: PKHeX.Core works out the checksums.
        Assert.True(SaveUtil.TryGetSaveFile(bytes, out var save), game);
        return save.Write().ToArray();
    }

    /// <summary>Generation 1 only lays its boxes out when the player first changes box: a new save has none.</summary>
    private static byte[] Cartridge(int party, int current, int boxes = 0, int perBank = 1, int boxLength = 0)
    {
        var bytes = new byte[0x8000];
        bytes[party + 1] = 0xFF;
        bytes[current + 1] = 0xFF;
        for (var box = 0; box < boxes; box++)
            bytes[0x4000 + (box / perBank * 0x2000) + (box % perBank * boxLength) + 1] = 0xFF;
        return bytes;
    }

    private static byte[] Yellow()
    {
        const int starter = 0x29C3, pikachu = 0x54;
        var bytes = Cartridge(0x2F2C, 0x30C0);
        bytes[starter] = pikachu;
        return bytes;
    }

    private static byte[] Flash(uint version, byte extra)
    {
        var bytes = new byte[0x20000];
        for (var sector = 0; sector < 28; sector++)
        {
            var at = bytes.AsSpan(sector * 0x1000, 0x1000);
            BinaryPrimitives.WriteUInt16LittleEndian(at[0xFF4..], (ushort)(sector % 14));
            BinaryPrimitives.WriteUInt32LittleEndian(at[0xFF8..], 0x08012025);
            BinaryPrimitives.WriteUInt32LittleEndian(at[0xFFC..], (uint)(1 + (sector / 14)));
            if (sector % 14 != 0)
                continue;
            BinaryPrimitives.WriteUInt32LittleEndian(at[0xAC..], version);
            at[0x900] = extra;
        }
        return bytes;
    }

    private static byte[] Blocks(int general, int storageStart, int storage, byte version = 0)
    {
        var bytes = new byte[0x80000];
        Array.Fill(bytes, (byte)0xFF);
        foreach (var partition in (int[])[0, 0x40000])
        {
            Block(bytes.AsSpan(partition, general));
            bytes[partition + 0x80] = version;
            Block(bytes.AsSpan(partition + storageStart, storage));
        }
        return bytes;
    }

    private static void Block(Span<byte> block)
    {
        block.Clear();
        BinaryPrimitives.WriteInt32LittleEndian(block[^0x0C..], block.Length);
        BinaryPrimitives.WriteUInt32LittleEndian(block[^0x08..], 0x20060623);
    }
}
