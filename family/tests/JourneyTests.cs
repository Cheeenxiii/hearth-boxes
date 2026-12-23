using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

/// <summary>What happens to one creature on its way, case by case.</summary>
public class JourneyTests
{
    private static readonly Game Emerald = Game.Of("emerald");
    private static readonly Game Platinum = Game.Of("platinum");
    private static readonly Game Black = Game.Of("black-white");

    [Fact]
    public void TheMovesOfEachGameStayInThatGame()
    {
        var original = Specimen.Of(Black, (ushort)Species.Pikachu);
        original.SetMoves([(ushort)Move.VoltSwitch, (ushort)Move.Thunderbolt]);
        var departure = Travel.Depart(original, Emerald);
        Assert.Equal([(ushort)Move.Thunderbolt], departure.Copy.Moves.Where(move => move != 0));
        Assert.Equal([(ushort)Move.VoltSwitch], departure.LostMoves);

        var after = departure.Copy.Clone();
        after.SetMoves([(ushort)Move.Surf, (ushort)Move.Thunderbolt]);
        var back = Travel.Carry(departure.Copy, after, original, departure.ItemStays);
        Assert.Equal(original.Moves, back.Creature.Moves);
        Assert.Equal([(ushort)Move.Surf], back.LearnedMoves);
    }

    [Fact]
    public void ACreatureNeverLeavesWithoutAMove()
    {
        var original = Specimen.Of(Black, (ushort)Species.Pikachu);
        original.SetMoves([(ushort)Move.VoltSwitch]);
        Assert.NotEqual(0, Travel.Depart(original, Emerald).Copy.MoveCount);
    }

