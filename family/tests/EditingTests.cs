using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

public class EditingTests
{
    private const int Speed = 5;

    public static TheoryData<string, Species> Creatures => new()
    {
        { "red-blue", Species.Pikachu },
        { "crystal", Species.Haunter },
        { "emerald", Species.Ralts },
        { "emerald", Species.Unown },
        { "platinum", Species.Machop },
        { "platinum", Species.Azurill },
        { "black-white", Species.Machop },
        { "black-white", Species.Magnemite },
    };

    [Theory]
    [MemberData(nameof(Creatures))]
    public void OnlyWhatIsChangedChanges(string game, Species species)
    {
        for (var seed = 0; seed < 20; seed++)
        {
            var creature = Specimen.Of(Game.Of(game), (ushort)species, seed: seed);
            var before = Describe.Of(creature, "en");
            if (Editing.Change(creature, Trait.Shiny, 0, 1) is { } shiny)
            {
                var after = Describe.Of(shiny, "en");
                Assert.NotEqual(before.Shiny, after.Shiny);
                if (creature.Format >= 3)
                    AssertSame(before, after with { Shiny = before.Shiny });
            }
            else
            {
                // A few of them cannot be shiny.
                Assert.Equal(Species.Unown, species);
            }
            if (creature.Format < 3)
                continue;
            var nature = Editing.Change(creature, Trait.Nature, 0, -1)!;
            Assert.Equal(((int)creature.Nature + 24) % 25, (int)nature.Nature);
            AssertSame(before, Describe.Of(nature, "en") with { Nature = before.Nature });
            Assert.True(EntityGender.GetFromPID((ushort)species, nature.PID) == nature.Gender);
            var ability = Editing.Change(creature, Trait.Ability, 0, 1)!;
            AssertSame(before, Describe.Of(ability, "en") with { Ability = before.Ability });
        }
    }

    [Fact]
    public void EveryAbilityComesInItsTurn()
    {
        var creature = Specimen.Of(Game.Of("black-white"), (ushort)Species.Machop);
        var seen = new List<int>();
        for (var step = 0; step < 6; step++)
        {
            creature = Editing.Change(creature, Trait.Ability, 0, 1)!;
            seen.Add(creature.Ability);
        }
        Assert.Equal(3, seen.Distinct().Count());
        Assert.Equal(seen.Take(3), seen.Skip(3));
    }

    [Theory]
    [MemberData(nameof(Creatures))]
    public void AGeneStopsAtItsEnds(string game, Species species)
    {
        var creature = Specimen.Of(Game.Of(game), (ushort)species);
        var most = Editing.Change(creature, Trait.Gene, Speed, 99)!;
        Assert.Equal(creature.MaxIV, most.IV_SPE);
        Assert.Equal(0, Editing.Change(most, Trait.Gene, Speed, -99)!.IV_SPE);
        Assert.Equal(creature.PID, most.PID);
    }

    [Theory]
    [InlineData("emerald", "emerald")]
    [InlineData("emerald", "platinum")]
    [InlineData("platinum", "emerald")]
    [InlineData("black-white", "emerald")]
    [InlineData("emerald", "black-white")]
    [InlineData("crystal", "red-blue")]
    public void AGameFindsWhatWasChangedSinceItsCopyLeft(string home, string away)
    {
        var original = Specimen.Of(Game.Of(home), (ushort)Species.Machop);
        var game = Game.Of(away);
        var last = Travel.Depart(original, game).Copy;
        var edited = Editing.Change(original, Trait.Shiny, 0, 1)!;
        edited = Editing.Change(edited, Trait.Gene, Speed, 99)!;
        if (edited.Format >= 3)
            edited = Editing.Change(edited, Trait.Nature, 0, 1)!;
        var copy = Travel.Depart(edited, game, new Stay(original, last, ItemStays: false)).Copy;
        Assert.Equal(edited.IsShiny, copy.IsShiny);
        Assert.Equal(edited.IV_SPE, copy.IV_SPE);
        if (edited.Format >= 3)
        {
            Assert.Equal(edited.Nature, copy.Nature);
            Assert.Equal(edited.Gender, copy.Gender);
        }

        // Back as it was, for both.
        var restored = Editing.Restore(edited, original);
        Assert.Equal(original.Data.ToArray(), restored.Data.ToArray());
        var again = Travel.Depart(restored, game, new Stay(edited, copy, ItemStays: false)).Copy;
        Assert.Equal(last.IsShiny, again.IsShiny);
        Assert.Equal(last.IV_SPE, again.IV_SPE);
        if (original.Format == last.Format)
            Assert.Equal(last.PID, again.PID);
    }

