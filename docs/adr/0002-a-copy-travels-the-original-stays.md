# 0002: A copy travels, the original stays

Status: accepted (2026-12-23)

## Context
The games only let a creature go up from one generation to the next, and each step drops what the new format has no room for. A player wants to take a creature to an older game and back, any number of times. Conversions one after the other would wear it out: moves, objects, abilities and names would disappear on the way.

## Decision
- **The original does not travel.** The application keeps the creature in the format of the game that it comes from. A game gets a copy in its own format.
- **On the way back, what changed is carried over.** The copy that left is compared with the one that comes back, and only the differences go onto the original: experience, training, friendship, evolution, name, form, ribbons, contests, object. A journey on which nothing happened leaves the original identical, byte for byte.
- **Moves belong to each game**, and so do the marks that a player puts on a creature. A copy leaves with the moves that the game knows. New ones are reported and do not replace those of the original. Only one that the player edits into the original also goes to the games, where it takes the place of the one that it replaced.
- **What the player edits is theirs.** No game changes the colour, the nature or the genes of a creature, so a copy from a former save that does not have what was edited does not take it away, and gets it the next time it leaves.
- **A game finds the creature as it left it.** When the creature returns to a game, the last copy that was there is used again, with what it lived elsewhere.
- **What cannot be carried is reported, never dropped.** An object that the other generation does not have stays where it is known. When the original and the copy each got an object of their own, each keeps its own.
- **A creature that outgrows its generation goes up.** If it evolved into one that its own format does not have, the original is converted once, the way the games do it, except that it keeps all its moves.
- **Going down is ours.** No game does it, so the copy gets a number that shows the same nature, sex, ability and colour, always the same one for a creature, and says that it comes from a trade. A creature that no number can show is refused.
- **Generations 1 and 2 travel between themselves only**, for now.

## Alternatives rejected
- **Converting back and forth**: each trip loses something.
- **One format that holds everything**, as other projects do: a new format to maintain, that must still answer every question above for each game.

## Consequences
- The application stores the original and the last copy of each game that it visited.
- Several copies of a creature must not live in two games at once: the application lends it to one game at a time.