    [Fact]
    public void AnObjectThatTheGameDoesNotHaveStaysHome()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Pikachu);
        original.HeldItem = 287; // Choice Scarf
        var departure = Travel.Depart(original, Emerald);
        Assert.True(departure.ItemStays);
        Assert.Equal(0, departure.Copy.HeldItem);
        Assert.Equal(287, Travel.Carry(departure.Copy, departure.Copy.Clone(), original, departure.ItemStays).Creature.HeldItem);

        var after = departure.Copy.Clone();
        after.HeldItem = 200; // Leftovers
        var back = Travel.Carry(departure.Copy, after, original, departure.ItemStays);
        Assert.Equal(287, back.Creature.HeldItem);
        Assert.True(back.ItemStays);
    }

    [Fact]
    public void AnObjectTravelsUnderTheNumberOfEachGame()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Pikachu);
        original.HeldItem = 234; // Leftovers
        var copy = Travel.Depart(original, Emerald).Copy;
        Assert.Equal(200, copy.HeldItem);
        var after = copy.Clone();
        after.HeldItem = 0;
        Assert.Equal(0, Travel.Carry(copy, after, original, itemsApart: false).Creature.HeldItem);
    }

    [Fact]
    public void AnEvolutionComesBack()
    {
        var original = Specimen.Of(Black, (ushort)Species.Charmander);
        var copy = Travel.Depart(original, Emerald).Copy;
        var after = copy.Clone();
        Travel.Evolve(after, (ushort)Species.Charmeleon, 0);
        var back = Travel.Carry(copy, after, original, itemsApart: false).Creature;
        Assert.Equal((ushort)Species.Charmeleon, back.Species);
        Assert.Equal(5, back.Format);
        Assert.Equal(original.PID, back.PID);
    }

    [Theory]
    [InlineData(true)]
    [InlineData(false)]
    public void AnEvolutionUsesTheItemOnce(bool atHome)
    {
        const int metalCoat = 233;
        var original = Specimen.Of(Platinum, (ushort)Species.Scyther);
        original.HeldItem = metalCoat;
        var copy = Travel.Depart(original, Black).Copy;
        Assert.Equal(metalCoat, copy.HeldItem);
        PKM evolved, other;
        if (atHome)
        {
            evolved = TradeEvolution.Of(original)!.Apply(original);
            other = Travel.Depart(evolved, Black, new Stay(original, copy, ItemStays: false)).Copy;
        }
        else
        {
            evolved = TradeEvolution.Of(copy)!.Apply(copy);
            other = Travel.Carry(copy, evolved, original, itemsApart: false).Creature;
        }
        Assert.All([evolved, other], one => Assert.Equal(((ushort)Species.Scizor, 0), (one.Species, one.HeldItem)));
    }

    [Fact]
    public void ACreatureThatOutgrowsItsGenerationGoesOnInTheNewOne()
    {
        var original = Specimen.Of(Emerald, (ushort)Species.Rhydon);
        var copy = Travel.Depart(original, Platinum).Copy;
        var after = copy.Clone();
        Travel.Evolve(after, (ushort)Species.Rhyperior, 0);
        var back = Travel.Carry(copy, after, original, itemsApart: false).Creature;
        Assert.Equal((ushort)Species.Rhyperior, back.Species);
        Assert.Equal(4, back.Format);
        Assert.Equal(original.PID, back.PID);
        Assert.Equal(original.OriginalTrainerName, back.OriginalTrainerName);
        Assert.Equal(Refusal.Unknown, Travel.Refuse(back, Emerald, Alphabet.Western));
    }

    [Fact]
    public void ANewNameComesBack()
    {
        var original = Specimen.Of(Black, (ushort)Species.Pikachu);
        var copy = Travel.Depart(original, Emerald).Copy;
        var after = copy.Clone();
        after.IsNicknamed = true;
        after.Nickname = "Biscuit";
        var back = Travel.Carry(copy, after, original, itemsApart: false).Creature;
        Assert.Equal("Biscuit", back.Nickname);
        Assert.True(back.IsNicknamed);
    }

    [Fact]
    public void ARibbonComesBack()
    {
        var original = Specimen.Of(Black, (ushort)Species.Pikachu);
        var copy = Travel.Depart(original, Emerald).Copy;
        var after = (PK3)copy.Clone();
        after.RibbonEffort = true;
        after.ContestCool = 40;
        var back = Travel.Carry(copy, after, original, itemsApart: false).Creature;
        Assert.True(((PK5)back).RibbonEffort);
        Assert.Equal(40, ((PK5)back).ContestCool);
    }

    [Theory]
    [InlineData("black-white", Species.Snivy, "platinum", Refusal.Unknown)]
    [InlineData("platinum", Species.Turtwig, "emerald", Refusal.Unknown)]
    [InlineData("crystal", Species.Chikorita, "red-blue", Refusal.Unknown)]
    [InlineData("crystal", Species.Pikachu, "emerald", Refusal.Generation)]
    [InlineData("emerald", Species.Pikachu, "crystal", Refusal.Generation)]
    public void AGameRefusesWhatItCannotHave(string from, Species species, string to, object refusal)
    {
        Assert.Equal((Refusal)refusal, Travel.Refuse(Specimen.Of(Game.Of(from), (ushort)species), Game.Of(to), Alphabet.Western));
    }

    [Fact]
    public void TwoAlphabetsDoNotMix()
    {
        var creature = Specimen.Of(Game.Of("crystal"), (ushort)Species.Pikachu);
        Assert.Equal(Refusal.Alphabet, Travel.Refuse(creature, Game.Of("red-blue"), Alphabet.Japanese));
    }

    [Fact]
    public void AnEggStaysInItsGeneration()
    {
        var egg = Specimen.Of(Platinum, (ushort)Species.Pichu);
        egg.IsEgg = true;
        Assert.Equal(Refusal.Egg, Travel.Refuse(egg, Black, Alphabet.Western));
        Assert.Null(Travel.Refuse(egg, Game.Of("heartgold-soulsilver"), Alphabet.Western));
    }

    [Fact]
    public void AHatchedEggComesBackHatched()
    {
        var egg = Specimen.Of(Platinum, (ushort)Species.Pichu);
        egg.IsEgg = true;
        var copy = Travel.Depart(egg, Game.Of("heartgold-soulsilver")).Copy;
        var hatched = Specimen.Of(Game.Of("heartgold-soulsilver"), (ushort)Species.Pichu);
        Assert.Equal(Format.Write(hatched), Format.Write(Travel.Carry(copy, hatched, egg, itemsApart: false).Creature));
    }

    [Fact]
    public void EachStateKeepsItsOwnObject()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Pikachu);
        original.HeldItem = 287; // Choice Scarf
        var last = Travel.Depart(original, Emerald).Copy;
        last.HeldItem = 200; // Leftovers
        var stay = new Stay(original.Clone(), last, ItemStays: true);

        original.HeldItem = 0;
        var again = Travel.Depart(original, Emerald, stay);
        Assert.Equal(200, again.Copy.HeldItem);
        Assert.False(again.ItemStays);

        original.HeldItem = 217; // Quick Claw
        again = Travel.Depart(original, Emerald, stay);
        Assert.Equal(200, again.Copy.HeldItem);
        Assert.True(again.ItemStays);
    }

    [Fact]
    public void TwoObjectsOfTheSameKindAreNotOne()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Pikachu);
        var last = Travel.Depart(original, Emerald).Copy;
        last.HeldItem = 200; // Leftovers
        var stay = new Stay(original.Clone(), last, ItemStays: true);
        original.HeldItem = 234; // Leftovers too, under their number in generation 4
        var departure = Travel.Depart(original, Emerald, stay);
        Assert.Equal(200, departure.Copy.HeldItem);
        Assert.True(departure.ItemStays);

        var after = departure.Copy.Clone();
        after.HeldItem = 0;
        var back = Travel.Carry(departure.Copy, after, original, departure.ItemStays);
        Assert.Equal(234, back.Creature.HeldItem);
        Assert.False(back.ItemStays);
    }

    [Fact]
    public void AnObjectTravelsOnceTheOtherIsGone()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Giratina, form: 1);
        original.HeldItem = 112; // Griseous Orb
        var diamond = Game.Of("diamond-pearl");
        var stay = new Stay(original.Clone(), Travel.Depart(original, diamond).Copy, ItemStays: false);
        original.HeldItem = 234;
        var departure = Travel.Depart(original, diamond, stay);
        Assert.Equal(234, departure.Copy.HeldItem);
        Assert.False(departure.ItemStays);
    }

    [Fact]
    public void AJourneyNeverMakesAnObject()
    {
        // Generation 2 reads an object from this number of generation 1.
        var original = (PK1)Specimen.Of(Game.Of("red-blue"), (ushort)Species.Golbat);
        original.CatchRate = 90;
        Assert.NotEqual(0, original.ConvertToPK2().HeldItem);
        var departure = Travel.Depart(original, Game.Of("crystal"));
        Assert.Equal(0, departure.Copy.HeldItem);

        var after = departure.Copy.Clone();
        Travel.Evolve(after, (ushort)Species.Crobat, 0);
        var back = Travel.Carry(departure.Copy, after, original, departure.ItemStays);
        Assert.Equal((2, 0), (back.Creature.Format, back.Creature.HeldItem));
    }

    [Fact]
    public void AFormFollowsTheObjectThatIsHeld()
    {
        var giratina = Specimen.Of(Platinum, (ushort)Species.Giratina);
        var last = Travel.Depart(giratina, Game.Of("heartgold-soulsilver")).Copy;
        last.HeldItem = 217; // Quick Claw
        var stay = new Stay(giratina.Clone(), last, ItemStays: true);
        giratina.HeldItem = 112; // Griseous Orb
        giratina.Form = 1;
        Assert.Equal(0, Travel.Depart(giratina, Game.Of("heartgold-soulsilver"), stay).Copy.Form);

        var arceus = Specimen.Of(Platinum, (ushort)Species.Arceus, form: 10);
        arceus.HeldItem = 298; // Flame Plate
        var departure = Travel.Depart(arceus, Black);
        // Generation 5 no longer counts the unknown type.
        Assert.Equal(9, departure.Copy.Form);
        var after = departure.Copy.Clone();
        after.HeldItem = 299; // Splash Plate
        after.Form = 10;
        var back = Travel.Carry(departure.Copy, after, arceus, departure.ItemStays).Creature;
        Assert.Equal((299, 11), (back.HeldItem, back.Form));
    }

    [Fact]
    public void AnObjectOfGeneration5DoesNotEnterGeneration4()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Pikachu);
        var copy = Travel.Depart(original, Black).Copy;
        var after = copy.Clone();
        after.HeldItem = 116; // Douse Drive
        var back = Travel.Carry(copy, after, original, itemsApart: false);
        Assert.Equal(0, back.Creature.HeldItem);
        Assert.True(back.ItemStays);
    }

    [Fact]
    public void OutgrowingAGenerationKeepsTheMovesAndTellsTheObject()
    {
        var original = Specimen.Of(Emerald, (ushort)Species.Rhydon);
        original.SetMoves([(ushort)Move.Surf, (ushort)Move.Strength]);
        original.Move1_PPUps = 2;
        original.HeldItem = 121; // A letter
        var departure = Travel.Depart(original, Platinum);
        var after = departure.Copy.Clone();
        Travel.Evolve(after, (ushort)Species.Rhyperior, 0);
        var back = Travel.Carry(departure.Copy, after, original, departure.ItemStays);
        Assert.Equal([(ushort)Move.Surf, (ushort)Move.Strength, 0, 0], back.Creature.Moves);
        Assert.Equal(2, back.Creature.Move1_PPUps);
        Assert.Equal(121, back.LeftItem);
        Assert.False(back.ItemStays);
    }

    [Fact]
    public void AGameStillKnowsACreatureThatOutgrewItsGeneration()
    {
        var original = Specimen.Of(Emerald, (ushort)Species.Magneton);
        var last = Travel.Depart(original, Black).Copy;
        last.SetMoves([(ushort)Move.VoltSwitch]);
        var stay = new Stay(original, last, ItemStays: false);
        var copy = Travel.Depart(original, Platinum).Copy;
        var after = copy.Clone();
        Travel.Evolve(after, (ushort)Species.Magnezone, 0);
        var home = Travel.Carry(copy, after, original, itemsApart: false).Creature;
        var again = Travel.Depart(home, Black, stay).Copy;
        Assert.Equal((ushort)Species.Magnezone, again.Species);
        Assert.Equal((ushort)Move.VoltSwitch, again.Move1);
        Assert.Equal(last.PID, again.PID);
    }

    [Theory]
    [InlineData("platinum", "diamond-pearl", Species.Giratina, 1, 112)]
    [InlineData("platinum", "diamond-pearl", Species.Shaymin, 1, 0)]
    [InlineData("black-2-white-2", "black-white", Species.Thundurus, 1, 0)]
    [InlineData("black-2-white-2", "black-white", Species.Kyurem, 1, 0)]
    public void AFormThatTheGameDoesNotHaveStaysHomeWithItsAbility(string from, string to, Species species, byte form, int item)
    {
        var original = Specimen.Of(Game.Of(from), (ushort)species, form);
        original.HeldItem = item;
        var departure = Travel.Depart(original, Game.Of(to));
        Assert.Equal(0, departure.Copy.Form);
        Assert.Contains(departure.Copy.Ability, Enumerable.Range(0, 2).Select(departure.Copy.PersonalInfo.GetAbilityAtIndex));
        Assert.True(departure.AbilityChanges);
        Assert.Equal(0, departure.Copy.HeldItem);
        var back = Travel.Carry(departure.Copy, departure.Copy.Clone(), original, departure.ItemStays).Creature;
        Assert.Equal(Format.Write(original), Format.Write(back));
    }

    [Fact]
    public void ANewFormComesBack()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Rotom);
        var copy = Travel.Depart(original, Game.Of("heartgold-soulsilver")).Copy;
        var after = copy.Clone();
        after.Form = 3;
        Assert.Equal(3, Travel.Carry(copy, after, original, itemsApart: false).Creature.Form);
    }

    [Fact]
    public void ASpeciesWithMoreMalesCanChangeTheSex()
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Azurill);
        original.PID = (original.PID & ~0xFFu) | 150;
        original.Gender = 1;
        Travel.Evolve(original, (ushort)Species.Marill, 0);
        Assert.Equal(0, original.Gender);
    }

    [Fact]
    public void AnAzurillBecomesTheSameMarillEverywhere()
    {
        for (var seed = 0; seed < 100; seed++)
        {
            var original = Specimen.Of(Black, (ushort)Species.Azurill, seed: seed);
            var copy = Travel.Depart(original, Emerald).Copy;
            var after = copy.Clone();
            Travel.Evolve(after, (ushort)Species.Marill, 0);
            Assert.Equal(after.Gender, Travel.Carry(copy, after, original, itemsApart: false).Creature.Gender);
        }
    }

    [Theory]
    [InlineData("red-blue", LanguageID.French, Species.Machoke, "MACKOGNEUR")]
    [InlineData("crystal", LanguageID.French, Species.Haunter, "ECTOPLASMA")]
    [InlineData("crystal", LanguageID.German, Species.Machoke, "MACHOMEI")]
    public void AnEvolutionIsNamedInTheLanguageOfTheCreature(string game, LanguageID language, Species species, string name)
    {
        var creature = (GBPKM)Specimen.Of(Game.Of(game), (ushort)species);
        creature.SetNotNicknamed((int)language);
        Assert.Equal(name, TradeEvolution.Of(creature)!.Apply(creature).Nickname);
    }

    [Theory]
    [InlineData("한국", "??")]
    [InlineData("A★B", "A?B")]
    public void ATrainerWhoseNameCannotBeWrittenIsTold(string name, string written)
    {
        var original = Specimen.Of(Platinum, (ushort)Species.Pikachu);
        original.OriginalTrainerName = name;
        var departure = Travel.Depart(original, Emerald);
        Assert.True(departure.TrainerChanges);
        Assert.Equal(written, departure.Copy.OriginalTrainerName);
    }

    [Fact]
    public void MoreUsesOfAMoveComeBack()
    {
        var original = Specimen.Of(Black, (ushort)Species.Pikachu);
        original.SetMoves([(ushort)Move.Thunderbolt, (ushort)Move.VoltSwitch]);
        var copy = Travel.Depart(original, Emerald).Copy;
        var after = copy.Clone();
        after.Move1_PPUps = 3;
        var back = Travel.Carry(copy, after, original, itemsApart: false).Creature;
        Assert.Equal(3, back.Move1_PPUps);
        Assert.Equal(0, back.Move2_PPUps);
    }

    [Fact]
    public void ShinyCreaturesStayShiny()
    {
        for (ushort species = 1; species <= 386; species++)
        {
            for (var seed = 0; seed < 10; seed++)
            {
                var original = Shiny(species, 0, seed);
                Assert.Null(Travel.Refuse(original, Emerald, Alphabet.Western));
                var copy = Travel.Depart(original, Emerald).Copy;
                Assert.True(copy.IsShiny);
                Assert.Equal(original.Nature, copy.Nature);
                Assert.Equal(original.Gender, copy.Gender);
            }
        }
    }

    [Fact]
    public void AShinyLetterArrivesOrIsRefused()
    {
        var refused = 0;
        for (byte letter = 0; letter < 28; letter++)
        {
            for (var seed = 0; seed < 20; seed++)
            {
                var original = Shiny((ushort)Species.Unown, letter, seed);
                if (Travel.Refuse(original, Emerald, Alphabet.Western) is { } refusal)
                {
                    Assert.Equal(Refusal.Look, refusal);
                    refused++;
                    continue;
                }
                var copy = Travel.Depart(original, Emerald).Copy;
                Assert.True(copy.IsShiny);
                Assert.Equal(letter, copy.Form);
                Assert.Equal(original.Nature, copy.Nature);
            }
        }
        Assert.InRange(refused, 0, 5);
    }

    [Fact]
    public void AnImpossibleLookIsRefused()
    {
        var original = Specimen.Of(Black, (ushort)Species.Pikachu);
        original.Gender = 2;
        Assert.Equal(Refusal.Look, Travel.Refuse(original, Emerald, Alphabet.Western));
    }

    private static PKM Shiny(ushort species, byte form, int seed)
    {
        var creature = Specimen.Of(Black, species, form, seed);
        var low = creature.PID & 0xFFFF;
        creature.PID = ((low ^ creature.TID16 ^ creature.SID16) << 16) | low;
        creature.Gender = EntityGender.GetFromPID(species, creature.PID);
        Assert.True(creature.IsShiny);
        return creature;
    }
}
