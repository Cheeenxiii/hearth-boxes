# Hearth Boxes

Every creature of your games in one place, for [Hearth](https://github.com/Cheeenxiii/hearth), driven entirely with a controller.

> [!IMPORTANT]
> In development. It works with made-up saves of generations 1 to 5; no save of a real playthrough has been tried yet. Keep a copy of yours.

- **Boxes and saves side by side**: creatures move between your boxes and your games. One that returns to a game is as it was when it left, with what it gained since. Those of generations 3 to 5 travel between these games, and those of generations 1 and 2 between theirs.
- **Search, sorting, names, evolution by trade**, and the details of each creature, with whether a real game could have made it (gifts of events cannot be checked).
- **Nothing is written until you save**, and you see what changes first.

## Build

It needs Rust, Qt 6.8 with its Linguist tools, clang, the development files of libudev and OpenGL, and the .NET SDK that `global.json` names.

```sh
dotnet publish family/src -r linux-x64 -o out
cargo run -- --family out/hearth-boxes-family
```

The first time, it asks for the folder of your saves. The pictures are read from your games, if they are in that folder too. A copy of each save is kept before it is written.

## Licence

[GPL-3.0-or-later](LICENSE). Other licences are recorded in [REUSE.toml](REUSE.toml).
