using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;

// Beside facts about the games, PKHeX.Core holds a few things that were made or written for them. They are not ours to
// give out. This writes a copy of the library where these resources are empty: it starts as before and knows none.
string[] taken =
[
    // The creatures given at events, as the files that the games received.
    ".legality.mgdb.",
    // Sentences: what a creature remembers, its character, its training, its snacks, the tasks about it
    // and the titles of gifts.
    ".text.memories.",
    ".text_Character_",
    ".text_SuperTraining_",
    ".text_Pokeblock_",
    ".text.game.research_la.",
    ".text.wondercard.",
    // The words that the games refuse.
    ".text.badwords.",
    // Notes about the progress of a game, some of which are names from its code.
    ".text.script.",
];
// The gifts of the first two generations are not such files: PKHeX.Core has a few facts about each.
string[] kept = ["event1.pkl", "event2.pkl"];
var (from, to) = (args[0], args[1]);
var library = File.ReadAllBytes(from);
using var reader = new PEReader(new MemoryStream(library));
var metadata = reader.GetMetadataReader();
var headers = reader.PEHeaders;
if (!headers.TryGetDirectoryOffset(headers.CorHeader!.ResourcesDirectory, out var resources))
    throw new InvalidDataException("the library has no resources");
var all = metadata.ManifestResources.Select(metadata.GetManifestResource)
    .ToDictionary(resource => metadata.GetString(resource.Name), resource => resources + (int)resource.Offset);
foreach (var part in taken)
{
    var names = all.Keys.Where(name => name.Contains(part, StringComparison.Ordinal) && !kept.Any(name.EndsWith)).ToArray();
    if (names.Length == 0)
        throw new InvalidDataException($"the library does not hold {part} where it used to");
    foreach (var at in names.Select(name => all[name]))
    {
        // Its length, then its content.
        var length = BinaryPrimitives.ReadInt32LittleEndian(library.AsSpan(at));
        library.AsSpan(at, sizeof(int) + length).Clear();
    }
}
File.WriteAllBytes(to, library);
