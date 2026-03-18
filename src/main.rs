use hikari::puzzle::Puzzle;
use std::io::{self, BufRead};

fn main() {
    // get a puzzle from stdin until an empty line is encountered
    // alternatively, read from a file
    let stdin = io::stdin();
    let mut input = Vec::<String>::new();
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        if line.trim().is_empty() {
            break;
        }
        input.push(line);
    }

    let mut puzzle: Puzzle = input.join("\n").parse().expect("Failed to parse puzzle");

    match puzzle.solve() {
        Ok(solution) => {
            // println!("Solution found:");
            println!("{}", solution);
        }
        Err(err) => {
            println!("No solution found: {}", err);
        }
    }
}
