# Performance Analysis

These measurements are taken with firefox and VSCode closed, in a terminal using `cargo bench`.
Output is slimmed down to one line per benchmark.

## Baseline

Measurements for the initial code.

```raw
Puzzle::from_str/grid 128 time: [15.086 µs 15.113 µs 15.141 µs]
Puzzle::from_str/grid 361 time: [163.47 µs 163.69 µs 163.92 µs]
Puzzle::solve/grid 128    time: [14.010 µs 14.019 µs 14.028 µs]
Puzzle::solve/grid 361    time: [125.38 µs 125.48 µs 125.61 µs]
```

## No precompute

Removal of precomputation -- `struct Puzzle` no longer contains the two precomputed maps. Where used, they'll be computed on the spot.

```raw
Puzzle::from_str/grid 128 time: [813.09 ns 814.34 ns 815.50 ns]
Puzzle::from_str/grid 361 time: [5.7782 µs 5.7817 µs 5.7854 µs]
Puzzle::solve/grid 128    time: [914.33 ns 914.84 ns 915.29 ns]
Puzzle::solve/grid 361    time: [3.7624 µs 3.8027 µs 3.8406 µs]
```

**Very very very large speedups.**

## Boxed slice

Storing the cells as a boxed slice (`cells : Box<[u8]>`) in stead of `Vec<Vec<Cell>>`. Touches many parts of the code.


```raw
Puzzle::from_str/grid 128 time: 
Puzzle::from_str/grid 361 time: 
Puzzle::solve/grid 128    time: 
Puzzle::solve/grid 361    time: 
```

## No precompute + boxed slice

Combination of above two changes.

```raw
Puzzle::from_str/grid 128 time: 
Puzzle::from_str/grid 361 time: 
Puzzle::solve/grid 128    time: 
Puzzle::solve/grid 361    time: 
```

