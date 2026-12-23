using PKHeX.Core;

namespace Hearth.Boxes.Family.Tests;

public class SaveBookTests
{
    public static TheoryData<string> Games => [.. Game.All.Select(game => game.Id)];

    [Theory, MemberData(nameof(Games))]
    public void AnEmptySaveIsRecognisedAndIntact(string id)
    {
        var save = SaveBook.Open(EmptySave.Of(id));
        Assert.Equal(id, save.Game.Id);
        Assert.True(save.Intact);
        Assert.All(Enumerable.Range(0, save.BoxCount * save.BoxSize), at => Assert.Null(save.At(at / save.BoxSize, at % save.BoxSize)));
    }

    [Theory, MemberData(nameof(Games))]
    public void WhatEntersABoxComesOutAsItWas(string id)
    {
        var bytes = EmptySave.Of(id);
        var save = SaveBook.Open(bytes);
        var box = new PKM?[save.BoxSize];
        for (ushort slot = 0; slot < 12; slot++)
            box[slot] = Specimen.Of(save.Game, (ushort)(1 + (slot * 11)));
        var last = save.BoxCount - 1;
        var written = SaveBook.Open(SaveBook.Open(bytes).With([(0, box), (last, box)]));
        Assert.Equal(bytes, EmptySave.Of(id));
        for (var slot = 0; slot < box.Length; slot++)
        {
            Assert.Equal(Bytes(box[slot]), Bytes(written.At(0, slot)));
            Assert.Equal(Bytes(box[slot]), Bytes(written.At(last, slot)));
            Assert.Null(written.At(1, slot));
        }
        Assert.Equal(12, written.Seen);
    }

    [Theory, MemberData(nameof(Games))]
    public void EmptyingABoxLeavesNothingBehind(string id)
    {
        var bytes = EmptySave.Of(id);
        var save = SaveBook.Open(bytes);
        var box = new PKM?[save.BoxSize];
        box[0] = Specimen.Of(save.Game, 25);
        var filled = save.With([(0, box)]);
        var emptied = SaveBook.Open(SaveBook.Open(filled).With([(0, new PKM?[save.BoxSize])]));
        Assert.Null(emptied.At(0, 0));
        Assert.Equal(1, emptied.Seen);
    }

    [Theory, MemberData(nameof(Games))]
    public void AFullBoxFits(string id)
    {
        var save = SaveBook.Open(EmptySave.Of(id));
        var box = Enumerable.Range(1, save.BoxSize).Select(species => (PKM?)Specimen.Of(save.Game, (ushort)species)).ToArray();
        var written = SaveBook.Open(save.With([(3, box)]));
        Assert.Equal(box.Select(Bytes), Enumerable.Range(0, save.BoxSize).Select(slot => Bytes(written.At(3, slot))));
    }

    [Fact]
    public void TheFirstWriteLaysOutTheBoxesOfGeneration1()
    {
        var bytes = EmptySave.Of("red-blue");
        // What an unused memory holds.
        new Random(1).NextBytes(bytes.AsSpan(0x4000));
        var save = SaveBook.Open(bytes);
        var box = new PKM?[save.BoxSize];
        box[0] = Specimen.Of(save.Game, 25);
        var written = save.With([(5, box)]);
        var read = SaveBook.Open(written);
        Assert.Equal(Format.Write(box[0]!), Format.Write(read.At(5, 0)!));
        for (var other = 0; other < read.BoxCount; other++)
        {
            var at = 0x4000 + (other / 6 * 0x2000) + (other % 6 * 0x462);
            Assert.Equal(other == 5 ? 1 : 0, written[at]);
            Assert.Equal(0xFF, written[at + 1 + written[at]]);
        }
    }

    [Fact]
    public void AJapaneseSaveKeepsItsCreatures()
    {
        var save = SaveBook.Open(EmptySave.Of("red-blue in Japanese"));
        Assert.Equal(Alphabet.Japanese, save.Alphabet);
        var box = Enumerable.Range(1, save.BoxSize).Select(species => (PKM?)new PK1(jp: true)
        {
            Species = (ushort)species,
            CurrentLevel = 20,
            OriginalTrainerName = "テスト",
            Move1 = 1,
        }).ToArray();
        foreach (var creature in box)
            creature!.SetDefaultNickname();
        var read = SaveBook.Open(save.With([(7, box)]));
        Assert.Equal(box.Select(Bytes), Enumerable.Range(0, save.BoxSize).Select(slot => Bytes(read.At(7, slot))));
    }

    [Fact]
    public void WhatIsNotReadableIsNeverErased()
    {
        var save = SaveBook.Open(EmptySave.Of("red-blue"));
        var glitch = new PK1 { Species = 25, SpeciesInternal = 0x1F };
        // Written through PKHeX.Core, since a creature like this one does not pass here.
        Assert.True(SaveUtil.TryGetSaveFile(EmptySave.Of("red-blue"), out var raw));
        raw.SetBoxSlotAtIndex(Specimen.Of(save.Game, 25), 0, 0, EntityImportSettings.None);
        raw.SetBoxSlotAtIndex(glitch, 0, 1, EntityImportSettings.None);
        save = SaveBook.Open(raw.Write().ToArray());
        Assert.True(save.IsReadable(0, 0));
        Assert.False(save.IsReadable(0, 1));
        Assert.Null(save.At(0, 1));
        Assert.Throws<RequestException>(() => save.With([(0, new PKM?[20])]));
        Assert.NotEmpty(save.With([(1, new PKM?[20])]));
    }

    [Theory]
    [InlineData("emerald")]
    [InlineData("platinum")]
    [InlineData("black-white")]
    public void ADamagedCreatureIsNotRepairedInSilence(string id)
    {
        Assert.True(SaveUtil.TryGetSaveFile(EmptySave.Of(id), out var raw));
        var creature = Specimen.Of(Game.Of(id), 25);
        // Its checksum is that of the former value.
        creature.EXP++;
        raw.SetBoxSlotAtIndex(creature, 0, 0, EntityImportSettings.None);
        var save = SaveBook.Open(raw.Write().ToArray());
        Assert.False(save.IsReadable(0, 0));
        Assert.Throws<RequestException>(() => save.With([(0, new PKM?[30])]));
    }

    [Fact]
    public void ADamagedSaveIsReadButNotWritten()
    {
        var bytes = EmptySave.Of("emerald");
        bytes[0x5010] ^= 0xFF;
        bytes[0x13010] ^= 0xFF;
        var save = SaveBook.Open(bytes);
        Assert.False(save.Intact);
        Assert.Throws<RequestException>(() => save.With([(0, new PKM?[30])]));
    }

    [Fact]
    public void AnythingElseIsRefused()
    {
        Assert.Throws<RequestException>(() => SaveBook.Open(new byte[0x20000]));
        Assert.Throws<RequestException>(() => SaveBook.Open([]));
    }

    private static byte[]? Bytes(PKM? creature) => creature is null ? null : Format.Write(creature);
}
