# Protocol

The application starts `hearth-boxes-family` and writes one request per line on its input. The program writes one answer per line on its output, in the same order. Both are JSON in UTF-8, and bytes are in base64. The program ends when its input closes.

An answer has a single field, named after what it holds. When the request fails it is `error`, in English and for the log: the application words its own messages.

| Request `do` | Fields | Answer |
| --- | --- | --- |
| `games` | | `games`: `id` and `generation` of each |
| `open` | `save`, `language` | `book`: the save, with its boxes and what they contain |
| `describe` | `creature`, `language` | `description` |
| `depart` | `original`, `game`, `alphabet`, `last` | `departure`, or `refusal` |
| `carry` | `original`, `left`, `back` | `return` |
| `check` | `creature` | `checkup` |
| `evolve` | `creature`, `game` | `evolved`, or nothing when a trade would not start an evolution |
| `write` | `save`, `boxes` | `save`: the bytes of the new one |

- **`creature`** is `{"generation": 4, "bytes": "…"}`, as the games of this generation write it.
- **`book.intact`** is false when the checksums of the save are wrong. It can be shown, and `write` refuses it.
- **`book.boxes[].slots[]`** is null when the slot is empty, and has a `creature` and its `description` otherwise. An object without them is something that is not readable: a glitch or a damaged creature. `write` refuses a box that has one.
- **`description.identity`** is what no game changes on a creature: it recognises one that comes back. Two creatures of generations 1 and 2 can share it, and in every generation so do two that a glitch made from one.
- **`depart`** makes the copy for a game. `alphabet` is that of its save (`book.alphabet`: `Western`, `Japanese` or `Korean`), which only matters in generations 1 and 2. `last` is `{"original": …, "copy": …}`, both as they were when the creature last left this game; it is absent the first time.
- **`refusal`** is `Unknown` (the game does not have the creature), `Egg`, `Alphabet`, `Generation`, or `Look`: no number of generations 3 and 4 shows this creature, which happens to a few shiny Unown.
- **`departure`** has the `copy`, the `lostMoves` that it does not take along, and whether the object or the name stays home, the ability changes, or the name of the trainer loses characters that the game does not have.
- **`carry`** compares `left`, the copy that went, with `back`, the one that returns. `return` has the new original, the `learnedMoves`, the `strandedItem` that the original could not take and that only the copy has, and the `leftItem` that the original had to put down to go up to a new generation. Each object has its number in the generation that it comes from.
- **`checkup.verdict`** is `Possible`, `Impossible` or `Unsure`, and `wrong` lists the points that fail.
- **`boxes`** are given whole: `{"box": 0, "slots": [creature or null, …]}`. Generations 1 and 2 keep a box without holes, so its creatures move up. The program reads the new save again and fails if a creature would not come out as it went in.
