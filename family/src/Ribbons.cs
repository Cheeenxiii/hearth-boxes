using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>The ribbons, which a creature only ever gains.</summary>
internal static class Ribbons
{
    private readonly record struct Ribbon(Func<PKM, bool> Has, Action<PKM> Give);

    /// <summary>A contest of generation 3, which that generation counts and the next ones tick rank by rank.</summary>
    private readonly record struct Contest(
        Func<IRibbonSetOnly3, byte> Rank,
        Action<IRibbonSetOnly3, byte> SetRank,
        Func<IRibbonSetUnique4, bool[]> Ranks,
        Action<IRibbonSetUnique4, int> SetRanks);

    public static void Carry(PKM before, PKM after, PKM onto)
    {
        foreach (var ribbon in All)
        {
            if (ribbon.Has(after) && !ribbon.Has(before))
                ribbon.Give(onto);
        }
        foreach (var contest in Contests)
        {
            var rank = RankOf(contest, after);
            if (rank > RankOf(contest, before) && rank > RankOf(contest, onto))
                SetRank(contest, onto, rank);
        }
    }

    /// <summary>Gives all the ribbons of one creature to another, as far as its generation knows them.</summary>
    public static void Copy(PKM from, PKM to)
    {
        foreach (var ribbon in All.Where(ribbon => ribbon.Has(from)))
            ribbon.Give(to);
        foreach (var contest in Contests)
            SetRank(contest, to, RankOf(contest, from));
    }

    private static int RankOf(Contest contest, PKM creature) => creature switch
    {
        IRibbonSetOnly3 counted => contest.Rank(counted),
        IRibbonSetUnique4 ticked => Array.LastIndexOf(contest.Ranks(ticked), true) + 1,
        _ => 0,
    };

    private static void SetRank(Contest contest, PKM creature, int rank)
    {
        if (creature is IRibbonSetOnly3 counted)
            contest.SetRank(counted, (byte)rank);
        else if (creature is IRibbonSetUnique4 ticked)
            contest.SetRanks(ticked, rank);
    }

    private static Ribbon Of<T>(Func<T, bool> has, Action<T> give) where T : class => new(
        creature => creature is T set && has(set),
        creature =>
        {
            if (creature is T set)
                give(set);
        });

    private static readonly Contest[] Contests =
    [
        new(r => r.RibbonCountG3Cool, (r, n) => r.RibbonCountG3Cool = n,
            r => [r.RibbonG3Cool, r.RibbonG3CoolSuper, r.RibbonG3CoolHyper, r.RibbonG3CoolMaster],
            (r, n) => (r.RibbonG3Cool, r.RibbonG3CoolSuper, r.RibbonG3CoolHyper, r.RibbonG3CoolMaster) = (n > 0, n > 1, n > 2, n > 3)),
        new(r => r.RibbonCountG3Beauty, (r, n) => r.RibbonCountG3Beauty = n,
            r => [r.RibbonG3Beauty, r.RibbonG3BeautySuper, r.RibbonG3BeautyHyper, r.RibbonG3BeautyMaster],
            (r, n) => (r.RibbonG3Beauty, r.RibbonG3BeautySuper, r.RibbonG3BeautyHyper, r.RibbonG3BeautyMaster) = (n > 0, n > 1, n > 2, n > 3)),
        new(r => r.RibbonCountG3Cute, (r, n) => r.RibbonCountG3Cute = n,
            r => [r.RibbonG3Cute, r.RibbonG3CuteSuper, r.RibbonG3CuteHyper, r.RibbonG3CuteMaster],
            (r, n) => (r.RibbonG3Cute, r.RibbonG3CuteSuper, r.RibbonG3CuteHyper, r.RibbonG3CuteMaster) = (n > 0, n > 1, n > 2, n > 3)),
        new(r => r.RibbonCountG3Smart, (r, n) => r.RibbonCountG3Smart = n,
            r => [r.RibbonG3Smart, r.RibbonG3SmartSuper, r.RibbonG3SmartHyper, r.RibbonG3SmartMaster],
            (r, n) => (r.RibbonG3Smart, r.RibbonG3SmartSuper, r.RibbonG3SmartHyper, r.RibbonG3SmartMaster) = (n > 0, n > 1, n > 2, n > 3)),
        new(r => r.RibbonCountG3Tough, (r, n) => r.RibbonCountG3Tough = n,
            r => [r.RibbonG3Tough, r.RibbonG3ToughSuper, r.RibbonG3ToughHyper, r.RibbonG3ToughMaster],
            (r, n) => (r.RibbonG3Tough, r.RibbonG3ToughSuper, r.RibbonG3ToughHyper, r.RibbonG3ToughMaster) = (n > 0, n > 1, n > 2, n > 3)),
    ];

