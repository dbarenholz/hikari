use hikari::puzzle::Puzzle;

fn main() {
    let filepath = std::env::args()
        .nth(1)
        .expect("Please provide a filepath as the first argument");
    let mut puzzle: Puzzle = Puzzle::from_file(&filepath).expect("Failed to read puzzle from file");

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
