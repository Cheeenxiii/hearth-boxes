using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>A game, or a pair of twins whose saves do not always tell which one wrote them.</summary>
internal sealed record Game(string Id, int Generation, GameVersion Version, GameVersion[] Twins, IPersonalTable Creatures)
{
    private const int GriseousOrb = 112;

    public static readonly Game[] All =
    [
        new("red-blue", 1, GameVersion.RB, [GameVersion.RD, GameVersion.BU, GameVersion.GN], PersonalTable.RB),
        new("yellow", 1, GameVersion.YW, [GameVersion.YW], PersonalTable.Y),
        new("gold-silver", 2, GameVersion.GS, [GameVersion.GD, GameVersion.SI], PersonalTable.GS),
        new("crystal", 2, GameVersion.C, [GameVersion.C], PersonalTable.C),
        new("ruby-sapphire", 3, GameVersion.RS, [GameVersion.R, GameVersion.S], PersonalTable.RS),
        new("emerald", 3, GameVersion.E, [GameVersion.E], PersonalTable.E),
        new("firered-leafgreen", 3, GameVersion.FRLG, [GameVersion.FR, GameVersion.LG], PersonalTable.FR),
        new("diamond-pearl", 4, GameVersion.DP, [GameVersion.D, GameVersion.P], PersonalTable.DP),
        new("platinum", 4, GameVersion.Pt, [GameVersion.Pt], PersonalTable.Pt),
        new("heartgold-soulsilver", 4, GameVersion.HGSS, [GameVersion.HG, GameVersion.SS], PersonalTable.HGSS),
        new("black-white", 5, GameVersion.BW, [GameVersion.B, GameVersion.W], PersonalTable.BW),
        new("black-2-white-2", 5, GameVersion.B2W2, [GameVersion.B2, GameVersion.W2], PersonalTable.B2W2),
    ];

    public static Game Of(string id) =>
        All.FirstOrDefault(game => game.Id == id) ?? throw new RequestException($"unknown game {id}");

    public static Game? Of(GameVersion version) =>
        All.FirstOrDefault(game => game.Version == version || game.Twins.Contains(version));

    /// <summary>Whether a creature can hold this object in this game. The Griseous Orb came after Diamond and Pearl.</summary>
    public bool Holds(int item) =>
        ItemRestrictions.IsHeldItemAllowed(item, Format.Blank(Generation).Context) && !(Version == GameVersion.DP && item == GriseousOrb);

    public bool Knows(ushort species, byte form) => Creatures.IsPresentInGame(species, form);
}
