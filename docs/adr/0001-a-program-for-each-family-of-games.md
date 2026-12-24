# 0001: A program for each family of games, on top of PKHeX.Core

Status: accepted (2026-12-23)

## Context
The application keeps the creatures of several games and moves them between saves. Reading these saves, converting between their formats and telling whether a creature is possible takes years of research, which PKHeX.Core holds, maintained, under GPL-3.0. It is written in C#. The application follows Hearth's others: Rust, with Qt for the screens. Other families of games may come later, with formats that have nothing in common with this one.

## Decision
- **A program apart.** `hearth-boxes-family` does everything that depends on the family of games: it reads saves, converts, checks, describes, and writes saves. The application starts it and talks to it in [lines of JSON](../protocol.md).
- **It keeps nothing.** Each request brings all that it needs. The application owns the boxes, the files, the backups and the history, so the program can stop at any time without losing anything.
- **PKHeX.Core from NuGet**, at a pinned version, with its code unmodified.
- **Compiled ahead of time** with NativeAOT: one file, no .NET to install, ready in a few hundredths of a second.

## Alternatives rejected
- **A library in the same process**: unsafe code at the border, and a broken save that trips the reader would close the application.
- **Rewriting the formats in Rust**: the same research again, with its errors, on data that cannot be replaced.
- **The whole application in C#**: Hearth's design system, translations and controllers are in Rust and QML.

## Consequences
- The build needs the .NET SDK beside Rust.
- PKHeX.Core has a few methods that a native program cannot have, used for debugging only; the compiler warns about them.
- PKHeX.Core also holds things that were made or written for the games, which are not ours to give out: the creatures given at events, as the files that the games received, sentences about creatures, the words that the games refuse, and notes that hold names from their code. The build empties these resources in a copy of the library (`family/without-game-data`) and changes nothing else.
- Only the gifts are missed: a creature that says it was given at an event, and that nothing else explains, is neither called possible nor impossible, and keeps its name.
- Facts about the games stay: what each creature learns and where it is met, the names that players read, and the few gifts of generations 1 to 3, which are lists.
