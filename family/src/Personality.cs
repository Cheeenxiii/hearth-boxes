using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>
/// The number that generations 3 and 4 read the nature, the gender, the ability, the colour and the letter of a
/// creature from. Generation 5 keeps the nature apart, so its creatures may need another number to look the same in an
/// older game.
/// </summary>
internal static class Personality
{
    /// <summary>
    /// What a creature has to look like. A null is something that the number does not decide. An Azurill can change sex
    /// when it becomes a Marill, and has to become the same one everywhere.
    /// </summary>
    /// <param name="AbilityBit">The place in the number of the bit that tells which ability it is.</param>
    public readonly record struct Look(
        ushort Species,
        Nature? Nature,
        byte? Gender,
        byte? EvolvedGender,
        bool? SecondAbility,
        byte? Letter,
        ushort Trainer,
        bool Shiny,
        int AbilityBit = 0);

    // The rarest look that a number can have without the colour is about one in 700: this many tries always find it.
    private const int OrdinaryTries = 1 << 20;

    /// <summary>
    /// The number itself if it fits, or else one that only depends on it: the same creature always gets the same. There
    /// is none for a creature that no game could make, nor for a few shiny Unown, whose trainer, nature and letter
    /// exclude each other.
    /// </summary>
    public static uint? Fitting(uint number, Look look)
    {
        if (Fits(number, look))
            return number;
        return (look.Shiny ? ShinyNumbers(number, look.Trainer) : OrdinaryNumbers(number))
            .Where(candidate => Fits(candidate, look))
            .Select(candidate => (uint?)candidate)
            .FirstOrDefault();
    }

    private static IEnumerable<uint> OrdinaryNumbers(uint number)
    {
        for (var tries = 0; tries < OrdinaryTries; tries++)
            yield return number = Next(number);
    }

    /// <summary>Every shiny number of a trainer: whatever the lower half is, eight upper halves go with it.</summary>
    private static IEnumerable<uint> ShinyNumbers(uint number, ushort trainer)
    {
        for (var step = 0u; step <= ushort.MaxValue; step++)
        {
            var low = (number + step) & 0xFFFF;
            for (var difference = 0u; difference < 8; difference++)
                yield return low | ((low ^ trainer ^ difference) << 16);
        }
    }

    private static bool Fits(uint number, Look look) =>
        (look.Nature is not { } nature || number % 25 == (uint)nature)
        && IsShiny(number, look.Trainer) == look.Shiny
        && (look.SecondAbility is not { } second || ((number >> look.AbilityBit) & 1) == (second ? 1u : 0u))
        && (look.Gender is not { } gender || EntityGender.GetFromPID(look.Species, number) == gender)
        && (look.EvolvedGender is not { } evolved || EntityGender.GetFromPID((ushort)Species.Marill, number) == evolved)
        && (look.Letter is not { } letter || EntityPID.GetUnownForm3(number) == letter);

    private static bool IsShiny(uint number, ushort trainer) =>
        ((number >> 16) ^ (number & 0xFFFF) ^ trainer) < 8;

    /// <summary>The generator of random numbers of the games, which goes through every number.</summary>
    private static uint Next(uint number) => (number * 0x41C64E6D) + 0x6073;
}
