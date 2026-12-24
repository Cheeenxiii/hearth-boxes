namespace Hearth.Boxes.Family.Pictures;

/// <summary>The picture of a creature in a game.</summary>
internal sealed record Portrait(int Number, int Form, bool Shiny, Picture Picture)
{
    public string FileName => $"{Number}-{Form}{(Shiny ? "-shiny" : "")}.png";
}

/// <summary>Reads the pictures of the creatures in a game of the player. None comes with the program.</summary>
internal static class Gallery
{
    private const int Enlargement = 4;

    /// <summary>Writes every picture of the game in a folder. Returns how many there are.</summary>
    public static int Extract(string game, string folder)
    {
        var bytes = File.ReadAllBytes(game);
        var portraits = FirstGame.Read(bytes) ?? ColourGame.Read(bytes) ?? AdvanceGame.Read(bytes) ?? DualScreenGame.Read(bytes)
            ?? throw new RequestException("this file is not a game that pictures are read from");
        // Nothing is written of a game that turns out to be damaged.
        var files = portraits.Select(portrait => (portrait.FileName, portrait.Picture.Trimmed().Enlarged(Enlargement).ToPng())).ToArray();
        Directory.CreateDirectory(folder);
        foreach (var (name, png) in files)
            File.WriteAllBytes(Path.Combine(folder, name), png);
        return files.Length;
    }
}
