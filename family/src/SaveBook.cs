using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>The save of a game, whose boxes can be read and changed.</summary>
internal sealed class SaveBook
{
    private readonly byte[] bytes;
    private readonly SaveFile save;

    private SaveBook(byte[] bytes)
    {
        this.bytes = bytes;
        save = Read(bytes);
        Game = Game.Of(save.Version) ?? throw new RequestException($"{save.Version} is not a game of this family");
    }

    public Game Game { get; }

    public Alphabet Alphabet => save switch
    {
        SAV1 { Japanese: true } or SAV2 { Japanese: true } => Alphabet.Japanese,
        SAV2 { Korean: true } => Alphabet.Korean,
        _ => Alphabet.Western,
    };

    /// <summary>A save that is not intact is shown and never written: what is wrong with it could get worse.</summary>
    public bool Intact => save.ChecksumsValid && (Game.Generation >= 3 || CartridgeLists.AreWhole(save));

    public string Trainer => save.OT;

    public int PlayedMinutes => (save.PlayedHours * 60) + save.PlayedMinutes;

    public int Seen => save.SeenCount;

    public int BoxCount => save.BoxCount;

    public int BoxSize => save.BoxSlotCount;

    public static SaveBook Open(byte[] bytes) => new(bytes);

    public string NameOf(int box) => save is IBoxDetailNameRead named ? named.GetBoxName(box) : "";

    /// <summary>The creature of a slot. There is none in an empty slot, nor in one that is not readable.</summary>
    public PKM? At(int box, int slot)
    {
        var creature = save.GetBoxSlotAtIndex(box, slot);
        return IsOccupied(box, slot, creature) && IsCreature(box, slot, creature) ? creature : null;
    }

    /// <summary>False when a slot holds something that is no creature of the game, or a damaged one.</summary>
    public bool IsReadable(int box, int slot)
    {
        var creature = save.GetBoxSlotAtIndex(box, slot);
        return !IsOccupied(box, slot, creature) || IsCreature(box, slot, creature);
    }

    /// <summary>
    /// The save with these boxes, each given whole. The result is read again before it is handed over: a creature that
    /// would not come out as it went in is an error, never a loss.
    /// </summary>
    public byte[] With(IReadOnlyList<(int Box, PKM?[] Slots)> boxes)
    {
        if (!Intact)
            throw new RequestException("this save is not intact");
        var changed = Read(bytes);
        if (changed is SAV1 { BoxesInitialized: false } first)
            CartridgeLists.LayOut(first);
        foreach (var (box, slots) in boxes)
        {
            if ((uint)box >= (uint)BoxCount || slots.Length != BoxSize)
                throw new RequestException($"box {box} does not fit in this save");
            if (Enumerable.Range(0, BoxSize).Any(slot => !IsReadable(box, slot)))
                throw new RequestException($"box {box} holds something that is not readable and would be lost");
            // The first two generations keep a box as a list, without holes.
            var ordered = Game.Generation <= 2 ? slots.OrderBy(creature => creature is null) : slots.AsEnumerable();
            var slot = 0;
            foreach (var creature in ordered)
            {
                if (creature is not null && creature.Format != Game.Generation)
                    throw new RequestException("a creature has to be converted before it enters this save");
                changed.SetBoxSlotAtIndex(creature?.Clone() ?? changed.BlankPKM, box, slot++, Entering(creature));
            }
        }
        var written = changed.Write().ToArray();
        if (Game.Generation == 4)
            written = WithoutSideEffects(written);
        var read = Open(written);
        foreach (var (box, slots) in boxes)
        {
            var expected = slots.Where(creature => creature is not null).Select(creature => Format.Write(creature!));
            var found = Enumerable.Range(0, BoxSize).Select(slot => read.At(box, slot))
                .Where(creature => creature is not null).Select(creature => Format.Write(creature!));
            if (!read.Intact || !expected.SequenceEqual(found, ByteComparer.Instance))
                throw new RequestException($"box {box} would not be kept as it is");
        }
        return written;
    }

    private static SaveFile Read(byte[] bytes) =>
        // The reader keeps the buffer that it is given.
        SaveUtil.TryGetSaveFile(bytes.ToArray(), out var save) ? save : throw new RequestException("no known game wrote this save");

    private bool IsCreature(int box, int slot, PKM creature) =>
        Format.IsSound(creature) && (Game.Generation >= 3 || CartridgeLists.IsMarked(save, box, slot, creature));

    private bool IsOccupied(int box, int slot, PKM creature) => Game.Generation switch
    {
        <= 2 => CartridgeLists.IsOccupied(save, box, slot),
        3 => creature.Data[..creature.SIZE_STORED].ContainsAnyExcept((byte)0),
        _ => EntityDetection.IsPresent(creature.Data),
    };

    /// <summary>
    /// PKHeX.Core also signs the second copy of the game that a save of generation 4 keeps, without looking at what is
    /// in it. A damaged one has to stay recognisable: what a write alone changes gets its former value back.
    /// </summary>
    private byte[] WithoutSideEffects(byte[] written)
    {
        var untouched = Read(bytes).Write().Span;
        for (var at = 0; at < written.Length; at++)
        {
            if (written[at] == untouched[at])
                written[at] = bytes[at];
        }
        return written;
    }

    /// <summary>The game notes the creature in its encyclopaedia, and nothing is touched on the creature itself.</summary>
    private static EntityImportSettings Entering(PKM? creature) =>
        creature is null ? EntityImportSettings.None : EntityImportSettings.FromFlags(EntityImportFlags.Dex | EntityImportFlags.Checksum);

    private sealed class ByteComparer : IEqualityComparer<byte[]>
    {
        public static readonly ByteComparer Instance = new();

        public bool Equals(byte[]? one, byte[]? other) => one.AsSpan().SequenceEqual(other);

        public int GetHashCode(byte[] bytes) => bytes.Length;
    }
}
