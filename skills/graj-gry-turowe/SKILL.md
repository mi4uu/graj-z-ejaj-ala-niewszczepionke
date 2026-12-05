---
name: graj-gry-turowe
description: Play turn-based browser games (tic tac toe, chess, checkers, connect four, card and board games) on poki.com with the "graj" MCP tools. Use when the user asks to find, start, read about or play a web game.
---

# Playing turn-based browser games

You control a real browser through the `graj` tools. Talk to the user in their language.

## Tools

| Tool | When |
|---|---|
| `start_game(game)` | FIRST. Finds the game on poki.com, opens it, returns the rules and a screenshot. |
| `look()` | Whenever you are unsure what is on screen. |
| `click(target)` | Make a move or press a button. `target` = the red number from the screenshot. |
| `wait(seconds)` | After YOUR move, so the opponent can move. Also for ads and loading. |
| `read_page()` | Read the game description / rules when they are not clear. |
| `find_games(query)` | Only when the user wants to choose from a list. |
| `press_key`, `type_text` | Keyboard games, text fields. |

## Golden rules

1. Never scroll and never look for the board elsewhere: every screenshot already shows ONLY the game area.
2. Always click by the **red number** from the LATEST screenshot. Numbers can change; take them from the newest one.
3. After every `click` you get a new screenshot. LOOK at it before the next move: did your piece appear? Whose turn is it?
4. After your move: `wait(2)` once, then decide. Do not click while the opponent is moving.
5. If something blocks the game (ad, "Play" / "Start" / "Continue" / "Skip" button, tutorial hand): click that button or `wait(5)`. Then `look()`.
6. If a click did nothing twice: `look()`, re-read the numbers, try the label instead (e.g. `click("2-2")`).
7. Do not stop half way. Play until the game shows a win, loss or draw, then tell the user the result.

## Turn loop

```
start_game("tic tac toe")
repeat:
  read the screenshot: where are my pieces, where are the opponent's, whose turn
  choose the best move (strategy below)
  click(<number of that cell>)
  check the new screenshot: my piece is there?
  wait(2)            -> opponent moves
until the game says win / lose / draw
```

Describe the board to yourself as text before each move, for example:

```
row 1: X . O
row 2: . X .
row 3: . . O
```

## Tic tac toe (to WIN)

Cells are usually labelled `row-column`: `1-1` top left, `2-2` center, `3-3` bottom right.
Pick the first rule that applies:

1. **Win**: if you have two in a line (row, column or diagonal) and the third cell is empty, take it.
2. **Block**: if the opponent has two in a line and the third cell is empty, take it.
3. **Center** `2-2` if empty.
4. **Opposite corner**: if the opponent has a corner, take the corner opposite to it (`1-1`<->`3-3`, `1-3`<->`3-1`).
5. **Any empty corner**: `1-1`, `1-3`, `3-1`, `3-3`.
6. **Any empty side**: `1-2`, `2-1`, `2-3`, `3-2`.

Lines to check (8): rows `1-1 1-2 1-3`, `2-1 2-2 2-3`, `3-1 3-2 3-3`; columns `1-1 2-1 3-1`, `1-2 2-2 3-2`, `1-3 2-3 3-3`; diagonals `1-1 2-2 3-3`, `1-3 2-2 3-1`.

Before choosing, re-check rules 1 and 2 on all 8 lines. Never click an occupied cell.

On Poki "Tic Tac Toe Ultimate": you are X (pink), the bot is O (cyan). Mode "Classic", level "Easy/Medium/Hard" are buttons on the right; leave them unless the user asks.

## Other games (short)

- **Connect four**: click the column. Win/block 3-in-a-row first, prefer the middle column.
- **Chess / checkers**: click your piece, then the target square (two clicks). Check the screenshot between them.
- **Card / board games**: `read_page()` first for the rules, then follow the on-screen buttons.

## When the user asks about the game

Use the description returned by `start_game`, or `read_page()`, and summarise it: what the game is, how to win, controls.
