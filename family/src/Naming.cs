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
        var renamed = creature.Clone();
        if (renamed is GBPKM old)
            old.SetNotNicknamed(LanguageOf(old, language));
        else
            renamed.SetDefaultNickname();
        if (name.Length > 0 && name != renamed.Nickname)
        {
            renamed.IsNicknamed = true;
            renamed.Nickname = name;
            if (renamed.Nickname != name)
            {
                refusal = NameRefusal.Characters;
                return null;
            }
        }
        renamed.RefreshChecksum();
        refusal = new LegalityAnalysis(creature).Valid && !new LegalityAnalysis(renamed).Valid ? NameRefusal.Fixed : null;
        return refusal is null ? renamed : null;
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
