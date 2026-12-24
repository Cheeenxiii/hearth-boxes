using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

public class CheckupTests
{
    [Fact]
    public void TheProgramHasNoGiftOfTheGames()
    {
        var library = typeof(PKM).Assembly;
        var gifts = library.GetManifestResourceNames().Where(name => name.Contains(".mgdb.") && !name.Contains(".event")).ToArray();
        Assert.NotEmpty(gifts);
        Assert.All(gifts, name => Assert.Equal(0, library.GetManifestResourceStream(name)!.Length));
    }

    [Fact]
    public void OneThatSaysItWasGivenAtAnEventIsNotCalledImpossible()
    {
        var creature = Specimen.Of(Game.Of("platinum"), (ushort)Species.Shaymin);
        Assert.Equal(Verdict.Impossible, Checkup.Of(creature).Verdict);
        creature.FatefulEncounter = true;
        Assert.Equal(Verdict.Unsure, Checkup.Of(creature).Verdict);

        Assert.Null(Naming.Rename(creature, "Biscuit", "en", out var refusal));
        Assert.Equal(NameRefusal.Fixed, refusal);
        Assert.NotNull(Naming.Rename(creature, creature.Nickname, "en", out _));
    }
}
