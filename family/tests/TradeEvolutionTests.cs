using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

public class TradeEvolutionTests
{
    [Theory]
    [InlineData("red-blue", Species.Kadabra, 0, Species.Alakazam)]
    [InlineData("crystal", Species.Haunter, 0, Species.Gengar)]
    [InlineData("crystal", Species.Scyther, 143, Species.Scizor)]
    [InlineData("emerald", Species.Machoke, 0, Species.Machamp)]
    [InlineData("emerald", Species.Clamperl, 192, Species.Huntail)]
    [InlineData("emerald", Species.Clamperl, 193, Species.Gorebyss)]
    [InlineData("platinum", Species.Rhydon, 321, Species.Rhyperior)]
    [InlineData("black-white", Species.Boldore, 0, Species.Gigalith)]
    [InlineData("black-white", Species.Karrablast, 0, Species.Escavalier)]
    public void ATradeWouldEvolveIt(string game, Species species, int item, Species evolution)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)species);
        creature.HeldItem = item;
        var evolved = TradeEvolution.Of(creature)!.Apply(creature);
        Assert.Equal((ushort)evolution, evolved.Species);
        Assert.Equal(0, evolved.HeldItem);
        Assert.False(evolved.IsNicknamed);
        Assert.Equal((ushort)species, creature.Species);
        Assert.True(evolved.Valid);
    }

    [Theory]
    [InlineData("emerald", Species.Machoke, 195)]
    [InlineData("crystal", Species.Haunter, 112)]
    [InlineData("platinum", Species.Haunter, 229)]
    [InlineData("crystal", Species.Scyther, 0)]
    [InlineData("firered-leafgreen", Species.Pikachu, 0)]
    // This evolution came with generation 4.
    [InlineData("emerald", Species.Rhydon, 0)]
    public void ATradeWouldNotEvolveIt(string game, Species species, int item)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)species);
        creature.HeldItem = item;
        Assert.Null(TradeEvolution.Of(creature));
    }

    [Fact]
    public void TheDescriptionTellsWhatItWouldBecomeAndUse()
    {
        var creature = Specimen.Of(Game.Of("emerald"), (ushort)Species.Clamperl);
        Assert.Null(Describe.Of(creature, "en").Evolution);
        creature.HeldItem = 192;
        Assert.Equal(new Evolution("Huntail", (int)Species.Huntail, 0, "DeepSeaTooth"), Describe.Of(creature, "en").Evolution);
    }

    [Fact]
    public void ANameThatWasGivenStays()
    {
        var game = Game.Of("emerald");
        var creature = Specimen.Of(game, (ushort)Species.Machoke);
        creature.IsNicknamed = true;
        creature.Nickname = "Biscuit";
        Assert.Equal("Biscuit", TradeEvolution.Of(creature)!.Apply(creature).Nickname);
    }
}
