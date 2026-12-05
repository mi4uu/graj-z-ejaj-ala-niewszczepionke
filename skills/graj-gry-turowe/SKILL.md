---
name: graj-gry-turowe
description: Find, start, read about and play browser games on poki.com with the "graj" MCP tools (tic tac toe, four in a row, checkers, chess, card and puzzle games). Use when the user asks to find a game, explain a game, or play one.
---

# Playing poki.com games with the graj tools

You control a real browser through the `graj` tools. Talk to the user in their language.

## Tools

| Tool | When |
|---|---|
| `start_game(game)` | FIRST. Searches poki.com, opens the best match, returns its description, controls and a screenshot. |
| `look()` | Whenever you are unsure what is on screen. |
| `click(target)` | Press a button or make a move. See "How to click". |
| `drag(from, to)` | Move a card or piece by dragging (solitaire, puzzles, some chess games). Same targets as `click`. |
| `game_info()` | Rules, controls and description of the open game. Call it before playing an unknown game. |
| `wait(seconds)` | After YOUR move (opponent's turn), for animations, loading and ads. |
| `press_key(key)` | Keyboard games: `ArrowLeft`, `Space`, `Enter`, ... |
| `read_page()` | Full page text when the user asks about the game or the rules are unclear. |
| `find_games(query)` | When the user wants a list to choose from. |

## The screenshot

- It shows ONLY the game. The tools keep the game in view; you never scroll and never search the page for the board.
- Red boxes with numbers = clickable buttons (listed in the text).
- Yellow grid with labels `A1`, `B2`, ... = for games drawn as one picture (canvas). Columns are letters left to right, rows are numbers top to bottom; each cell shows its label in its top-left corner.

## How to click

1. If the thing has a red number: `click("<number>")`. Take numbers from the LATEST screenshot only.
2. Otherwise find the yellow grid cell that contains it and `click("<cell>")`, e.g. `click("E5")`. Pick the cell that covers the CENTRE of the button or board square.
3. Labels work too: `click("2-2")`, `click("Play")`.
4. Clicks outside the game are refused. If a click did nothing: `look()`, then try the neighbouring grid cell (a button may sit on the border between two cells).
5. If the game says drag / the piece did not move with two clicks: use `drag(from, to)`.

## Starting a game

1. `start_game("<name>")`. Read the description: goal, controls (mouse, drag or keys), number of players. Unsure later? `game_info()`.
2. Menus first: click "Play" / "Start" / the play triangle, then choose **vs computer / 1 player** unless the user wants otherwise.
3. Ads, loading bars, tutorial hands: `wait(5)` and `look()`; click "Skip" / "Continue" / "X" if shown.
4. Tell the user in one sentence what the game is and that you start playing.

## Turn loop (turn-based games)

```
repeat:
  look at the screenshot: my pieces, opponent pieces, whose turn
  write the board as text for yourself (rows, columns)
  choose the best move (strategies below)
  click(...)                  -> new screenshot: is my move there?
  wait(2)                     -> opponent moves
until the game shows win / lose / draw
```

Rules: never click during the opponent's move; never click an occupied square; finish the whole game, then tell the user the result and offer a rematch.

## Strategies

**Tic tac toe** (cells `row-col`, `1-1` top left, `2-2` centre). First rule that applies:
1. Win: two of yours in a line and the third empty -> take it.
2. Block: two of the opponent's in a line and the third empty -> take it.
3. Centre `2-2`.
4. Corner opposite the opponent's corner (`1-1`<->`3-3`, `1-3`<->`3-1`).
5. Any empty corner, then any side.
Lines: 3 rows, 3 columns, diagonals `1-1 2-2 3-3` and `1-3 2-2 3-1`. Re-check 1 and 2 on all 8 lines before every move.

**Four in a row / Connect 4**: you drop into a COLUMN, so click anywhere in that column (top of the board). Win if you can make 4; block the opponent's 3; prefer the middle column; do not play a move that lets the opponent win right above it.

**Checkers / chess**: two clicks per move: your piece, then the target square. Check the screenshot after the first click (the piece is highlighted, legal squares are marked). Captures are often mandatory in checkers.

**Solitaire**: `drag` cards (from the card's cell to the target column or foundation). Aces to the foundations first.

**Memory / match games**: remember what each card showed (write it down as text) and pair them.

**Other games**: `read_page()` for the rules, follow on-screen hints.

## Answering questions about a game

Use the description from `start_game` or `read_page()`: what it is, how to win, controls, modes. Keep it short.
