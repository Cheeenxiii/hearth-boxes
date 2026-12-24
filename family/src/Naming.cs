using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>Why a creature cannot have a name.</summary>
internal enum NameRefusal
{
    /// <summary>Its generation cannot write all of it.</summary>
    Characters,

    /// <summary>It came with its name, and a real game would not have let it change.</summary>
    Fixed,
}

/// <summary>Gives creatures the name that the player wants.</summary>
internal static class Naming
{
    /// <summary>Returns the creature with this name, or with that of its species when it is empty,
    /// in the <paramref name="language"/> of the player if nothing tells its own.</summary>
    public static PKM? Rename(PKM creature, string name, string language, out NameRefusal? refusal)
    {
        if (creature.IsEgg)
            throw new RequestException("an egg has no name");
        refusal = null;
        var renamed = creature.Clone();
        WriteSpecies(renamed, creature is GBPKM old ? LanguageOf(old, language) : creature.Language);
        if (name.Length > 0 && name != renamed.Nickname && !TryWrite(renamed, name))
        {
            refusal = NameRefusal.Characters;
            return null;
        }
        renamed.RefreshChecksum();
        if (Checkup.IsPossible(creature) && !Checkup.IsPossible(renamed))
        {
            refusal = NameRefusal.Fixed;
            return null;
        }
        return renamed;
    }

    /// <summary>
    /// Gives a creature the name of its species, in this language in generations 1 and 2: the later ones tell their own.
    /// </summary>
    public static void WriteSpecies(PKM creature, int language)
    {
        Clear(creature);
        if (creature is GBPKM old)
            old.SetNotNicknamed(language);
        else
            creature.SetDefaultNickname();
    }

    /// <summary>Gives a creature a name. False when its generation cannot write all of it: another one has to be written.</summary>
    public static bool TryWrite(PKM creature, string name)
    {
        // The generations do not all have the same apostrophe.
        foreach (var written in new[] { name, name.Replace('\'', '’'), name.Replace('’', '\'') })
        {
            Clear(creature);
            creature.IsNicknamed = true;
            creature.Nickname = written;
            if (creature.Nickname == written)
                return true;
        }
        return false;
    }

    /// <summary>PKHeX.Core leaves the end of a longer name after a shorter one, which generation 3 does not.</summary>
    private static void Clear(PKM creature)
    {
        if (creature is G3PKM)
            creature.NicknameTrash.Fill(StringConverter3.TerminatorByte);
    }

    /// <summary>
    /// The first two generations only tell it through the name of the species, which one that has another name lost.
    /// </summary>
    private static int LanguageOf(GBPKM creature, string preferred) =>
        creature.Language is > 0 and var known ? known : Language.GetLanguageValue(preferred) switch
        {
            LanguageID.French or LanguageID.German or LanguageID.Italian or LanguageID.Spanish => (int)Language.GetLanguageValue(preferred),
            _ => (int)LanguageID.English,
        };
}
