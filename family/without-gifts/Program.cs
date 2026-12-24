using System.Buffers.Binary;
using System.Reflection.Metadata;
using System.Reflection.PortableExecutable;

// PKHeX.Core holds the creatures that were given at events, as the files that the games received. They are not ours to
// give out. This writes a copy of the library where these resources are empty: it starts as before and knows none.
const string gifts = ".legality.mgdb.";
// Those of the first two generations are not such files: PKHeX.Core has a few facts about each.
string[] kept = ["event1.pkl", "event2.pkl"];
var (from, to) = (args[0], args[1]);
var library = File.ReadAllBytes(from);
using var reader = new PEReader(new MemoryStream(library));
var metadata = reader.GetMetadataReader();
var headers = reader.PEHeaders;
if (!headers.TryGetDirectoryOffset(headers.CorHeader!.ResourcesDirectory, out var resources))
    throw new InvalidDataException("the library has no resources");
var emptied = 0;
foreach (var resource in metadata.ManifestResources.Select(metadata.GetManifestResource))
{
    var name = metadata.GetString(resource.Name);
    if (!name.Contains(gifts, StringComparison.Ordinal) || kept.Any(name.EndsWith))
        continue;
    // Its length, then its content.
    var at = resources + (int)resource.Offset;
    var length = BinaryPrimitives.ReadInt32LittleEndian(library.AsSpan(at));
    library.AsSpan(at, sizeof(int) + length).Clear();
    emptied++;
}
if (emptied == 0)
    throw new InvalidDataException("the library does not hold the gifts where it used to");
File.WriteAllBytes(to, library);
