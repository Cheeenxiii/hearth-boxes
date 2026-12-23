# Hearth Boxes

Every creature of your games in one place, for [Hearth](https://github.com/Cheeenxiii/hearth), driven entirely with a controller.

> [!IMPORTANT]
> In development. So far there is only the program that reads and writes the saves; it has no screens yet.

## Build

It needs the .NET SDK that `global.json` names, and clang.

```sh
dotnet publish family/src -r linux-x64 -o out
echo '{"do":"games"}' | out/hearth-boxes-family
```

## Licence

[GPL-3.0-or-later](LICENSE). Other licences are recorded in [REUSE.toml](REUSE.toml).
