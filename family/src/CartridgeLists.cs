using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>
/// Generations 1 and 2 keep creatures in lists: how many there are, a mark for each, then the creatures. The marks are
/// read here as they are in the save, because PKHeX.Core skips an entry whose mark names nothing and writes the list
/// again without it.
/// </summary>
internal static class CartridgeLists
{
    private const int PartySize = 6;
    private static readonly byte[] EmptyList = [0, PokeList1.SlotEmpty];

    /// <summary>Whether every list would come out of PKHeX.Core with all of its entries.</summary>
    public static bool AreWhole(SaveFile save) =>
        IsWhole(save.Data[PartyOffset(save)..], PartySize)
        && Enumerable.Range(0, save.BoxCount).All(box => IsWhole(Box(save, box), save.BoxSlotCount));

    public static bool IsOccupied(SaveFile save, int box, int slot) => slot < Box(save, box)[0];

    /// <summary>A glitch can leave a creature under the mark of another.</summary>
    public static bool IsMarked(SaveFile save, int box, int slot, PKM creature) => Box(save, box)[1 + slot] == creature switch
    {
        PK1 first => PokeList1.GetHeaderIdentifierMark(first),
        PK2 second => PokeList2.GetHeaderIdentifierMark(second),
        _ => PokeList1.SlotEmpty,
    };

    /// <summary>
    /// Empties the stored boxes, as generation 1 does when the player first changes box. Until then they hold whatever
    /// the memory of the cartridge held, and the game only trusts the current one.
    /// </summary>
    public static void LayOut(SAV1 save)
    {
        for (var box = 0; box < save.BoxCount; box++)
        {
            var list = save.Data.Slice(BoxOffset(save, box), PokeList1.GetListLength(save.BoxSlotCount, save.Japanese, party: false));
            list.Clear();
            list[1] = PokeList1.SlotEmpty;
        }
        save.BoxesInitialized = true;
    }

    private static bool IsWhole(ReadOnlySpan<byte> list, int capacity) =>
        list[0] <= capacity && !list.Slice(1, list[0]).ContainsAny((byte)0, PokeList1.SlotEmpty);

    private static ReadOnlySpan<byte> Box(SaveFile save, int box) => save switch
    {
        SAV1 first when box == first.CurrentBox => save.Data[Offsets(first).CurrentBox..],
        SAV1 { BoxesInitialized: false } => EmptyList,
        _ => save.Data[BoxOffset(save, box)..],
    };

    private static int BoxOffset(SaveFile save, int box)
    {
        const int firstBank = 0x4000, secondBank = 0x6000;
        var (perBank, length) = save switch
        {
            SAV1 first => (first.BoxCount / 2, PokeList1.GetListLength(first.BoxSlotCount, first.Japanese, party: false)),
            // Two unused bytes follow each box.
            SAV2 second => (second.Japanese ? 6 : 7, PokeList2.GetListLength(second.BoxSlotCount, second.Japanese, party: false) + 2),
            _ => throw NotACartridge(save),
        };
        return (box < perBank ? firstBank : secondBank) + (box % perBank * length);
    }

    private static int PartyOffset(SaveFile save) => save switch
    {
        SAV1 first => Offsets(first).Party,
        SAV2 second => new SAV2Offsets(second).Party,
        _ => throw NotACartridge(save),
    };

    private static SAV1Offsets Offsets(SAV1 save) => save.Japanese ? SAV1Offsets.JPN : SAV1Offsets.INT;

    private static ArgumentException NotACartridge(SaveFile save) => new($"{save.Version} does not keep its creatures in lists");
}
