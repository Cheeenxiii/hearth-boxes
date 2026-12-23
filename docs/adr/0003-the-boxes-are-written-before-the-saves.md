# 0003: The boxes are written before the saves

Status: accepted (2026-12-23)

## Context
A move touches up to three files: the boxes of the player and the saves of two games. A crash, a full disk or a card taken out between two of them would lose a creature or make two of it. A player can also put back a former save, in which a creature that left is still there.

## Decision
- **Moves are only in memory until the player saves.** Until then, each can be taken back, and the player reads what changes on the creatures that go to another game.
- **One change for all the files.** The new files are written next to the old ones, then a journal lists them, then each takes its place. Before the journal nothing has changed; after it, whatever was interrupted is finished at the next start.
- **The boxes come first.** They hold the original of every creature that ever went through them. If a save has to wait, a creature is at two places for a while, never nowhere.
- **A save is only replaced if it is the one that was read.** If the game wrote it meanwhile, nothing is written, and an interrupted change leaves it alone.
- **The replaced files are kept**, for the last 30 changes.
- **A playthrough is known by what is written in it**, not by its file, which can move.
- **A creature is known by its identity when it comes back.** If a game shows one that is not supposed to be there, it does not move until the player says whether it is the same. If a game no longer has one that it should have, the player can take it back as it left.

## Alternatives rejected
- **A database**: it protects its own file, not the saves.
- **Taking back everything after a crash**: a game may have written its save since, and what it wrote would be lost.

## Consequences
- Two creatures of generations 1 and 2 can share an identity, so the question can be asked about two that are different.
- A save on a card that is away is finished when it is opened again.
