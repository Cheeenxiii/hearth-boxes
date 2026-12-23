using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

public class TravelTests
{
    /// <summary>Every pair of games between which a creature can travel.</summary>
    public static TheoryData<string, string> Trips
    {
        get
        {
            var trips = new TheoryData<string, string>();
            foreach (var from in Game.All)
            {
                foreach (var to in Game.All)
                {
                    if (from != to && from.Generation <= 2 == to.Generation <= 2)
                        trips.Add(from.Id, to.Id);
                }
            }
            return trips;
        }
    }

    [Theory, MemberData(nameof(Trips))]
    public void ACopyIsTheSameCreature(string from, string to)
    {
        var game = Game.Of(to);
        foreach (var original in Travellers(Game.Of(from), game))
        {
            var before = Format.Write(original);
            var copy = Travel.Depart(original, game).Copy;
            Assert.Equal(before, Format.Write(original));
            Assert.Equal(Traits(original, copy), Traits(copy, original));
            Assert.True(copy.Valid, Who(original));
            Assert.Equal(Format.Write(copy), Format.Write(Format.Read(game.Generation, Format.Write(copy))));
        }
    }

    [Theory, MemberData(nameof(Trips))]
    public void AJourneyWithoutEventChangesNothing(string from, string to)
    {
        foreach (var original in Travellers(Game.Of(from), Game.Of(to)))
        {
            var copy = Travel.Depart(original, Game.Of(to)).Copy;
            var back = Travel.Carry(copy, copy.Clone(), original, itemsApart: false);
            Assert.Equal(Format.Write(original), Format.Write(back.Creature));
            Assert.Empty(back.LearnedMoves);
            Assert.False(back.ItemStays);
        }
    }

    [Theory, MemberData(nameof(Trips))]
    public void WhatWasLivedComesBackAndNothingElse(string from, string to)
    {
        foreach (var original in Travellers(Game.Of(from), Game.Of(to)))
        {
            var copy = Travel.Depart(original, Game.Of(to)).Copy;
            var after = copy.Clone();
            after.CurrentLevel += 3;
            after.SetEV(1, after.GetEV(1) + 20);
            after.OriginalTrainerFriendship += 30;
            var back = Travel.Carry(copy, after, original, itemsApart: false).Creature;

            var expected = original.Clone();
            expected.EXP = after.EXP;
            expected.SetEV(1, original.GetEV(1) + 20);
            expected.OriginalTrainerFriendship = (byte)(original.OriginalTrainerFriendship + after.OriginalTrainerFriendship - copy.OriginalTrainerFriendship);
            Assert.Equal(Format.Write(expected), Format.Write(back));
        }
    }

    private static IEnumerable<PKM> Travellers(Game from, Game to)
    {
        for (ushort species = 1; species <= from.Creatures.MaxSpeciesID; species++)
        {
            var forms = Math.Max((byte)1, species == (int)Species.Unown && from.Generation == 3 ? (byte)28 : from.Creatures[species].FormCount);
            for (byte form = 0; form < forms; form++)
            {
                if (!from.Knows(species, form))
                    continue;
                var creature = Specimen.Of(from, species, form);
                if (Travel.Refuse(creature, to, Alphabet.Western) is null)
                    yield return creature;
                else
                    // The Pichu of an event is the only creature that does not leave its games.
                    Assert.True(!to.Knows(species, 0) || (species, form) == ((int)Species.Pichu, 1), Who(creature));
            }
        }
    }

    /// <summary>What makes a creature this one, in the terms that both generations have.</summary>
    private static string Traits(PKM creature, PKM other)
    {
        var modern = creature.Format >= 3 && other.Format >= 3;
        return string.Join(' ',
            creature.Species, creature.EXP, creature.TID16, creature.IsShiny, creature.Gender,
            creature.OriginalTrainerName, creature.IsNicknamed ? creature.Nickname : "-",
            string.Join(',', Enumerable.Range(0, 6).Select(creature.GetIV)), string.Join(',', Enumerable.Range(0, 6).Select(creature.GetEV)),
            modern ? $"{creature.SID16} {creature.Nature} {creature.Language} {creature.Ball}" : "",
            // The game decides the form of a Deoxys in generation 3.
            creature.Species == (int)Species.Unown ? creature.Form : 0);
    }

    private static string Who(PKM creature) => $"{creature.Species}-{creature.Form}";
}
