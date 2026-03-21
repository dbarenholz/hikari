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

When printing a solution, we use `L` for the lights that are placed.

### Solving strategy

Since akari is [NP Complete](<http://mountainvistasoft.com/docs/lightup-is-np-complete.pdf>) (read: hard to solve), we have to somehow try all possibilities. But, we can be slightly smart:

- If a clue cell has a 4, then we know each of its neighbors must have a light.

```raw
. . .      . L .
. 4 .  ->  L 4 L
. . .      . L .
```

- More generally, for any clue cell with digit `n` and precisely `n` open neighbors, all of those neighbors must have a light.

```raw
. # .      . # .
. 3 .  ->  L 3 L
. . .      . L .
```

- If a clue cell has 0, then we know it's neighbors aren't allowed any lights.

```raw
. . .      . x .
. 0 .  ->  x 0 x
. . .      . x .
```

- Placing a light diagonally across a clue cell with digit 3 will block two of its neighbors, making it impossible. So we know such cells aren't allowed any lights.

```raw
. . .      x . x
. 3 .  ->  . 3 .
. . .      x . x
```

- Any unlit cells in it's own little component must also be lit.

```raw
. # .      . # .
# . #  ->  # L #
. # .      . # .
```

### Algorithm

We use above constraints/known grid patterns to place all lights that must be placed. We then make a guess, and loop. If at any point we discover that the puzzle becomes unsatisfiable, we prune the search tree and backtrack.

### Guessing

Guessing is inevitable in Akari. If I (the human) play the game, then often when guessing I try placing a light next to an unsatisfied clue cell. The algorithm used a similar way of guessing.

### Data Structures

Before solving, we need to precompute:

- for each empty cell: which other cells it sees
- for each empty cell: a list of adjacent clue cells and their neighboring cells

During the solve, we need to keep track of:

- the guessing actions, and previous states (for backtracking)
- location of lit cells (lights can't be placed there)
- location of cells where lights aren't allowed
- for clues, how many more lights they need

To store all of this, let's use the following:

- a "grid" type that stores the grid dimension and it's contents
- an array for storing the grid contents, with corresponding utility function to get the index given a row and column.
- a byte packed representation for a single cell (more on this later)

- types for "position", "dimension", and a "position-delta" - tuples of 2 numbers.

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

Since there's 10 states that can be on/off, a cell state can fit (easily) within a u8.
