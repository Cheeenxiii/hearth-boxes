using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>How the games of one generation write a creature.</summary>
internal static class Format
{
    public const int Newest = 5;

    /// <summary>A creature of generations 1 and 2 is written as a list of one: a count, its species and an end mark.</summary>
    private const int ListHeader = 3;

    public static PKM Blank(int generation) => EntityBlank.GetBlank((byte)generation);

    /// <summary>Whether the bytes are a creature that the games of its generation accept, and are not damaged.</summary>
    public static bool IsSound(PKM creature) =>
        creature.Species != 0 && creature.Species <= creature.MaxSpeciesID && creature.Valid && creature.ChecksumValid
        && creature is not PK3 { FlagIsBadEgg: true };

    public static byte[] Write(PKM creature)
    {
        creature.RefreshChecksum();
        var bytes = new byte[creature.SIZE_STORED];
        creature.WriteDecryptedDataStored(bytes);
        // Generations 1 and 2 work out what a creature is worth in battle when it leaves its box.
        if (creature.Format == 1)
            bytes.AsSpan(ListHeader + 33, 11).Clear();
        else if (creature.Format == 2)
            bytes.AsSpan(ListHeader + 32, 16).Clear();
        return bytes;
    }

    public static PKM Read(int generation, byte[] bytes)
    {
        // The readers keep the buffer that they are given.
        var copy = bytes.ToArray();
        PKM? creature = generation switch
        {
            1 or 2 => EntityFormat.GetFromBytes(copy),
            >= 3 and <= Newest when copy.Length == Blank(generation).SIZE_STORED => Blank(generation) switch
            {
                PK3 => new PK3(copy),
                PK4 => new PK4(copy),
                _ => new PK5(copy),
            },
            _ => null,
        };
        return creature?.Format == generation && IsSound(creature)
            ? creature
            : throw new RequestException($"these bytes are not an undamaged creature of generation {generation}");
    }
}
