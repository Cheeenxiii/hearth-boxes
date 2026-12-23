# 0004: The screens decide nothing

Status: accepted (2026-12-23)

## Context
A move reads and converts files, which can take longer than a frame, and one wrong step loses a creature. What each button does must be tested without a screen, and the picture must never wait for a disk.

## Decision
- **The desk** (`src/desk.rs`) is what the player sees and what their buttons do: the page, the cursor, what is carried, what is asked. It knows neither Qt nor files. It takes buttons and gives orders.
- **The keeper** (`src/keeper.rs`) has the session, on its own thread. It obeys one order at a time and answers with a report that holds everything there is to show.
- **While an order whose report changes what is shown is not reported, the buttons wait.** The desk never shows a move before it happened. Only questions are asked without waiting: whether a creature can leave, and what it knows in other games.
- **The QML draws the state of the desk**, described as plain values by `src/bridge/view.rs`, and words the reasons that these name.
- **The pictures have their own thread and family program**: the boxes open before the pictures of a game are all read. They are kept in the cache, by the digest of the header of the game.

## Alternatives rejected
- **List models for the slots**: two boxes of thirty change all at once when the player turns one, and the state would be kept twice.
- **Rules in QML**: no test could press the buttons without a window.

## Consequences
- The tests play whole sessions with buttons, from the folder to the files.
- The whole description of a page is made again after each button, for about a hundred creatures at most: a longer list only describes those around the focus.
