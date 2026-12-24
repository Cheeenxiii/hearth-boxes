using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>Why a creature cannot have a name.</summary>
internal enum NameRefusal
{
    /// <summary>Its generation cannot write all of it.</summary>
    Characters,

    /// <summary>It came with its name, or may have, and a real game would not have let it change.</summary>
    Fixed,
}

/// <summary>Gives creatures the name that the player wants.</summary>
internal static class Naming
{
    /// <summary>Returns the creature with this name, or with the one it has without the player when it is empty,
    /// in the <paramref name="language"/> of the player if nothing tells its own.</summary>
    public static PKM? Rename(PKM creature, string name, string language, out NameRefusal? refusal)
    {
        if (creature.IsEgg)
            throw new RequestException("an egg has no name");
        refusal = null;
        var renamed = creature.Clone();
        WriteDefault(renamed, creature is GBPKM old ? LanguageOf(old, language) : creature.Language);
        if (name.Length > 0 && !IsSame(name, renamed.Nickname) && !TryWrite(renamed, name))
        {
            refusal = NameRefusal.Characters;
            return null;
        }
        renamed.RefreshChecksum();
        // Nothing tells whether one that was given at an event came with its name: in case it did, it keeps it.
        var isFixed = Checkup.Of(creature).Verdict switch
        {
            Verdict.Possible => !Checkup.IsPossible(renamed),
            Verdict.Unsure => renamed.Nickname != creature.Nickname,
            _ => false,
        };
        if (isFixed)
        {
            refusal = NameRefusal.Fixed;
            return null;
        }
        return renamed;
    }

    /// <summary>
    /// Gives a creature the name that it has without the player: that of its species, or the one it was traded with. It is
    /// in this language in generations 1 and 2: the later ones tell their own.
    /// </summary>
    public static void WriteDefault(PKM creature, int language)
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
        Clear(creature);
        creature.IsNicknamed = true;
        // Each generation has one apostrophe. PKHeX.Core can write the other, but the games show something else.
        creature.Nickname = creature.Format <= 2 ? name.Replace('\'', '’') : name.Replace('’', '\'');
        return IsSame(creature.Nickname, name);
    }

    /// <summary>Whether the player reads the same name, whichever apostrophe it has.</summary>
    public static bool IsSame(string one, string other) => one.Replace('’', '\'') == other.Replace('’', '\'');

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
