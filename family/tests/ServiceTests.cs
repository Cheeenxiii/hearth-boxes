using System.Text.Json;
using System.Text.Json.Nodes;
using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

/// <summary>The program as the application sees it: a line in, a line out.</summary>
public class ServiceTests
{
    [Fact]
    public void ItTellsItsGames()
    {
        var games = Ask(new { @do = "games" })["games"]!.AsArray();
        Assert.Equal(12, games.Count);
        Assert.Equal("red-blue", (string)games[0]!["id"]!);
    }

    [Fact]
    public void ACreatureGoesFromOneSaveToAnotherAndBack()
    {
        var pikachu = Specimen.Of(Game.Of("platinum"), (ushort)Species.Pikachu);
        var platinum = SaveBook.Open(EmptySave.Of("platinum")).With([(0, Alone(pikachu, 30))]);

        var book = Ask(new { @do = "open", save = platinum, language = "fr" })["book"]!;
        Assert.Equal("platinum", (string)book["game"]!);
        var slot = book["boxes"]![0]!["slots"]![0]!;
        Assert.Equal("Pikachu", (string)slot["description"]!["species"]!);
        Assert.Equal("electric", (string)slot["description"]!["types"]![0]!);
        Assert.Equal("platinum", (string)slot["description"]!["origin"]!);
        var original = slot["creature"]!;

        var departure = Ask(new { @do = "depart", original, game = "emerald", alphabet = "Western" })["departure"]!;
        var left = departure["copy"]!;
        var slots = new JsonNode?[30];
        slots[4] = left.DeepClone();
        var emerald = Ask(new { @do = "write", save = EmptySave.Of("emerald"), boxes = new[] { new { box = 2, slots } } })["save"]!;

        var found = Ask(new { @do = "open", save = emerald, language = "fr" })["book"]!["boxes"]![2]!["slots"]![4]!["creature"]!;
        Assert.True(JsonNode.DeepEquals(left, found));
        var home = Ask(new { @do = "carry", original, left, back = found, itemStayed = departure["itemStays"] })["return"]!;
        Assert.True(JsonNode.DeepEquals(original, home["creature"]));
        Assert.False((bool)home["itemStays"]!);
    }

