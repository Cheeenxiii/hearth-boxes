# 0003: The boxes are written before the saves

Status: accepted (2026-12-23). On the console, [0005](0005-the-console-puts-the-saves-in-place.md) says how the saves are replaced

## Context
A move touches up to three files: the boxes of the player and the saves of two games. A crash, a full disk or a card taken out between two of them would lose a creature or make two of it. A player can also put back a former save, in which a creature that left is still there.

## Decision
- **Moves are only in memory until the player saves.** Until then, each can be taken back, and the player reads what changes on the creatures that go to another game.
- **One file decides for all.** The new saves are first written next to the old ones. The file of the boxes then takes its place, with the list of the saves that wait: before it nothing has changed, after it whatever was interrupted is finished at the next start, or when the card is back.
- **The boxes come first.** They hold the original of every creature that ever went through them. If a save has to wait, a creature is at two places for a while, never nowhere.
- **A save is only replaced if it is the one that was read.** If the game wrote it meanwhile, nothing is written, and an interrupted change leaves it alone.
- **The replaced files are kept**, for the last 30 changes.
- **A playthrough is known by what is written in it**, not by its file, which can move.
- **A creature is known by its identity when it comes back.** The boxes remember every playthrough that had it. When several creatures could be the one that returns, the player says which one it is. If one shows a creature that is not supposed to be there, it does not move until the player says whether it is the same. If one no longer has a creature that it should have, the player can take it back as it left.
- **A creature never goes back in time by surprise.** If its copy would take away experience or an evolution, a former save was put back, and the player chooses between the two.

## Alternatives rejected
- **A journal beside the boxes**: the saves could be written without the boxes when only these fail.
- **A database**: it protects its own file, not the saves.
- **Taking back everything after a crash**: a game may have written its save since, and what it wrote would be lost.

## Consequences
- Two creatures of generations 1 and 2 can share an identity, so the question can be asked about two that are different. The answer holds until one of them changes. If a second one only appears while the first is out of the boxes, nothing tells that it is another.
- An egg of generation 2 takes the trainer who hatches it, so it only goes back to the playthrough that it comes from.
- A former save that only differs by the training values is not seen as one.
- A save on a card that is away is finished when it is opened again.
