using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>
/// A save of generation 4 holds the game twice, in two blocks each: the last save and the one before, which the game
/// goes back to when the last one is damaged. PKHeX.Core signs both again when it writes, without looking at what is in
/// the older one, and a damaged block would then pass for a good one.
/// </summary>
internal static class SecondCopy
{
    private const int CopyLength = 0x40000;
    private const int FooterLength = 0x14;
    private const int ChecksumLength = 2;

    /// <summary>Gives the older blocks the checksums that they had.</summary>
    public static void KeepChecksums(SAV4 save, ReadOnlySpan<byte> former, Span<byte> written)
    {
        foreach (var (start, length) in Blocks(save))
        {
            var footer = start + length - FooterLength;
            var lastIsFirst = SAV4BlockDetection.CompareFooters(former, footer, footer + CopyLength) == 0;
            var checksum = start + length - ChecksumLength + (lastIsFirst ? CopyLength : 0);
            former.Slice(checksum, ChecksumLength).CopyTo(written[checksum..]);
        }
    }

    private static (int Start, int Length)[] Blocks(SAV4 save) => save switch
    {
        SAV4DP => [(0, SAV4DP.GeneralSize), (SAV4DP.GeneralSize, 0x121E0)],
        SAV4Pt => [(0, SAV4Pt.GeneralSize), (SAV4Pt.GeneralSize, 0x121E4)],
        SAV4HGSS => [(0, SAV4HGSS.GeneralSize), (0xF700, 0x12310)],
        _ => throw new ArgumentException($"{save.Version} does not hold the game twice"),
    };
}