    [Theory]
    [InlineData("crystal", null, null)]
    [InlineData("firered-leafgreen", null, "firered-leafgreen")]
    [InlineData("emerald", GameVersion.CXD, "colosseum-xd")]
    public void ACreatureTellsWhereItComesFrom(string game, GameVersion? version, string? origin)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)Species.Pikachu);
        creature.Version = version ?? creature.Version;
        Assert.Equal(origin, Describe.Of(creature, "en").Origin);
    }

    [Fact]
    public void AGameFindsTheCreatureAsItLeftIt()
    {
        var original = Specimen.Of(Game.Of("black-white"), (ushort)Species.Pikachu);
        var last = Travel.Depart(original, Game.Of("emerald")).Copy;
        last.SetMoves([(ushort)Move.Surf]);
        last.RefreshChecksum();
        var now = original.Clone();
        now.CurrentLevel++;
        now.RefreshChecksum();
        var departure = Ask(new
        {
            @do = "depart",
            original = Entry(now),
            game = "emerald",
            alphabet = "Western",
            last = new { original = Entry(original), copy = Entry(last), itemStays = false },
        })["departure"]!;
        var copy = Format.Read(3, departure["copy"]!["bytes"]!.GetValue<JsonElement>().GetBytesFromBase64());
        Assert.Equal((ushort)Move.Surf, copy.Move1);
        Assert.Equal(now.CurrentLevel, copy.CurrentLevel);
    }

    [Fact]
    public void AnEvolutionKeepsItsIdentityAndAnotherLineHasItsOwn()
    {
        var pikachu = Specimen.Of(Game.Of("red-blue"), (ushort)Species.Pikachu);
        var identity = Identity(pikachu);
        Assert.Equal(identity, Identity(Travel.Depart(pikachu, Game.Of("crystal")).Copy));
        var raichu = pikachu.Clone();
        Travel.Evolve(raichu, (ushort)Species.Raichu, 0);
        Assert.Equal(identity, Identity(raichu));
        var other = pikachu.Clone();
        other.Species = (ushort)Species.Snorlax;
        Assert.NotEqual(identity, Identity(other));

        static string Identity(PKM creature) =>
            (string)Ask(new { @do = "describe", creature = Entry(creature), language = "en" })["description"]!["identity"]!;
    }

    [Theory]
    [InlineData("emerald")]
    [InlineData("platinum")]
    [InlineData("black-white")]
    public void AnEggKeepsItsIdentityWhenAnotherPlayerHatchesIt(string game)
    {
        var egg = Specimen.Of(Game.Of(game), (ushort)Species.Togepi);
        egg.IsEgg = true;
        egg.RefreshChecksum();
        var hatched = egg.Clone();
        hatched.IsEgg = false;
        (hatched.TID16, hatched.SID16, hatched.OriginalTrainerName) = (1, 2, "Bob");
        hatched.RefreshChecksum();
        var identities = new[] { egg, hatched }.Select(creature =>
            (string)Ask(new { @do = "describe", creature = Entry(creature), language = "en" })["description"]!["identity"]!);
        Assert.Single(identities.Distinct());
    }

    [Fact]
    public void AFormerStateIsToldFromProgress()
    {
        var original = Specimen.Of(Game.Of("emerald"), (ushort)Species.Pikachu);
        var trained = original.Clone();
        trained.EXP += 100;
        trained.RefreshChecksum();
        Assert.False(IsEarlier(original, trained));
        Assert.False(IsEarlier(original, original));
        Assert.True(IsEarlier(trained, original));

        var evolved = original.Clone();
        Travel.Evolve(evolved, (ushort)Species.Raichu, 0);
        evolved.RefreshChecksum();
        Assert.False(IsEarlier(original, evolved));
        Assert.True(IsEarlier(evolved, original));

        var ahead = original.Clone();
        ahead.EXP += 5000;
        ahead.RefreshChecksum();
        Assert.True(IsEarlier(original, trained, ahead));

        var egg = original.Clone();
        egg.IsEgg = true;
        egg.RefreshChecksum();
        Assert.False(IsEarlier(egg, original));
        Assert.True(IsEarlier(egg, original, ahead));

        static bool IsEarlier(PKM left, PKM back, PKM? home = null) =>
            (bool)Ask(new { @do = "carry", original = Entry(home ?? left), left = Entry(left), back = Entry(back), itemStayed = false })
                ["return"]!["earlier"]!;
    }

    [Fact]
    public void APlaythroughHasANameOfItsOwn()
    {
        Assert.NotEqual(Playthrough("Ana", 1), Playthrough("Ana", 2));
        Assert.NotEqual(Playthrough("Ana", 1), Playthrough("Bob", 1));
        Assert.Equal(Playthrough("Ana", 1), Playthrough("Ana", 1));

        static string Playthrough(string trainer, ushort number)
        {
            Assert.True(SaveUtil.TryGetSaveFile(EmptySave.Of("platinum"), out var save));
            (save.OT, save.TID16) = (trainer, number);
            return (string)Ask(new { @do = "open", save = save.Write().ToArray(), language = "en" })["book"]!["playthrough"]!;
        }
    }

    [Theory]
    [InlineData("Biscuit", null)]
    [InlineData("🎮", "Characters")]
    public void ANameIsGivenOrRefused(string name, string? refusal)
    {
        var creature = Entry(Specimen.Of(Game.Of("emerald"), (ushort)Species.Pikachu));
        var answer = Ask(new { @do = "rename", creature, name, language = "fr" });
        Assert.Equal(refusal, (string?)answer["nameRefusal"]);
        Assert.Equal(refusal is null, answer["renamed"] is not null);
    }

    [Fact]
    public void ARefusalSaysWhy() =>
        Assert.Equal("Unknown", (string)Ask(new
        {
            @do = "depart",
            original = Entry(Specimen.Of(Game.Of("black-white"), (ushort)Species.Snivy)),
            game = "emerald",
            alphabet = "Western",
        })["refusal"]!);

    [Fact]
    public void AGlitchDoesNotPreventTheRestFromBeingRead()
    {
        var creature = Specimen.Of(Game.Of("platinum"), (ushort)Species.Pikachu);
        creature.HeldItem = 60000;
        creature.Move1 = 60000;
        var description = Describe.Of(creature, "fr");
        Assert.Equal("???", description.Item);
        Assert.Equal("???", description.Moves[0]);
    }

    [Theory]
    [InlineData("")]
    [InlineData("{}")]
    [InlineData("null")]
    [InlineData("""{"do":"dance"}""")]
    [InlineData("""{"do":"open","save":"AAAA","language":"fr"}""")]
    [InlineData("""{"do":"describe","creature":{"generation":9,"bytes":"AAAA"},"language":"fr"}""")]
    [InlineData("""{"do":"describe","creature":{"generation":3,"bytes":"AAAA"},"language":"fr"}""")]
    [InlineData("""{"do":"write","save":"AAAA"}""")]
    public void AWrongRequestIsAnError(string line)
    {
        var answer = JsonNode.Parse(Service.Answer(line))!.AsObject();
        Assert.Equal(["error"], answer.Select(entry => entry.Key));
    }

    [Theory]
    [InlineData("emerald")]
    [InlineData("platinum")]
    [InlineData("black-white")]
    public void ADamagedCreatureIsRefused(string game)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)Species.Pikachu);
        var bytes = Format.Write(creature);
        bytes[0x24] ^= 1;
        Assert.Throws<RequestException>(() => Format.Read(creature.Format, bytes));
    }

    [Theory]
    [InlineData("red-blue", Species.Gengar, "ghost", "poison")]
    [InlineData("crystal", Species.Umbreon, "dark", null)]
    [InlineData("crystal", Species.Steelix, "steel", "ground")]
    [InlineData("emerald", Species.Charizard, "fire", "flying")]
    [InlineData("black-white", Species.Haxorus, "dragon", null)]
    public void TheTypesAreThoseOfTheGame(string game, Species species, string first, string? second)
    {
        var description = Describe.Of(Specimen.Of(Game.Of(game), (ushort)species), "en");
        Assert.Equal(second is null ? [first] : [first, second], description.Types);
        Assert.Equal(species.ToString(), description.Species);
    }

    [Theory]
    [InlineData("red-blue", null)]
    [InlineData("crystal", "Azalea Town")]
    [InlineData("emerald", "Lilycove City")]
    [InlineData("platinum", "Veilstone City")]
    public void TheMovesAndTheMeetingAreThoseOfTheGame(string game, string? place)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)Species.Pikachu);
        creature.SetMoves([(ushort)Move.Bite, (ushort)Move.ThunderShock]);
        if (creature is PK2)
            (creature.MetLocation, creature.MetLevel) = (12, 5);
        var description = Describe.Of(creature, "en");
        Assert.Equal([creature.Format == 1 ? "normal" : "dark", "electric"], description.MoveTypes);
        Assert.Equal(place is null ? null : new Meeting(place, 5), description.Met);
    }

    [Fact]
    public void AMadeUpCreatureIsNotPossible()
    {
        var checkup = Describe.Of(Specimen.Of(Game.Of("emerald"), (ushort)Species.Mewtwo), "en").Checkup;
        Assert.Equal(Verdict.Impossible, checkup.Verdict);
        Assert.NotEmpty(checkup.Wrong);
    }

    [Fact]
    public void EachPointIsNamedAfterWhatIsWrong()
    {
        Assert.Equal([], WrongAfter(_ => { }));
        Assert.Equal([Point.Training], WrongAfter(one => (one.EV_HP, one.EV_ATK, one.EV_DEF) = (252, 252, 252)));
        Assert.Equal([Point.Belongings], WrongAfter(one => one.HeldItem = 52));
        Assert.Contains(Point.Belongings, WrongAfter(one => one.Ball = (byte)Ball.Safari));
        Assert.Equal([Point.Moves], WrongAfter(one => one.Move1 = (ushort)Move.Surf));
        Assert.Contains(Point.Level, WrongAfter(one => one.CurrentLevel = 1));
        Assert.Contains(Point.Genes, WrongAfter(one => one.IV_SPE ^= 1));
    }

    [Fact]
    public void AnAbilityOfAnotherCreatureIsWrong()
    {
        var creature = FromEmerald().ConvertToPK4();
        creature.Ability = (int)PKHeX.Core.Ability.Levitate;
        creature.RefreshChecksum();
        Assert.Contains(Point.Ability, Describe.Of(creature, "en").Checkup.Wrong);
    }

    /// <summary>What the check says of a creature that Emerald can give, once something changed.</summary>
    private static Point[] WrongAfter(Action<PK3> change)
    {
        var creature = FromEmerald();
        change(creature);
        creature.RefreshChecksum();
        return Describe.Of(creature, "en").Checkup.Wrong;
    }

    private static PK3 FromEmerald()
    {
        var trainer = new SimpleTrainerInfo(GameVersion.E) { OT = "Test", TID16 = 1, SID16 = 2, Language = (int)LanguageID.English };
        var encounter = EncounterMovesetGenerator.GenerateEncounters(new PK3 { Species = (ushort)Species.Zigzagoon, CurrentLevel = 20 }, trainer, ReadOnlyMemory<ushort>.Empty, GameVersion.E)
            .First(one => one is EncounterSlot3);
        return (PK3)encounter.ConvertToPKM(trainer);
    }

    private static object Entry(PKM creature) => new { generation = creature.Format, bytes = Format.Write(creature) };

    private static PKM?[] Alone(PKM creature, int size)
    {
        var box = new PKM?[size];
        box[0] = creature;
        return box;
    }

    private static JsonNode Ask(object request)
    {
        var answer = JsonNode.Parse(Service.Answer(JsonSerializer.Serialize(request)))!;
        Assert.Null(answer["error"]);
        return answer;
    }
}
