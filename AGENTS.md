# AGENTS.md

Working rules for agents and humans. Those of [Hearth](https://github.com/hearth-console/hearth/blob/main/AGENTS.md) apply; these are specific to this repository.

- A creature is never lost and never changed by surprise. What a game gets is a copy, a save is read again before it is handed over, and a save that is not intact is not written.
- Everything that is particular to a family of games stays in its program, `family/`, behind [the protocol](docs/protocol.md) ([ADR 0001](docs/adr/0001-a-program-for-each-family-of-games.md)).
- The rules of the screens are in `src/desk.rs`, without Qt or files ([ADR 0004](docs/adr/0004-the-screens-decide-nothing.md)). The QML only draws them.
- No file of a game enters the repository: no save, no ROM, no picture, no name read from one. The tests make their own saves and creatures.
- The name and the identity of the application do not name a brand. Its texts call things what the games call them.

## Verification

```sh
reuse lint
dotnet format family/src --verify-no-changes
dotnet format family/tests --verify-no-changes
dotnet test family/tests
dotnet publish family/src -r linux-x64 -o out
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo xtask translations check   # every string in every language; `update` extracts new ones
cargo test --workspace --locked
HEARTH_BOXES_FAMILY="$PWD/out/hearth-boxes-family" cargo test --test family -- --ignored
cargo deny check
```

The tests use saves without a game's data in them: that the games themselves accept a save written here is only shown by playing.
