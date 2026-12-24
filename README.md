<div align="center">

# Hearth Boxes

**One home for the creatures you caught, across all your games.**

Open your saves, move your team, keep everyone.

[What it does](#what-it-does) · [Project status](#project-status) · [Build](#build)

<img src="docs/images/boxes.png" width="860" alt="Two panels side by side, the player's own boxes on the left and those of a game on the right, with the details of the selected creature below">

</div>

Some games let you collect hundreds of creatures, then leave them behind in an old save. Hearth Boxes reads the saves of twelve such games, or pairs of games, over five generations. It gives you boxes of your own beside them, and moves creatures from one to the other.

It is made for [Hearth](https://github.com/Cheeenxiii/hearth), a console system for the PC, and runs on any Linux computer. A controller is enough for everything, and it never needs a network.

> [!IMPORTANT]
> Hearth Boxes is in development, and **no save from a real playthrough has been tried yet**, only saves made for the tests. Keep a copy of yours. There is nothing to download: for now, you [build it from source](#build).

## What it does

- **Move creatures between games.** Those of generations 3 to 5 travel between all these games, even back to an older one. Those of generations 1 and 2 travel between theirs.
- **Nothing is lost on the way.** A creature that comes back is as it was when it left, with the experience it gained since.
- **Your saves are safe.** Nothing is written until you save, you see every change first, and a copy of each save is kept.
- **Find anyone.** Search all your boxes, sort them, and give names to boxes and creatures.
- **Evolve without a trade.** Creatures that only evolve when traded can do it here, alone.
- **Know what is possible.** Each creature can be checked against what a real game could have given. The check cannot tell for gifts from events.
- **Changing values is a choice.** Editing a creature is behind a setting, off at first.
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

The first time, it asks for the folder of your saves. Put your games in the same folder to see pictures of the creatures: they are read from the games, and never included here. Without them, creatures show by name.

[How the parts fit together](docs/protocol.md) and the [decision records](docs/adr) explain the code. Before changing it, read the [working rules](AGENTS.md).

## Licence

Hearth Boxes is free software under the [GPL-3.0-or-later](LICENSE). What it includes from others keeps its own licence, recorded in [REUSE.toml](REUSE.toml). It reads and writes saves with [PKHeX.Core](https://github.com/kwsch/PKHeX), under the GPL-3.0.

It is an independent project, not affiliated with any maker of games. It comes without games, saves or pictures from them. The saves in the captures were made up.