    [Fact]
    public void AnEggIsLeftAlone()
    {
        var egg = Specimen.Of(Game.Of("emerald"), (ushort)Species.Pichu);
        egg.IsEgg = true;
        Assert.Null(Editing.Change(egg, Trait.Shiny, 0, 1));
    }

    [Fact]
    public void AMoveTakesThePlaceOfAnother()
    {
        var creature = Specimen.Of(Game.Of("emerald"), (ushort)Species.Pikachu);
        var second = creature.Move2;
        creature.Move1_PPUps = 3;
        var taught = Editing.Teach(creature, 0, (ushort)Move.Surf);
        Assert.Equal([(ushort)Move.Surf, second, 0, 0], taught.Moves);
        Assert.Equal((0, 15), (taught.Move1_PPUps, taught.Move1_PP));
        // One that is forgotten leaves no hole.
        Assert.Equal([second, 0, 0, 0], Editing.Teach(taught, 0, 0).Moves);
        // All those of its generation but Struggle.
        Assert.Equal((int)Move.PsychoBoost - 1, Describe.MovesFor(creature, "en").Length);
    }

    private static void AssertSame(Description before, Description after)
    {
        var (one, other) = (Rest(before), Rest(after));
        Assert.Equal(System.Text.Json.JsonSerializer.Serialize(one), System.Text.Json.JsonSerializer.Serialize(other));
        // The number is the identity, the nature changes the values, and the check is another matter.
        static Description Rest(Description description) =>
            description with { Identity = "", Stats = [], Checkup = new Checkup(Verdict.Possible, []) };
    }

    [Fact]
    public void AGameFindsTheMovesThatWereChanged()
    {
        var game = Game.Of("emerald");
        var original = Knowing(Move.Tackle, Move.Surf, Move.Cut, Move.Growl);
        original.Move2_PPUps = 2;
        original.HealPP();
        original.RefreshChecksum();
        var last = original.Clone();
        last.SetMove(0, (ushort)Move.Thunder);

        // One that the copy still knows, and one that it forgot meanwhile.
        var taught = Editing.Teach(Editing.Teach(original, 1, (ushort)Move.Strength), 0, (ushort)Move.Fly);
        var copy = Travel.Depart(taught, game, new Stay(original, last, ItemStays: false)).Copy;
        Assert.Equal(Numbers(Move.Fly, Move.Strength, Move.Cut, Move.Growl), copy.Moves.Order());

        var restored = Editing.Restore(taught, original);
        Assert.Equal(original.Data.ToArray(), restored.Data.ToArray());
        var again = Travel.Depart(restored, game, new Stay(taught, copy, ItemStays: false)).Copy;
        Assert.Equal(original.Moves.Order(), again.Moves.Order());
        Assert.Equal(2, Travel.Boosts(again)[Array.IndexOf(again.Moves, (ushort)Move.Surf)]);
    }

    [Fact]
    public void ForgottenMovesComeBackWithWhatWasDoneForThem()
    {
        var creature = Knowing(Move.Tackle, Move.Surf);
        (creature.Move1_PPUps, creature.Move2_PPUps) = (3, 1);
        creature.HealPP();
        creature.RefreshChecksum();
        foreach (var move in Numbers(Move.None, Move.Cut))
            Assert.Equal(creature.Data.ToArray(), Editing.Restore(Editing.Teach(creature, 0, move), creature).Data.ToArray());
    }

    [Fact]
    public void AMoveThatIsKnownChangesPlaces()
    {
        var creature = Knowing(Move.Tackle, Move.Surf);
        creature.Move2_PPUps = 1;
        var taught = Editing.Teach(creature, 0, (ushort)Move.Surf);
        Assert.Equal([(ushort)Move.Surf, (ushort)Move.Tackle, 0, 0], taught.Moves);
        Assert.Equal([1, 0, 0, 0], Travel.Boosts(taught));
    }

