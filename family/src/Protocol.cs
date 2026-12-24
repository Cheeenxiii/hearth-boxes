using System.Text.Json;
using System.Text.Json.Serialization;

namespace Hearth.Boxes.Family;

// The messages of docs/protocol.md. Each line of the input is a request, and each line of the output its answer.

[JsonPolymorphic(TypeDiscriminatorPropertyName = "do")]
[JsonDerivedType(typeof(GamesRequest), "games")]
[JsonDerivedType(typeof(OpenRequest), "open")]
[JsonDerivedType(typeof(DescribeRequest), "describe")]
[JsonDerivedType(typeof(DepartRequest), "depart")]
[JsonDerivedType(typeof(CarryRequest), "carry")]
[JsonDerivedType(typeof(EvolveRequest), "evolve")]
[JsonDerivedType(typeof(EditRequest), "edit")]
[JsonDerivedType(typeof(MovesRequest), "moves")]
[JsonDerivedType(typeof(TeachRequest), "teach")]
[JsonDerivedType(typeof(RestoreRequest), "restore")]
[JsonDerivedType(typeof(RenameRequest), "rename")]
[JsonDerivedType(typeof(WriteRequest), "write")]
[JsonDerivedType(typeof(PicturesRequest), "pictures")]
internal abstract record Request;

/// <summary>A creature, as the games of its generation write it.</summary>
internal sealed record Creature(int Generation, byte[] Bytes);

internal sealed record GamesRequest : Request;

internal sealed record OpenRequest(byte[] Save, string Language) : Request;

internal sealed record DescribeRequest(Creature Creature, string Language) : Request;

/// <summary>
/// Makes the copy of <paramref name="Original"/> that goes to a game. If it was there before, <paramref name="Last"/>
/// tells how both were when it came back, so that the game finds it as it left it.
/// </summary>
internal sealed record DepartRequest(Creature Original, string Game, Alphabet Alphabet, Visit? Last = null) : Request;

internal sealed record Visit(Creature Original, Creature Copy, bool ItemStays);

/// <summary>Carries what changed between the copy that left and the one that comes back onto the original.</summary>
internal sealed record CarryRequest(Creature Original, Creature Left, Creature Back, bool ItemStayed) : Request;

internal sealed record EvolveRequest(Creature Creature) : Request;

/// <summary>An empty name gives the creature back that of its species.</summary>
internal sealed record RenameRequest(Creature Creature, string Name, string Language) : Request;

internal sealed record EditRequest(Creature Creature, Trait Trait, int By, int Stat = 0) : Request;

internal sealed record MovesRequest(Creature Creature, string Language) : Request;

internal sealed record TeachRequest(Creature Creature, int Slot, ushort Move) : Request;

internal sealed record RestoreRequest(Creature Creature, Creature Former) : Request;

internal sealed record WriteRequest(byte[] Save, BoxContent[] Boxes) : Request;

/// <summary>Reads the pictures of a game, whose path is given, into a folder.</summary>
internal sealed record PicturesRequest(string Game, string Folder) : Request;

internal sealed record BoxContent(int Box, Creature?[] Slots);

internal sealed record Answer
{
    public string? Error { get; init; }

    public GameEntry[]? Games { get; init; }

    public Book? Book { get; init; }

    public Description? Description { get; init; }

    public DepartureEntry? Departure { get; init; }

    public Refusal? Refusal { get; init; }

    public ReturnEntry? Return { get; init; }

    /// <summary>Absent when a trade would not start any evolution.</summary>
    public Creature? Evolved { get; init; }

    /// <summary>Absent when no creature can be like this.</summary>
    public Creature? Edited { get; init; }

    public MoveEntry[]? Moves { get; init; }

    public Creature? Renamed { get; init; }

    public NameRefusal? NameRefusal { get; init; }

    public byte[]? Save { get; init; }

    /// <summary>How many there are.</summary>
    public int? Pictures { get; init; }
}

internal sealed record MoveEntry(int Number, string Name, string Type);

internal sealed record GameEntry(string Id, int Generation);

internal sealed record Book(
    string Game,
    int Generation,
    string Playthrough,
    Alphabet Alphabet,
    bool Intact,
    string Trainer,
    int PlayedMinutes,
    int Seen,
    int BoxSize,
    BoxEntry[] Boxes);

internal sealed record BoxEntry(string Name, Slot?[] Slots);

/// <summary>A slot that is not empty. It has neither field when what it holds is not readable.</summary>
internal sealed record Slot(Creature? Creature = null, Description? Description = null);

internal sealed record DepartureEntry(
    Creature Copy,
    ushort[] LostMoves,
    bool ItemStays,
    bool AbilityChanges,
    bool NicknameStays,
    bool TrainerChanges);

internal sealed record ReturnEntry(Creature Creature, ushort[] LearnedMoves, bool ItemStays, int? LeftItem, bool Earlier);

/// <summary>What the player reads about a creature, in their language.</summary>
internal sealed record Description(
    string Identity,
    int Number,
    int Form,
    string Species,
    string? Nickname,
    int Level,
    string[] Types,
    string? Gender,
    string? Nature,
    string? Ability,
    string? Item,
    bool Shiny,
    bool Egg,
    string? Origin,
    Meeting? Met,
    string Trainer,
    string[] Moves,
    string[] MoveTypes,
    int[] Stats,
    int[] Genes,
    int MaxGene,
    int MaxName,
    int[] Training,
    Checkup Checkup,
    Evolution? Evolution);

/// <summary>What a creature would become in a trade, and the object that this uses.</summary>
internal sealed record Evolution(string Species, int Number, int Form, string? Item);

/// <summary>Where a creature was found or hatched, and at which level.</summary>
internal sealed record Meeting(string Place, int Level);

[JsonSourceGenerationOptions(
    JsonSerializerDefaults.Web,
    DefaultIgnoreCondition = JsonIgnoreCondition.WhenWritingNull,
    UseStringEnumConverter = true,
    RespectNullableAnnotations = true,
    RespectRequiredConstructorParameters = true)]
[JsonSerializable(typeof(Request))]
[JsonSerializable(typeof(Answer))]
internal sealed partial class ProtocolContext : JsonSerializerContext;
