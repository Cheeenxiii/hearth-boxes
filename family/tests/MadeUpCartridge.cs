using System.Buffers.Binary;
using System.Text;
using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

/// <summary>Games of the first two generations that hold nothing but one small picture, laid out as the real ones.</summary>
internal static class MadeUpCartridge
{
    private const int BankLength = 0x4000;

    private const int Width = 18, Height = 10;

    /// <summary>What the picture becomes: its white is not the page, which is cleared.</summary>
    public static byte[][] Drawn { get; } =
        [.. Enumerable.Range(0, Height).Select(y => Enumerable.Range(0, Width).Select(x => (byte)(Shade(x, y) + 1)).ToArray())];

    /// <summary>The colours that a creature of the first games has, among those for creatures.</summary>
    public static int SharedColours(int number) => number == 151 ? 0 : (number + 5) % 10;

    /// <param name="isLater">The last of these games keeps the last creature with the others.</param>
    public static byte[] First(bool isLater)
    {
        const int choices = 0x1000, last = 0x2000, chosen = 0x2800, colours = 0x3000, traits = 0x3400;
        (byte Jump, byte Number, byte Bank)[] banks =
            [(0x28, 0xB6, 3), (0x38, 0x1F, 4), (0x38, 0x4A, 5), (0x38, 0x74, 6), (0x38, 0x99, 7)];
        if (!isLater)
            banks = [(0x28, 0x15, 2), .. banks];
        const byte otherwise = 8;

        var game = Titled(isLater ? "POKEMON YELLOW" : "POKEMON RED", 9 * BankLength);
        for (var step = 0; step < banks.Length; step++)
        {
            var (jump, number, bank) = banks[step];
            byte[] instructions = [0xFE, number, 0x3E, bank, jump, (byte)(((banks.Length - step - 1) * 7) + 2), 0x78];
            instructions.CopyTo(game, choices + (7 * step));
        }
        byte[] end = [0x3E, otherwise];
        end.CopyTo(game, choices + (7 * banks.Length) - 1);

        for (var bank = 2; bank <= otherwise; bank++)
            Compressed(way: bank % 3, isHigherFirst: bank % 2 == 0).CopyTo(game, Place(bank, Address(bank)));
        for (ushort number = 1; number <= 151; number++)
        {
            var own = SpeciesConverter.GetInternal1(number);
            var bank = banks.Where(it => it.Jump == 0x28 ? own == it.Number : own < it.Number).Select(it => it.Bank).FirstOrDefault(otherwise);
            var at = number == 151 && !isLater ? last : traits + (28 * (number - 1));
            game[at] = (byte)number;
            Half(game, at + 11, Address(bank));
            game[chosen + number] = (byte)(0x10 + SharedColours(number));
        }
        game[chosen] = 0x10;
        ((byte[])[45, 49, 49, 45, 65]).CopyTo(game, traits + 1);
        ((byte[])[100, 100, 100, 100, 100]).CopyTo(game, (isLater ? traits + (28 * 150) : last) + 1);
        for (var index = 0; index <= 0x19; index++)
        {
            var isShared = index >= 0x10;
            ushort[] own = [0x7FFF, (ushort)(isShared ? index - 0x10 : 0), (ushort)(isShared ? index - 0x10 + 100 : 0), 0x0C63];
            for (var shade = 0; shade < own.Length; shade++)
                Half(game, colours + (8 * index) + (2 * shade), own[shade]);
        }
        return game;

        static int Address(int bank) => BankLength + (0x100 * bank);
    }

    /// <param name="written">The bank that the tables say, which the game takes for another.</param>
    public static byte[] Colour(string title, byte written, int bank)
    {
        const int colours = 0x2000, traits = BankLength, fronts = 2 * BankLength, letters = 3 * BankLength, address = 0x4100, wideAddress = 0x4800;
        var game = Titled(title, 0x38 * BankLength);
        Stored(Sheet(3)).CopyTo(game, Place(bank, address));
        Stored(Sheet(4)).CopyTo(game, Place(bank, wideAddress));
        for (var number = 0; number < 256; number++)
        {
            var isCreature = number is > 0 and <= 251;
            for (var colour = 0; colour < 4; colour++)
                Half(game, colours + (8 * number) + (2 * colour), isCreature ? number + (300 * colour) : 1);
            if (!isCreature)
                continue;
            var own = traits + (32 * (number - 1));
            game[own] = (byte)number;
            var isWide = number == 251;
            game[own + 17] = isWide ? (byte)0x44 : (byte)0x33;
            Entry(fronts, number - 1, isWide ? wideAddress : address, isEmpty: number == 201);
        }
        ((byte[])[45, 49, 49, 45, 65, 65]).CopyTo(game, traits + 1);
        for (var letter = 0; letter < 26; letter++)
            Entry(letters, letter, address, isEmpty: false);
        return game;

        static byte[] Stored(byte[] sheet) => [.. sheet.Chunk(32).SelectMany(part => (byte[])[(byte)(part.Length - 1), .. part]), 0xFF];

        void Entry(int table, int index, int place, bool isEmpty)
        {
            for (var side = 0; side < 2; side++)
            {
                var at = table + (6 * index) + (3 * side);
                game[at] = isEmpty ? (byte)0xFF : written;
                Half(game, at + 1, isEmpty ? 0xFFFF : place);
            }
        }
    }

