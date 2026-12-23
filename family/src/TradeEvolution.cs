using PKHeX.Core;

namespace Hearth.Boxes.Family;

/// <summary>The evolutions that the games only grant to a creature that is traded.</summary>
internal sealed record TradeEvolution(ushort Species, byte Form, int UsedItem)
{
    private const ushort Everstone = 229;
    private const ushort EverstoneInGeneration2 = 112;
    private const ushort EverstoneInGeneration3 = 195;

    /// <summary>The evolution that a trade would start now.</summary>
    public static TradeEvolution? Of(PKM creature, Game game)
    {
        if (creature.IsEgg || HoldsItBack(creature))
            return null;
        foreach (var method in EvolutionTree.GetEvolutionTree(creature.Context).Forward.GetForward(creature.Species, creature.Form).Span)
        {
            var form = method.GetDestinationForm(creature.Form);
            if (!game.Knows(method.Species, form))
                continue;
            // Karrablast and Shelmet ask for each other in the trade: the offer stands without the partner.
            if (!method.Method.IsTrade)
                continue;
            var item = ItemFor(method, creature.Format);
            if (item == 0 || item == creature.HeldItem)
                return new TradeEvolution(method.Species, form, item);
        }
        return null;
    }

    public PKM Apply(PKM creature)
    {
        var evolved = creature.Clone();
        Travel.Evolve(evolved, Species, Form);
        if (UsedItem != 0)
            evolved.HeldItem = 0;
        evolved.RefreshChecksum();
        return evolved;
    }

    /// <summary>The object that the creature has to hold. PKHeX.Core leaves it out for generation 2.</summary>
    private static int ItemFor(EvolutionMethod method, int generation) => (PKHeX.Core.Species)method.Species switch
    {
        _ when generation != 2 => method.Method == EvolutionType.TradeHeldItem ? method.Argument : 0,
        PKHeX.Core.Species.Politoed or PKHeX.Core.Species.Slowking => 82,
        PKHeX.Core.Species.Steelix or PKHeX.Core.Species.Scizor => 143,
        PKHeX.Core.Species.Kingdra => 151,
        PKHeX.Core.Species.Porygon2 => 172,
        _ => 0,
    };

    private static bool HoldsItBack(PKM creature) => creature.Format switch
    {
        1 => false,
        2 => creature.HeldItem == EverstoneInGeneration2,
        3 => creature.HeldItem == EverstoneInGeneration3,
        // Kadabra does not mind it from generation 4 on.
        _ => creature.HeldItem == Everstone && creature.Species != (int)PKHeX.Core.Species.Kadabra,
    };
}
