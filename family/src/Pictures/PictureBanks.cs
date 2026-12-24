namespace Hearth.Boxes.Family.Pictures;

/// <summary>
/// Which bank has the picture of a creature. No table of the games says it: they compare the number that the creature has
/// for them with a few others, one after the other, so that is what is read.
/// </summary>
internal sealed record PictureBanks((bool IsBelow, byte Number, byte Bank)[] Choices, byte Otherwise)
{
    /// <summary>The instructions of the console: compare with a number, load one, and jump if equal or if below.</summary>
    private const byte Compare = 0xFE, Load = 0x3E, JumpIfEqual = 0x28, JumpIfBelow = 0x38, TakeNumberBack = 0x78;

    private const int StepLength = 7, FewestSteps = 4;

    public static PictureBanks Of(byte[] game)
    {
        var at = Cartridge.Find(game, (FewestSteps + 1) * StepLength, at =>
            Enumerable.Range(0, FewestSteps).All(step => IsStep(game, at + (step * StepLength)) && Target(game, at + (step * StepLength)) == Target(game, at)));
        var choices = new List<(bool, byte, byte)>();
        for (; IsStep(game, at); at += StepLength)
            choices.Add((game[at + 4] == JumpIfBelow, game[at + 1], game[at + 3]));
        // The last step does not take the number back, since nothing is compared with it any more.
        choices.Add((game[at + 4] == JumpIfBelow, game[at + 1], game[at + 3]));
        return new PictureBanks([.. choices], game[at + 7]);
    }

    public byte For(byte number)
    {
        foreach (var (isBelow, other, bank) in Choices)
        {
            if (isBelow ? number < other : number == other)
                return bank;
        }
        return Otherwise;
    }

    private static bool IsStep(byte[] game, int at) =>
        game[at] == Compare && game[at + 2] == Load && game[at + 4] is JumpIfEqual or JumpIfBelow
        && game[at + 6] == TakeNumberBack;

    private static int Target(byte[] game, int at) => at + 6 + game[at + 5];
}
