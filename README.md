# Hearth Boxes

Every creature of your games in one place, for [Hearth](https://github.com/Cheeenxiii/hearth), driven entirely with a controller.

> [!IMPORTANT]
> In development. It moves creatures between your boxes and the saves of generations 1 to 5. Search, sorting and the details of each creature come next.

## Build

It needs Rust, Qt 6.8 with its Linguist tools, clang, the development files of libudev and OpenGL, and the .NET SDK that `global.json` names.

```sh
dotnet publish family/src -r linux-x64 -o out
cargo run -- --family out/hearth-boxes-family
```

The first time, it asks for the folder of your saves. The pictures are read from your games of generations 3 and 4, if they are in that folder too. A copy of each save is kept before it is written.

## Licence

[GPL-3.0-or-later](LICENSE). Other licences are recorded in [REUSE.toml](REUSE.toml).
