using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

public class NamingTests
{
    [Theory]
    [InlineData("red-blue")]
    [InlineData("crystal")]
    [InlineData("emerald")]
    [InlineData("platinum")]
    [InlineData("black-white")]
    public void ANameIsGivenAndTakenBack(string game)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)Species.Pikachu);
        var named = Naming.Rename(creature, "Biscuit", "en", out _)!;
        Assert.Equal(("Biscuit", true), (named.Nickname, named.IsNicknamed));
        Assert.True(named.Valid);
        Assert.False(creature.IsNicknamed);
        var plain = Naming.Rename(named, "", "en", out _)!;
        Assert.Equal((creature.Nickname, false), (plain.Nickname, plain.IsNicknamed));
        Assert.False(Naming.Rename(named, creature.Nickname, "en", out _)!.IsNicknamed);
    }

    [Fact]
    public void AnOldNameIsThatOfTheLanguageOfThePlayer()
    {
        var named = Naming.Rename(Specimen.Of(Game.Of("crystal"), (ushort)Species.Bulbasaur), "Biscuit", "fr", out _)!;
        Assert.Equal("BULBIZARRE", Naming.Rename(named, "", "fr", out _)!.Nickname);
        Assert.Equal("BULBASAUR", Naming.Rename(named, "", "xx", out _)!.Nickname);
    }

    [Theory]
    [InlineData("red-blue", "Größe")]
    [InlineData("emerald", "雷")]
    [InlineData("platinum", "🎮")]
    [InlineData("emerald", "MuchTooLong")]
    public void ANameThatCannotBeWrittenIsRefused(string game, string name)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)Species.Pikachu);
        Assert.Null(Naming.Rename(creature, name, "en", out var refusal));
        Assert.Equal(NameRefusal.Characters, refusal);
    }

    [Fact]
    public void TheNameOfOneThatWasTradedInItsGameStays()
    {
        var trainer = new SimpleTrainerInfo(GameVersion.Pt) { Language = (int)LanguageID.English };
        var abra = new PK4 { Species = (int)Species.Abra };
        var trades = EncounterMovesetGenerator.GenerateEncounters(abra, trainer, Array.Empty<ushort>(), GameVersion.Pt);
        var creature = trades.OfType<EncounterTrade4PID>().First().ConvertToPKM(trainer);
        Assert.Equal(Verdict.Possible, Checkup.Of(creature).Verdict);
        Assert.Null(Naming.Rename(creature, "Biscuit", "en", out var refusal));
        Assert.Equal(NameRefusal.Fixed, refusal);
    }

    [Fact]
    public void AGameFindsTheNameThatWasGivenSinceTheCreatureLeft()
    {
        var emerald = Game.Of("emerald");
        var original = Specimen.Of(Game.Of("platinum"), (ushort)Species.Pikachu);
        var copy = Travel.Depart(original, emerald).Copy;
        var named = Naming.Rename(original, "Biscuit", "en", out _)!;
        var again = Travel.Depart(named, emerald, new Stay(original, copy, ItemStays: false)).Copy;
        Assert.Equal(("Biscuit", true), (again.Nickname, again.IsNicknamed));
        var plain = Naming.Rename(named, "", "en", out _)!;
        var once = Travel.Depart(plain, emerald, new Stay(named, again, ItemStays: false)).Copy;
        Assert.False(once.IsNicknamed);
    }
}
