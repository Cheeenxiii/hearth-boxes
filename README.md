<div align="center">

# Hearth Boxes

**One home for the creatures you caught, across your games.**

Open your saves, move your team, keep everyone.

[What it does](#what-it-does) · [Project status](#project-status) · [Build](#build)

<img src="docs/images/boxes.png" width="860" alt="Two panels side by side, the player's own boxes on the left and those of a game on the right, with the details of the selected creature below">

</div>

Some games let you collect hundreds of creatures, which then stay behind in an old save. Hearth Boxes reads the saves of twelve of these games, or pairs of games, over five generations. It gives you boxes of your own, and moves creatures between them and your games.

It is made for [Hearth](https://github.com/hearth-console/hearth), a console system for the PC, and also runs on its own on a 64-bit Linux PC. A controller is enough for everything, and it never needs a network.

> [!IMPORTANT]
> Hearth Boxes is in development, and **no save from a real playthrough has been tried yet**, only saves made for the tests. Keep a copy of yours. There is nothing to download: for now, you [build it from source](#build).

## What it does

- **Move creatures between games.** Within generations 3 to 5, a creature can go to any game that has its species, even an older one. Generations 1 and 2 exchange theirs in the same way, but not with the later ones.
- **Nothing is lost on the way.** Moves and items that a game does not have wait in your boxes. When a creature comes back it finds them again, and keeps the experience, the evolution and the ribbons it gained.
- **Careful with your saves.** Nothing is written until you save, and you first see which creatures move or change. Each save is copied before it is written, and the copies of the last 30 changes are kept.
- **Find anyone.** Filter all your boxes by type, origin and more, sort them, and name boxes and creatures.
- **Evolve without a trade.** Creatures that evolve only when traded can do so here, with the item they need if there is one.
- **Check a creature.** See whether a real game could have produced it. For gifts from events, the check cannot always tell.
- **Editing is optional.** Changing a creature's values, moves or colour has to be turned on in the settings first.
- **English and French.**

<img src="docs/images/changes.png" alt="The page shown before saving: the list of the creatures that move, where each one goes and what goes with it">

## Project status

| Stage | What |
|---|---|
| **Works today,** in automated tests | Reading and writing the saves of generations 1 to 5, moving, searching, sorting, naming, evolving, checking and editing |
| **Next** | Trying it with real playthroughs |
| **Later** | Installing it from Hearth |

## Build

It needs Rust, Qt 6.8 with its Linguist tools, clang, the development files of libudev and OpenGL, and the .NET SDK that [global.json](global.json) names.

```sh
dotnet publish family/src -r linux-x64 -o out
cargo run -- --family out/hearth-boxes-family
```

On Hearth, it works with the games that you choose in its options, and Hearth keeps the saves from before. Elsewhere, it asks for the folder of your saves the first time. Put your games in the same folder to see pictures of the creatures: they are read from your games, and none come with Hearth Boxes. Without them, creatures show by name.

[How the parts fit together](docs/protocol.md) and the [decision records](docs/adr) explain the code. Before changing it, read the [working rules](AGENTS.md).

## Licence

Hearth Boxes is free software under the [GPL-3.0-or-later](LICENSE). Third-party parts keep their own licences, recorded in [REUSE.toml](REUSE.toml). It reads and writes saves with [PKHeX.Core](https://github.com/kwsch/PKHeX), under the GPL-3.0.

It is an independent project, not affiliated with any game maker. It comes without games, saves or pictures from them. The captures show saves made up for them. Product names belong to their owners.
