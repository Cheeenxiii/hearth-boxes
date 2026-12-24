# Protocol

The application starts `hearth-boxes-family` and writes one request per line on its input. The program writes one answer per line on its output, in the same order. Both are JSON in UTF-8, and bytes are in base64. The program ends when its input closes.

An answer has a single field, named after what it holds. When the request fails it is `error`, in English and for the log: the application words its own messages.

| Request `do` | Fields | Answer |
| --- | --- | --- |
| `games` | | `games`: `id` and `generation` of each |
| `open` | `save`, `language` | `book`: the save, with its boxes and what they contain |
| `describe` | `creature`, `language` | `description` |
| `depart` | `original`, `game`, `alphabet`, `last` | `departure`, or `refusal` |
| `carry` | `original`, `left`, `back`, `itemStayed` | `return` |
| `evolve` | `creature` | `evolved`, or nothing when a trade would not start an evolution |
| `edit` | `creature`, `trait`, `by`, `stat` | `edited`, or nothing when no creature can be like this |
| `moves` | `creature`, `language` | `moves`: the `number`, the `name` and the `type` of every move of its generation |
| `teach` | `creature`, `slot`, `move` | `edited` |
| `restore` | `creature`, `former` | `edited` |
| `rename` | `creature`, `name`, `language` | `renamed`, or `nameRefusal` |
| `write` | `save`, `boxes` | `save`: the bytes of the new one |
| `pictures` | `game`, `folder` | `pictures`: how many were written |

- **`creature`** is `{"generation": 4, "bytes": "…"}`, as the games of this generation write it.
- **`book.playthrough`** tells a playthrough from another one of the same game, whatever file it is in.
- **`book.intact`** is false when a checksum of the save is wrong, or when a list of generations 1 and 2 has an entry that writing it again would drop. It can be shown, and `write` refuses it.
- **`book.boxes[].slots[]`** is null when the slot is empty, and has a `creature` and its `description` otherwise. An object without them is something that is not readable: a glitch or a damaged creature. `write` refuses a box that has one.
- **`description.identity`** is what no game changes on a creature: it recognises one that comes back. Two creatures of generations 1 and 2 can share it if they are of the same line, and in every generation so do two that a glitch made from one. An egg of generation 2 loses its identity when it hatches in another playthrough.
- **`description.origin`** is the `id` of the game that the creature comes from, or `colosseum-xd`. It is absent in generations 1 and 2, whose creatures do not tell.
- **`depart`** makes the copy for a game. `alphabet` is that of its save (`book.alphabet`: `Western`, `Japanese` or `Korean`), which only matters in generations 1 and 2. `last` is `{"original": …, "copy": …, "itemStays": …}`: both as they were when the creature last left this game, and what `return` said then. It is absent the first time.
- **`refusal`** is `Unknown` (the game does not have the creature), `Egg`, `Alphabet`, `Generation`, or `Look`: no number of generations 3 and 4 shows this creature, which happens when no game could make it, and to a few shiny Unown.
- **`departure`** has the `copy`, the `lostMoves` that it does not take along, and whether the name stays home, the ability changes, or the name of the trainer loses characters that the game does not have. `itemStays` is true when the original holds an object that is not the one of the copy.
- **`carry`** compares `left`, the copy that went, with `back`, the one that returns. `return` has the new original, the `learnedMoves` and the `leftItem` that the original had to put down to go up to a new generation, under its number in the former one. `itemStays` is true when the copy holds an object that is not the one of the original, and `earlier` when `back` is from before `left`, or `original` is ahead of both: a former save was put back, and the new original loses what the creature lived since.
- **`itemStays`** goes back with the next request, as `itemStayed` in `carry` and in `last` for `depart`: two objects of the same kind look the same, so only this tells that there are two.
- **`description.met`** is the `place` where the creature was found or hatched, and its `level` then. It is absent when its game does not write it, and for an egg.
- **`description.moveTypes`** has the type of each of `moves`, in the same order.
- **`description.evolution`** is what a trade would make of the creature: its `species`, `number` and `form`, and the `item` that this uses, if any. It is absent when a trade would not start an evolution.
- **`description.maxGene`** is the highest that one of `genes` can be.
- **`edit`** changes a `trait` of a creature by `by` steps: `Shiny`, `Nature`, `Ability`, or `Gene`, with its place in `description.genes` as `stat`. A gene stops at its ends, and the others come round. What the player reads on the creature otherwise stays the same from generation 3 on; before, the genes also decide the colour, the sex and the letter of an Unown. An egg can't be changed.
- **`teach`** puts a move in a slot, from 0 to 3. The move 0 empties it, and those after move up. If the creature knows the move already, the two slots change places.
- **`restore`** gives the creature back what `former` was born with, and its moves. It keeps what it lived since.
- **`depart`** takes an edited `original` as any other. The copy has what was edited since `last`, moves included, if its generation has them.
- **`rename`** gives a creature a name, or that of its species when it is empty. `nameRefusal` is `Characters` (its generation cannot write all of it) or `Fixed`: the creature came with its name, or may have since it was given at an event, and a real game would not have let it change. An egg has none.
- **`description.maxName`** is how many characters the name of the creature can have.
- **`description.checkup`** tells whether a real game could have made the creature. Its `verdict` is `Possible`, `Impossible` or `Unsure`, and `wrong` lists the points that fail.
- **`boxes`** are given whole: `{"box": 0, "slots": [creature or null, …]}`. Generations 1 and 2 keep a box without holes, so its creatures move up. The program reads the new save again and fails if a creature would not come out as it went in.
- **`pictures`** takes the path of a game of the player and writes two PNG for each creature that it shows, `number-form.png` and `number-form-shiny.png` (generation 1 has no shiny one), without the margin around the creature and four times as large, so that a screen can scale it and keep it sharp. No picture comes with the program. The creatures of generation 4 that have several forms are only read from Platinum.
