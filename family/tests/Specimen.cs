using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

/// <summary>Creatures made up for the tests, each with a value of its own in every field.</summary>
internal static class Specimen
{
    public static PKM Of(Game game, ushort species, byte form = 0, int seed = 1)
    {
        var random = new Random((species * 1000) + (form * 100) + seed);
        var creature = Format.Blank(game.Generation);
        creature.Species = species;
        if (creature.Format >= 3)
            creature.PID = species == (int)Species.Unown && creature.Format == 3
                ? EntityPID.GetRandomPID(random, species, 2, GameVersion.FR, (Nature)random.Next(25), form, 0)
                : (uint)random.NextInt64(uint.MaxValue);
        creature.TID16 = (ushort)random.Next(1, 65536);
        creature.SID16 = (ushort)random.Next(1, 65536);
        creature.Language = (int)LanguageID.French;
        creature.OriginalTrainerName = "Test";
        for (var stat = 0; stat < 6; stat++)
        {
            creature.SetIV(stat, random.Next(creature.MaxIV + 1));
            creature.SetEV(stat, random.Next(80));
        }
        if (creature.Format >= 4)
        {
            creature.Form = form;
            creature.Gender = EntityGender.GetFromPIDAndRatio(creature.PID, creature.PersonalInfo.Gender);
        }
        if (creature is PK5 modern)
            modern.Nature = (Nature)random.Next(25);
        if (creature.Format is 4 or 5)
            creature.Ability = creature.PersonalInfo.GetAbilityAtIndex(random.Next(2));
        if (creature.Format >= 3)
        {
            creature.Version = game.Twins[0];
            creature.MetLevel = 5;
            creature.MetLocation = 12;
            creature.Ball = (byte)Ball.Great;
        }
        creature.SetDefaultNickname();
        creature.CurrentLevel = (byte)random.Next(20, 80);
        creature.OriginalTrainerFriendship = 100;
        creature.Move1 = (ushort)random.Next(1, 100);
        creature.Move2 = (ushort)random.Next(100, 165);
        creature.HealPP();
        creature.RefreshChecksum();
        return creature;
    }
}