    private static readonly Ribbon[] All =
    [
        Of<IRibbonSetUnique3>(r => r.RibbonWinning, r => r.RibbonWinning = true),
        Of<IRibbonSetUnique3>(r => r.RibbonVictory, r => r.RibbonVictory = true),
        Of<IRibbonSetCommon3>(r => r.RibbonChampionG3, r => r.RibbonChampionG3 = true),
        Of<IRibbonSetCommon3>(r => r.RibbonArtist, r => r.RibbonArtist = true),
        Of<IRibbonSetCommon3>(r => r.RibbonEffort, r => r.RibbonEffort = true),
        Of<IRibbonSetEvent3>(r => r.RibbonEarth, r => r.RibbonEarth = true),
        Of<IRibbonSetEvent3>(r => r.RibbonNational, r => r.RibbonNational = true),
        Of<IRibbonSetEvent3>(r => r.RibbonCountry, r => r.RibbonCountry = true),
        Of<IRibbonSetEvent3>(r => r.RibbonWorld, r => r.RibbonWorld = true),
        Of<IRibbonSetEvent3>(r => r.RibbonChampionBattle, r => r.RibbonChampionBattle = true),
        Of<IRibbonSetEvent3>(r => r.RibbonChampionRegional, r => r.RibbonChampionRegional = true),
        Of<IRibbonSetEvent3>(r => r.RibbonChampionNational, r => r.RibbonChampionNational = true),
        Of<IRibbonSetUnique4>(r => r.RibbonAbility, r => r.RibbonAbility = true),
        Of<IRibbonSetUnique4>(r => r.RibbonAbilityGreat, r => r.RibbonAbilityGreat = true),
        Of<IRibbonSetUnique4>(r => r.RibbonAbilityDouble, r => r.RibbonAbilityDouble = true),
        Of<IRibbonSetUnique4>(r => r.RibbonAbilityMulti, r => r.RibbonAbilityMulti = true),
        Of<IRibbonSetUnique4>(r => r.RibbonAbilityPair, r => r.RibbonAbilityPair = true),
        Of<IRibbonSetUnique4>(r => r.RibbonAbilityWorld, r => r.RibbonAbilityWorld = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4Cool, r => r.RibbonG4Cool = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4CoolGreat, r => r.RibbonG4CoolGreat = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4CoolUltra, r => r.RibbonG4CoolUltra = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4CoolMaster, r => r.RibbonG4CoolMaster = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4Beauty, r => r.RibbonG4Beauty = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4BeautyGreat, r => r.RibbonG4BeautyGreat = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4BeautyUltra, r => r.RibbonG4BeautyUltra = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4BeautyMaster, r => r.RibbonG4BeautyMaster = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4Cute, r => r.RibbonG4Cute = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4CuteGreat, r => r.RibbonG4CuteGreat = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4CuteUltra, r => r.RibbonG4CuteUltra = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4CuteMaster, r => r.RibbonG4CuteMaster = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4Smart, r => r.RibbonG4Smart = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4SmartGreat, r => r.RibbonG4SmartGreat = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4SmartUltra, r => r.RibbonG4SmartUltra = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4SmartMaster, r => r.RibbonG4SmartMaster = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4Tough, r => r.RibbonG4Tough = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4ToughGreat, r => r.RibbonG4ToughGreat = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4ToughUltra, r => r.RibbonG4ToughUltra = true),
        Of<IRibbonSetUnique4>(r => r.RibbonG4ToughMaster, r => r.RibbonG4ToughMaster = true),
        Of<IRibbonSetCommon4>(r => r.RibbonChampionSinnoh, r => r.RibbonChampionSinnoh = true),
        Of<IRibbonSetCommon4>(r => r.RibbonAlert, r => r.RibbonAlert = true),
        Of<IRibbonSetCommon4>(r => r.RibbonShock, r => r.RibbonShock = true),
        Of<IRibbonSetCommon4>(r => r.RibbonDowncast, r => r.RibbonDowncast = true),
        Of<IRibbonSetCommon4>(r => r.RibbonCareless, r => r.RibbonCareless = true),
        Of<IRibbonSetCommon4>(r => r.RibbonRelax, r => r.RibbonRelax = true),
        Of<IRibbonSetCommon4>(r => r.RibbonSnooze, r => r.RibbonSnooze = true),
        Of<IRibbonSetCommon4>(r => r.RibbonSmile, r => r.RibbonSmile = true),
        Of<IRibbonSetCommon4>(r => r.RibbonGorgeous, r => r.RibbonGorgeous = true),
        Of<IRibbonSetCommon4>(r => r.RibbonRoyal, r => r.RibbonRoyal = true),
        Of<IRibbonSetCommon4>(r => r.RibbonGorgeousRoyal, r => r.RibbonGorgeousRoyal = true),
        Of<IRibbonSetCommon4>(r => r.RibbonFootprint, r => r.RibbonFootprint = true),
        Of<IRibbonSetCommon4>(r => r.RibbonRecord, r => r.RibbonRecord = true),
        Of<IRibbonSetCommon4>(r => r.RibbonLegend, r => r.RibbonLegend = true),
        Of<IRibbonSetEvent4>(r => r.RibbonClassic, r => r.RibbonClassic = true),
        Of<IRibbonSetEvent4>(r => r.RibbonWishing, r => r.RibbonWishing = true),
        Of<IRibbonSetEvent4>(r => r.RibbonPremier, r => r.RibbonPremier = true),
        Of<IRibbonSetEvent4>(r => r.RibbonEvent, r => r.RibbonEvent = true),
        Of<IRibbonSetEvent4>(r => r.RibbonBirthday, r => r.RibbonBirthday = true),
        Of<IRibbonSetEvent4>(r => r.RibbonSpecial, r => r.RibbonSpecial = true),
        Of<IRibbonSetEvent4>(r => r.RibbonChampionWorld, r => r.RibbonChampionWorld = true),
        Of<IRibbonSetEvent4>(r => r.RibbonSouvenir, r => r.RibbonSouvenir = true),
    ];
}
