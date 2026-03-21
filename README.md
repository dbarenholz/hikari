# hikari

hikari is a solver for the grid based puzzle game called "Akari" or "Light Up", written in Rust.

## What is Akari?

Akari is a grid-based puzzle (like sudoku), where the goal is to light up the entire grid.
You do this by placing lights in empty cells, subject to following rules:

- A black cell is a wall, which blocks light from travelling.
- Placing a light illuminates cells orthogonally from the light until it hits a wall.
- You can't place a light in a cell that's already lit by another one.
- A black cell with a number `n` is a "clue" cell - it expects precisely `n` lights placed next to itself.

## How does a computer solve it?

A computer doesn't have eyes, and so can't look at a picture and understand what it means. Before trying to solve the puzzle, let's look at how to *encode* it into computer land:

### Input Encoding

Puzzles are represented as a grid of characters, where:

- `.` : Empty white cell
- `#` : Black cell (no constraint)
- `0`, `1`, `2`, `4` : Black cell with a specific light count requirement

Here's an example.

```raw
...1.
.#...
..2..
...#.
.0...
```

When printing a (partial) solution, we use `L` for the lights that are placed, `*` for cells that are lit up, and `x` for cells where we know we can't place a light.

### Solving strategy

Since akari is [NP Complete](<http://mountainvistasoft.com/docs/lightup-is-np-complete.pdf>) (read: hard to solve), we have to somehow try all possibilities. But, we can be slightly smart:

| **From** | | **To** | **Reason** |
| --- | --- | --- | --- |
| `...`<br>`.4.`<br>`...` | &rightarrow; | `.L.`<br>`L4L`<br>`.L.` | If a clue cell has a `4`, each orthogonal neighbor must have a light. |
| `.#.`<br>`.3.`<br>`...` | &rightarrow; | `.#.`<br>`L3L`<br>`.L.` | More generally, for a clue `n`, if it has exactly `n` open neighbors, all of those neighbors must have lights. |
| `...`<br>`.0.`<br>`...` | &rightarrow; | `.x.`<br>`x0x`<br>`.x.` | If a clue cell has `0`, none of its orthogonal neighbors may contain a light. |
| `...`<br>`.3.`<br>`...` | &rightarrow; | `x.x`<br>`.3.`<br>`x.x` | A light placed diagonally from a `3` would block two required neighbors, so diagonal cells are disallowed. |
| `.#.`<br>`#.#`<br>`.#.` | &rightarrow; | `.#.`<br>`#L#`<br>`.#.` | A single isolated white cell (its own visibility component) must contain a light. |

### Algorithm

Briefly: we use above constraints/known grid patterns to place all lights that must be placed. We then make a guess, and loop. If at any point we discover that the puzzle becomes unsatisfiable, we prune the search tree and backtrack.

In more detail, this means that we:

1. Place all lights we know must be placed, based on above rules/constraints/grid patterns. While placing lights, also mark cells as "don't place" if we know they cannot have a light.
2. Once we have no more "knowns", either the puzzle is solved, or we must make a guess: place a light at a clue cell that isn't solved.
3. A guess is made, so we have more information! Loop back to placing all knowns, and verifying if the puzzle is solved.
4. If we see that the puzzle is unsolvable, and we've made at least 1 guess, then our guess is wrong. We undo the guess, explicitly mark it as "don't place", and guess a different unsatisfied clue cell. Repeat again for this "guess branch".
5. If we have exhausted all possible guesses, and none of them work, then the initial puzzle state is unsolvable.

### Data Structures

During the solve, we need to keep track of:

- the puzzle state: all the cells and their states (see [below](#cells))
- the history: which cell we changed, and the previous puzzle state, for each guess made

### Cells

Cells can have the following states:

1. Empty
2. Light
3. Lit by light
4. No light allowed
5. Wall
6. Clue, count 0
7. Clue, count 1
8. Clue, count 2
9. Clue, count 3
10. Clue, count 4

Since there's 10 states, a cell state can fit (easily) within a Rust `u8`.
Alternatively, we can use `enum Cell` for ease of use.
