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

    [Theory]
    [InlineData(GameVersion.RD, Species.Abra)]
    [InlineData(GameVersion.C, Species.Abra)]
    [InlineData(GameVersion.C, Species.Chikorita)]
    [InlineData(GameVersion.E, Species.Abra)]
    [InlineData(GameVersion.E, Species.Chikorita)]
    [InlineData(GameVersion.FR, Species.Bulbasaur)]
    [InlineData(GameVersion.Pt, Species.Eevee)]
    [InlineData(GameVersion.B2, Species.Eevee)]
    public void OneThatIsPossibleStaysSoWithItsNewName(GameVersion version, Species species)
    {
        var creature = Caught(version, species, encounter => encounter is not IFixedNickname { IsFixedNickname: true });
        // Shorter and longer than that of its species, and what only the online services refuse.
        foreach (var name in new[] { "Bo", "Pearl", "Biscuit", "Farfetch'd", "Farfetch’d", "123456", "Zoé", "" })
        {
            var named = Naming.Rename(creature, name, "en", out var refusal);
            Assert.Null(refusal);
            Assert.Equal(name.Replace('’', '\''), named!.IsNicknamed ? named.Nickname.Replace('’', '\'') : "");
            Assert.Equal(Verdict.Possible, Checkup.Of(named).Verdict);
        }
    }

    [Theory]
    [InlineData(GameVersion.RD, Species.Farfetchd)]
    [InlineData(GameVersion.FR, Species.Farfetchd)]
    [InlineData(GameVersion.Pt, Species.Abra)]
    public void TheNameOfOneThatWasTradedInItsGameStays(GameVersion version, Species species)
    {
        var creature = Caught(version, species, encounter => encounter is IFixedNickname { IsFixedNickname: true });
        Assert.Null(Naming.Rename(creature, "Biscuit", "en", out var refusal));
        Assert.Equal(NameRefusal.Fixed, refusal);
        // It can keep its own.
        Assert.Equal(creature.Nickname, Naming.Rename(creature, creature.Nickname, "en", out _)!.Nickname);
    }

    [Theory]
    [InlineData("red-blue", LanguageID.English, 10)]
    [InlineData("platinum", LanguageID.French, 10)]
    [InlineData("platinum", LanguageID.Japanese, 5)]
    [InlineData("black-white", LanguageID.Japanese, 5)]
    public void ANameHasTheLengthOfItsLanguage(string game, LanguageID language, int length)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)Species.Pikachu);
        if (creature is not GBPKM)
            creature.Language = (int)language;
        Assert.Equal(length, Describe.Of(creature, "en").MaxName);
    }

    [Theory]
    [InlineData("crystal", "red-blue", "Bo's", "Bo’s", "Bo’s")]
    [InlineData("red-blue", "crystal", "Bo's", "Bo’s", "Bo’s")]
    [InlineData("platinum", "emerald", "Bo’s", "Bo's", "Bo's")]
    [InlineData("platinum", "black-white", "Bo’s", "Bo's", "Bo's")]
    public void AnApostropheIsNoReasonToLeaveTheNameAtHome(string from, string to, string typed, string written, string copied)
    {
        var original = Naming.Rename(Specimen.Of(Game.Of(from), (ushort)Species.Pikachu), typed, "en", out _)!;
        Assert.Equal(written, original.Nickname);
        var departure = Travel.Depart(original, Game.Of(to));
        Assert.Equal((copied, false), (departure.Copy.Nickname, departure.NicknameStays));
    }

    [Theory]
    [InlineData("platinum", "black-white", "João", true)]
    [InlineData("platinum", "black-white", "Biscuit", false)]
    [InlineData("black-white", "emerald", "PIKACHU", false)]
    public void ANameThatAGameWouldSpoilStaysAtHome(string from, string to, string name, bool stays)
    {
        var original = Naming.Rename(Specimen.Of(Game.Of(from), (ushort)Species.Pikachu), name, "en", out _)!;
        Assert.True(original.IsNicknamed);
        Assert.Equal(stays, Travel.Depart(original, Game.Of(to)).NicknameStays);
    }

    [Theory]
    [InlineData("red-blue")]
    [InlineData("emerald")]
    [InlineData("platinum")]
    public void TheNameOfASpeciesIsNoNicknameWhicheverApostropheIsTyped(string game)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)Species.Farfetchd);
        if (creature is not GBPKM)
            creature.Language = (int)LanguageID.English;
        foreach (var name in new[] { "FARFETCH'D", "FARFETCH’D" })
            Assert.False(Naming.Rename(creature, name, "en", out _)!.IsNicknamed);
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

    private static PKM Caught(GameVersion version, Species species, Func<IEncounterable, bool> how)
    {
        var trainer = new SimpleTrainerInfo(version) { OT = "Test", TID16 = 1, SID16 = 2, Language = (int)LanguageID.English };
        var blank = EntityBlank.GetBlank(version.Generation);
        (blank.Species, blank.CurrentLevel) = ((ushort)species, 50);
        return EncounterMovesetGenerator.GenerateEncounters(blank, trainer, ReadOnlyMemory<ushort>.Empty, version)
            .Where(how)
            .Select(encounter => encounter.ConvertToPKM(trainer))
            .First(creature => !creature.IsEgg && Checkup.IsPossible(creature));
    }
}
