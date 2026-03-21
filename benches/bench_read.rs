use criterion::{criterion_group, criterion_main, Criterion};
use std::{hint::black_box, str::FromStr};
use hikari::puzzle::Puzzle;


/// Benchmarks for reading puzzles from strings.
/// 
/// NOTE: This is written to figure out how Criterion works. The benchmarks aren't particularly useful due to system noise at microsecond scale.
fn bench_puzzle_from_str(c: &mut Criterion) {
    let mut group = c.benchmark_group("Puzzle::from_str");

    let grid_128_str = include_str!("../examples/grid-128.txt");
    group.bench_with_input("grid 128", grid_128_str, |b, inp| {
        b.iter(|| Puzzle::from_str(black_box(inp)).unwrap())
    });
    let grid_361_str = include_str!("../examples/grid-361.txt");
    group.bench_with_input("grid 361", grid_361_str, |b, inp| {
        b.iter(|| Puzzle::from_str(black_box(inp)).unwrap())
    });

    group.finish();
}

fn bench_puzzle_solve(c: &mut Criterion) {
    let mut group = c.benchmark_group("Puzzle::solve");

    let grid_128_str = include_str!("../examples/grid-128.txt");
    let mut puzzle_128 = Puzzle::from_str(grid_128_str).unwrap();
    group.bench_function("grid 128", |b| b.iter(|| puzzle_128.solve()));

    let grid_361_str = include_str!("../examples/grid-361.txt");
    let mut puzzle_361 = Puzzle::from_str(grid_361_str).unwrap();
    group.bench_function("grid 361", |b| b.iter(|| puzzle_361.solve()));


    group.finish();
}

criterion_group!(benches, bench_puzzle_from_str, bench_puzzle_solve);
criterion_main!(benches);
