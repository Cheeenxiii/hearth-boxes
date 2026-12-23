# 0001: A program for each family of games, on top of PKHeX.Core

Status: accepted (2026-12-23)

## Context
The application keeps the creatures of several games and moves them between saves. Reading these saves, converting between their formats and telling whether a creature is possible takes years of research, which PKHeX.Core holds, maintained, under GPL-3.0. It is written in C#. The application follows Hearth's others: Rust, with Qt for the screens. Other families of games may come later, with formats that have nothing in common with this one.

## Decision
- **A program apart.** `hearth-boxes-family` does everything that depends on the family of games: it reads saves, converts, checks, describes, and writes saves. The application starts it and talks to it in [lines of JSON](../protocol.md).
- **It keeps nothing.** Each request brings all that it needs. The application owns the boxes, the files, the backups and the history, so the program can stop at any time without losing anything.
- **PKHeX.Core from NuGet, unmodified**, at a pinned version.
- **Compiled ahead of time** with NativeAOT: one file, no .NET to install, ready in a few hundredths of a second.

## Alternatives rejected
- **A library in the same process**: unsafe code at the border, and a broken save that trips the reader would close the application.
- **Rewriting the formats in Rust**: the same research again, with its errors, on data that cannot be replaced.
- **The whole application in C#**: Hearth's design system, translations and controllers are in Rust and QML.

## Consequences
- The build needs the .NET SDK beside Rust.
- PKHeX.Core has a few methods that a native program cannot have, used for debugging only; the compiler warns about them.
- PKHeX.Core contains a database of the creatures that were given at events, which is too close to files of the games to be shipped. It must be out of the program before the first release, and PKHeX.Core does not start its check without it yet: this needs a change there or a build of our own.