    private static byte[] Titled(string title, int length)
    {
        var game = new byte[length];
        Encoding.ASCII.GetBytes(title).CopyTo(game, 0x134);
        return game;
    }

    private static int Place(int bank, int address) => ((bank - 1) * BankLength) + address;

    private static void Half(byte[] game, int at, int value) => BinaryPrimitives.WriteUInt16LittleEndian(game.AsSpan(at), (ushort)value);

    /// <summary>A dark frame around white and a pixel of each other shade, in the corner of the page.</summary>
    private static int Shade(int x, int y) => (x, y) switch
    {
        ( < 0 or >= Width, _) or (_, >= Height) => 0,
        (0 or Width - 1, _) or (_, 0 or Height - 1) => 3,
        (1, 1) => 1,
        (2, 1) => 2,
        _ => 0,
    };

    /// <summary>The two layers of the picture, line by line, one column of squares after the other.</summary>
    private static byte[] Sheet(int size)
    {
        var side = size * 8;
        var sheet = new byte[side * side / 4];
        for (var at = 0; at < side * side; at++)
        {
            var (x, y) = (at % side, at / side);
            for (var layer = 0; layer < 2; layer++)
                sheet[(((x / 8 * side) + y) * 2) + layer] |= (byte)((Shade(x, y) >> layer & 1) << (7 - (x % 8)));
        }
        return sheet;
    }

    /// <summary>
    /// The compression of the first games. Each of its three ways keeps something else of the second layer: how it changes
    /// along a line, how it differs from the first, or how that difference changes.
    /// </summary>
    private static byte[] Compressed(int way, bool isHigherFirst)
    {
        const int columns = 3, rows = 2, high = rows * 8, count = columns * high * 4;
        int first = isHigherFirst ? 1 : 0, second = 1 - first;
        var bits = new StringBuilder();
        bits.Append("00110010").Append(first);
        Layer((x, y) => Bit(first, x, y) ^ Bit(first, x - 1, y));
        bits.Append(way switch { 0 => "0", 1 => "10", _ => "11" });
        Layer(way switch
        {
            0 => (x, y) => Bit(second, x, y) ^ Bit(second, x - 1, y),
            1 => Mixed,
            _ => (x, y) => Mixed(x, y) ^ Mixed(x - 1, y),
        });
        while (bits.Length % 8 != 0)
            bits.Append('0');
        return [.. bits.ToString().Chunk(8).Select(eight => Convert.ToByte(new string(eight), 2))];

        static int Bit(int layer, int x, int y) => Shade(x, y) >> layer & 1;

        int Mixed(int x, int y) => Bit(first, x, y) ^ Bit(second, x, y);

        void Layer(Func<int, int, int> bit)
        {
            int[] pairs = [.. Enumerable.Range(0, count).Select(pair =>
                (bit(pair / high * 2, pair % high) << 1) | bit((pair / high * 2) + 1, pair % high))];
            bits.Append(pairs[0] == 0 ? '0' : '1');
            for (var at = 0; at < pairs.Length;)
            {
                var run = pairs.Skip(at).TakeWhile(pair => pair == 0).Count();
                if (run > 0)
                {
                    var digits = int.Log2(run + 1);
                    bits.Append('1', digits - 1).Append('0').Append(Convert.ToString(run + 1 - (1 << digits), 2).PadLeft(digits, '0'));
                    at += run;
                }
                for (; at < pairs.Length && pairs[at] != 0; at++)
                    bits.Append(Convert.ToString(pairs[at], 2).PadLeft(2, '0'));
                if (at < pairs.Length)
                    bits.Append("00");
            }
        }
    }
}
