using System.Buffers.Binary;
using System.Text;

namespace Hearth.Boxes.Family.Pictures;

/// <summary>What the games of the first two generations share: a cartridge that the console sees one bank at a time.</summary>
internal static class Cartridge
{
    public const int BankLength = 0x4000;

    private const int TitleAt = 0x134;

    public static bool HasTitle(byte[] game, params string[] titles) =>
        game.Length >= 0x8000 && titles.Any(title => game.AsSpan(TitleAt).StartsWith(Encoding.ASCII.GetBytes(title)));

    /// <summary>Finds what each language of each game has elsewhere, by what it looks like.</summary>
    public static int Find(byte[] game, int length, Func<int, bool> isIt, int step = 1)
    {
        for (var at = 0; at + length <= game.Length; at += step)
        {
            if (isIt(at))
                return at;
        }
        throw new RequestException("the pictures are not where these games keep them");
    }

    /// <summary>Whether this is an address in the bank that the console has changed to.</summary>
    public static bool IsAddress(int address) => address is >= BankLength and < 2 * BankLength;

    public static int Place(int bank, int address) => ((bank - 1) * BankLength) + address;

    public static ushort Half(byte[] game, int at) => BinaryPrimitives.ReadUInt16LittleEndian(game.AsSpan(at));
}
