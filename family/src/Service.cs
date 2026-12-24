using System.Text.Json;
using Hearth.Boxes.Family.Pictures;
using PKHeX.Core;

namespace Hearth.Boxes.Family;

internal static class Service
{
    public static string Answer(string line)
    {
        Answer answer;
        try
        {
            var request = JsonSerializer.Deserialize(line, ProtocolContext.Default.Request)
                ?? throw new RequestException("there is no request");
            answer = Answer(request);
        }
        catch (Exception error) when (error is RequestException or JsonException)
        {
            answer = new Answer { Error = error.Message };
        }
        catch (Exception error)
        {
            // A save can be broken in ways that its reader does not expect. The next request does not depend on it.
            answer = new Answer { Error = $"{error.GetType().Name}: {error.Message}" };
        }
        return JsonSerializer.Serialize(answer, ProtocolContext.Default.Answer);
    }

    private static Answer Answer(Request request) => request switch
    {
        GamesRequest => new Answer { Games = [.. Game.All.Select(game => new GameEntry(game.Id, game.Generation))] },
        OpenRequest open => new Answer { Book = Read(SaveBook.Open(open.Save), open.Language) },
        DescribeRequest describe => new Answer { Description = Describe.Of(Read(describe.Creature), describe.Language) },
        DepartRequest depart => Depart(depart),
        CarryRequest carry => Carry(carry),
        EvolveRequest evolve => Evolve(evolve),
        RenameRequest rename => Rename(rename),
        EditRequest edit => new Answer { Edited = Editing.Change(Read(edit.Creature), edit.Trait, edit.Stat, edit.By) is { } edited ? Write(edited) : null },
        MovesRequest moves => new Answer { Moves = Describe.MovesFor(Read(moves.Creature), moves.Language) },
        TeachRequest teach => new Answer { Edited = Write(Editing.Teach(Read(teach.Creature), teach.Slot, teach.Move)) },
        RestoreRequest restore => new Answer { Edited = Write(Editing.Restore(Read(restore.Creature), Read(restore.Former))) },
        WriteRequest write => Write(write),
        PicturesRequest pictures => new Answer { Pictures = Gallery.Extract(pictures.Game, pictures.Folder) },
        _ => throw new RequestException("unknown request"),
    };

    private static Answer Depart(DepartRequest request)
    {
        var game = Game.Of(request.Game);
        var original = Read(request.Original);
        if (Travel.Refuse(original, game, request.Alphabet) is { } refusal)
            return new Answer { Refusal = refusal };
        var last = request.Last is { } visit ? new Stay(Read(visit.Original), Read(visit.Copy), visit.ItemStays) : null;
        var departure = Travel.Depart(original, game, last);
        return new Answer
        {
            Departure = new DepartureEntry(
                Write(departure.Copy),
                departure.LostMoves,
                departure.ItemStays,
                departure.AbilityChanges,
                departure.NicknameStays,
                departure.TrainerChanges),
        };
    }

    private static Answer Carry(CarryRequest request)
    {
        var back = Travel.Carry(Read(request.Left), Read(request.Back), Read(request.Original), request.ItemStayed);
        return new Answer
        {
            Return = new ReturnEntry(
                Write(back.Creature),
                back.LearnedMoves,
                back.ItemStays,
                back.LeftItem == 0 ? null : back.LeftItem,
                back.Earlier),
        };
    }

    private static Answer Evolve(EvolveRequest request)
    {
        var creature = Read(request.Creature);
        return new Answer
        {
            Evolved = TradeEvolution.Of(creature) is { } evolution ? Write(evolution.Apply(creature)) : null,
        };
    }

    private static Answer Rename(RenameRequest request)
    {
        var renamed = Naming.Rename(Read(request.Creature), request.Name, request.Language, out var refusal);
        return new Answer { Renamed = renamed is null ? null : Write(renamed), NameRefusal = refusal };
    }

    private static Answer Write(WriteRequest request) => new()
    {
        Save = SaveBook.Open(request.Save).With(
            [.. request.Boxes.Select(box => (box.Box, box.Slots.Select(slot => slot is null ? null : Read(slot)).ToArray()))]),
    };

    private static Book Read(SaveBook save, string language) => new(
        save.Game.Id,
        save.Game.Generation,
        save.Playthrough,
        save.Alphabet,
        save.Intact,
        save.Trainer,
        save.PlayedMinutes,
        save.Seen,
        save.BoxSize,
        [
            .. Enumerable.Range(0, save.BoxCount).Select(box => new BoxEntry(
                save.NameOf(box),
                [
                    .. Enumerable.Range(0, save.BoxSize).Select(slot =>
                        save.At(box, slot) is { } creature ? new Slot(Write(creature), Describe.Of(creature, language))
                        : save.IsReadable(box, slot) ? null
                        : new Slot()),
                ])),
        ]);

    private static PKM Read(Creature creature) => Format.Read(creature.Generation, creature.Bytes);

    private static Creature Write(PKM creature) => new(creature.Format, Format.Write(creature));
}
