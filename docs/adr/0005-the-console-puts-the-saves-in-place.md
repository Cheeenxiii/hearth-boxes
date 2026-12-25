# 0005: On the console, Hearth puts the saves in place

Status: accepted (2026-12-25)

## Context
On a PC the player chooses a folder, and the application replaces the saves in it itself ([0003](0003-the-boxes-are-written-before-the-saves.md)). On Hearth no application reaches the saves of the games. It gets copies of those that the player gave it, and proposes new ones, which Hearth puts in place together or not at all ([its record](https://github.com/hearth-console/hearth/blob/main/docs/adr/0089-saves-for-apps.md)). The answer can be missing: the application can be closed, or the power cut, before it comes.

## Decision
- **One trait, two forms.** `Saves` (`src/saves.rs`) finds the saves, reads them, and writes them with the boxes. `Vault` does it in a folder, and `Console` with Hearth. The session, the keeper and the desk only know the trait.
- **The recipe says that it is the console**: it sets `HEARTH_GAMES` to `{games}`, with `[game_saves]` for `gb`, `gbc`, `gba` and `nds`. `HEARTH_APP` names the socket, as for every application.
- **The boxes are still written first**, with the list of the saves that wait, their digests before and after, and the boxes from before. Then the saves are proposed, on a connection that lasts until the answer.
- **A refusal takes the boxes back.** Nothing changed in the games, so the boxes from before are right. The changes of the player stay on the screen, not saved, except when a game was played meanwhile: they are given up, as in 0003.
- **Without an answer, the application can only be closed.** The next start compares the copies that it then gets with the list:

| The copies | What it means | The boxes |
|---|---|---|
| One is as it was proposed | All were put in place | stay |
| All are as they were before | None was | go back, and the player is told |
| Anything else: played since, or not given any more | Nothing tells | stay, and the player is told |

  In the last case the boxes stay because they have the original of every creature: one can be at two places for a while, never nowhere.
- **A save that has to be as it was read is proposed unchanged**, when a creature is taken back from a game that no longer has it. Only Hearth can compare it with the one that the game has now.
- **No backup here.** Hearth keeps the saves from before, and the player brings them back from there.
- **What the player sees** is the same but for this: no folder to choose, the title of each game instead of its file and its date, where to give games when there is none, and what to do after a refusal.

## Alternatives rejected
- **Proposing again at the next start**, as a PC finishes its change: the new saves would have to be kept, and Hearth can still refuse them, so the boxes have to go back anyway.
- **Boxes that always stay after a refusal**: the creatures would be at two places, or have to be taken back one by one, though nothing happened.
- **Boxes that go back whenever it is not sure**: a creature that came home from a save that was put in place would be nowhere.
- **Conditions in the vault**: a folder has files that come and go, and new ones next to them. The console has neither.

## Consequences
- The copies are those of the start: a game that is played or given while the application is open is only seen the next time.
- A game keeps its title of the console everywhere it is open. Where a creature went before, only the name that the family gives is known.
- The recipe is not here: it belongs with the others, once there is a build to install.