    /// <summary>Generation 5 reads the ability of one that came from before in another place of its number.</summary>
    [Fact]
    public void TheAbilityOfOneThatCameUpGoesWithItsNumber()
    {
        for (var seed = 0; seed < 20; seed++)
        {
            var original = Specimen.Of(Game.Of("platinum"), (ushort)Species.Machoke, seed: seed);
            original.RefreshAbility((int)(original.PID & 1));
            var copy = Travel.Depart(original, Game.Of("black-white")).Copy;
            var edited = Editing.Change(copy, Trait.Ability, 0, 1)!;
            if (!((PK5)edited).HiddenAbility)
                Assert.Equal(edited.PersonalInfo.GetIndexOfAbility(edited.Ability), edited.AbilityNumber >> 1);
            edited = Editing.Change(copy, Trait.Nature, 0, 1)!;
            Assert.Equal((copy.Ability, copy.AbilityNumber), (edited.Ability, edited.AbilityNumber));
            var ofGame = Editing.Change(original, Trait.Nature, 0, 1)!;
            var again = Travel.Depart(ofGame, Game.Of("black-white"), new Stay(original, copy, ItemStays: false)).Copy;
            Assert.Equal((copy.Ability, copy.AbilityNumber), (again.Ability, again.AbilityNumber));
        }
    }

    private static PKM Knowing(params Move[] moves)
    {
        var creature = Specimen.Of(Game.Of("emerald"), (ushort)Species.Machop);
        creature.SetMoves([.. moves.Select(move => (ushort)move), .. new ushort[4 - moves.Length]]);
        creature.HealPP();
        creature.RefreshChecksum();
        return creature;
    }

    private static ushort[] Numbers(params Move[] moves) => [.. moves.Select(move => (ushort)move).Order()];

    [Fact]
    public void AFormerCopyDoesNotTakeAwayWhatWasEdited()
    {
        var game = Game.Of("black-white");
        var original = Specimen.Of(game, (ushort)Species.Machop);
        var edited = Editing.Change(original, Trait.Nature, 0, 1)!;
        Assert.NotEqual(Describe.Of(original, "en").Identity, Describe.Of(edited, "en").Identity);
        Assert.Equal(edited.Data.ToArray(), Travel.Carry(original, original.Clone(), edited, itemsApart: false).Creature.Data.ToArray());
        var again = Travel.Depart(edited, game, new Stay(original, original, ItemStays: false)).Copy;
        Assert.Equal(edited.Data.ToArray(), again.Data.ToArray());
    }

    /// <summary>Murkrow has a second ability from generation 4 on, and its evolution is of that generation.</summary>
    [Fact]
    public void OneThatWentUpSinceGetsBackWhatItHad()
    {
        for (var seed = 0; seed < 20; seed++)
        {
            var original = Specimen.Of(Game.Of("emerald"), (ushort)Species.Murkrow, seed: seed);
            var evolved = Goes(original);
            var edited = Editing.Change(original, Trait.Gene, Speed, 1)!;
            var restored = Editing.Restore(Goes(edited), original);
            Assert.Equal((evolved.Ability, evolved.PID, evolved.IV_SPE), (restored.Ability, restored.PID, restored.IV_SPE));
        }

        static PKM Goes(PKM creature)
        {
            var copy = Travel.Depart(creature, Game.Of("platinum")).Copy;
            var after = copy.Clone();
            Travel.Evolve(after, (ushort)Species.Honchkrow, 0);
            return Travel.Carry(copy, after, creature, itemsApart: false).Creature;
        }
    }

    [Fact]
    public void AFormerCopyThatEvolvedLessIsEarlier()
    {
        var left = Specimen.Of(Game.Of("platinum"), (ushort)Species.Abra);
        var (back, home) = (left.Clone(), left.Clone());
        Travel.Evolve(back, (ushort)Species.Kadabra, 0);
        Travel.Evolve(home, (ushort)Species.Alakazam, 0);
        Assert.True(Travel.Carry(left, back, home, itemsApart: false).Earlier);
        Assert.False(Travel.Carry(left, home, back, itemsApart: false).Earlier);
        Assert.False(Travel.Carry(left, home, home, itemsApart: false).Earlier);
    }
}
