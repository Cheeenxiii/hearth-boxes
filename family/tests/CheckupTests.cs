using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

public class CheckupTests
{
    [Theory]
    [InlineData(".mgdb.")]
    [InlineData(".memories.")]
    [InlineData("_Character_")]
    [InlineData("_SuperTraining_")]
    [InlineData("_Pokeblock_")]
    [InlineData(".research_la.")]
    [InlineData(".wondercard.")]
    [InlineData(".badwords.")]
    [InlineData(".script.")]
    public void TheProgramHasNothingThatWasMadeForTheGames(string part)
    {
        var library = typeof(PKM).Assembly;
        var resources = library.GetManifestResourceNames().Where(name => name.Contains(part) && !name.Contains(".event")).ToArray();
        Assert.NotEmpty(resources);
        Assert.All(resources, name => Assert.Equal(0, library.GetManifestResourceStream(name)!.Length));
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
