use std::{
    fmt::{self},
    str::FromStr,
};

use crate::cell::Cell;

/// An Akari puzzle.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Puzzle {
    /// The width of the puzzle grid, immutable.
    pub(crate) width: usize,
    /// The height of the puzzle grid, immutable.
    pub(crate) height: usize,
    /// The cells of the puzzle grid, stored in row-major order.
    pub(crate) cells: Vec<Cell>, // mut
    /// A history of the puzzle states, used for backtracking.
    pub(crate) history: Vec<Vec<Cell>>, // mut
    /// A precomputed map that stores, for each empty cell, the set of cells it can see by shooting a ray orthogonally until a non-empty cell is hit.
    pub(crate) rays: Vec<Option<Vec<usize>>>, // immutable
    /// A precomputed map that stores, for each cell, the set of its orthogonal in-bounds neighbours (regardless of cell type).
    pub(crate) orthos: Vec<Vec<usize>>, // immutable
}

impl FromStr for Puzzle {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let err = |msg| Err("Error parsing puzzle: ".to_string() + msg);

        if s.trim().is_empty() {
            return err("empty puzzle");
        }

        let width = s
            .lines()
            .next()
            .map(|line| line.chars().filter(|c| !c.is_whitespace()).count())
            .unwrap_or(0);
        let height = s.lines().count();
        let mut cells = Vec::with_capacity(width * height);

        for (row_no, line) in s.lines().enumerate() {
            let mut row_len: usize = 0;
            for (col_no, c) in line.chars().filter(|c| !c.is_whitespace()).enumerate() {
                let cell = match Cell::try_from(c) {
                    Ok(cell) => cell,

                    Err(e) => {
                        return err(format!("at ({}, {}): {}", row_no, col_no, e).as_str());
                    }
                };
                cells.push(cell);
                row_len += 1;
            }

            if row_len != width {
                return err(format!(
                    "inconsistent row length at line {}: expected {}, got {}",
                    row_no, width, row_len
                )
                .as_str());
            }
        }

        let precomputed = Puzzle::precompute(&cells, width, height);
        Ok(Puzzle {
            width,
            height,
            cells,
            history: Vec::new(),
            rays: precomputed.0,
            orthos: precomputed.1,
        })
    }
}

impl fmt::Display for Puzzle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let tl = '┏';
        let tr = '┓';
        let bl = '┗';
        let br = '┛';
        let outer_h = '━';
        let outer_v = '┃';
        let inner_h = '┈';
        let inner_v = '┊';
        let inner_x = '┼';

        let inner_width = self.width * 4 - 1;

        writeln!(f, "{}{}{}", tl, outer_h.to_string().repeat(inner_width), tr)?;

        for row in 0..self.height {
            write!(f, "{}", outer_v)?;
            for col in 0..self.width {
                if col > 0 {
                    write!(f, "{}", inner_v)?;
                }
                write!(f, " {} ", self.at(self.to_vec_idx(col, row)))?;
            }
            writeln!(f, "{}", outer_v)?;

            if row + 1 < self.height {
                write!(f, "{}", outer_v)?;
                for x in 0..self.width {
                    if x > 0 {
                        write!(f, "{}", inner_x)?;
                    }
                    write!(f, "{}", inner_h.to_string().repeat(3))?;
                }
                writeln!(f, "{}", outer_v)?;
            }
        }

        write!(f, "{}{}{}", bl, outer_h.to_string().repeat(inner_width), br)
    }
}

impl Puzzle {
    /// Precomputes two sets of data we want to use during solving:
    /// 1) For each empty cell, the set of cells it can see by shooting a ray orthogonally until a non-empty cell is hit.
    /// 2) For each cell, the set of its orthogonal in-bounds neighbours (regardless of cell type).
    fn precompute(
        cells: &Vec<Cell>,
        width: usize,
        height: usize,
    ) -> (Vec<Option<Vec<usize>>>, Vec<Vec<usize>>) {
        // eprintln!("Precomputing sees map and clue neighbours map...");
        let mut rays = Vec::with_capacity(cells.len());
        let mut orthos = Vec::with_capacity(cells.len());

        for vec_idx in 0..cells.len() {
            let cell = &cells[vec_idx];
            let neighs = Self::get_orthos(vec_idx, width, height);
            orthos.insert(vec_idx, neighs);

            match cell {
                Cell::Empty => {
                    let sees = Self::sees_to(&cells, width, height, vec_idx);
                    rays.insert(vec_idx, Some(sees));
                }
                _ => {
                    rays.insert(vec_idx, None);
                }
            }
        }

        (rays, orthos)
    }

    /// Convert a 2D index to a linear 1D index.
    fn to_vec_idx(&self, col: usize, row: usize) -> usize {
        row * self.width + col
    }
    fn from_vec_idx(&self, vec_idx: usize) -> (usize, usize) {
        (vec_idx / self.width, vec_idx % self.width)
    }

    /// Tries to mark a particular cell as DontPlace, verifying it is allowed.
    ///
    /// If modification is not allowed, returns Err(reason).
    /// If modification is allowed, returns Ok(true) if a change was made, otherwise Ok(false).
    fn try_mark_dont_place<'a>(
        &mut self,
        vec_idxs: impl Iterator<Item = &'a usize>,
    ) -> Result<bool, String> {
        let mut changes = false;
        for vec_idx in vec_idxs {
            let cell = self.at(*vec_idx);
            match cell {
                Cell::Empty => {
                    self.set(*vec_idx, Cell::DontPlace);
                    changes = true;
                }
                Cell::DontPlace | Cell::Lit => {
                    // do nothing, but don't error
                }
                _ => {
                    return Err(format!(
                        "Cell {:?}={:?} cannot be marked as DontPlace",
                        self.from_vec_idx(*vec_idx),
                        cell
                    ));
                }
            }
        }

        // Not yet returned, so no changes were made, but still valid
        Ok(changes)
    }

    /// Tries to mark a particular cell as Light, verifying it is allowed.
    ///
    /// If modification is not allowed, returns Err(reason).
    /// If modification is allowed, returns Ok(true) if a change was made, otherwise Ok(false).
    ///
    /// By placing a Light, we set the cells it can see as Lit.
    fn try_mark_light<'a>(
        &mut self,
        vec_idxs: impl Iterator<Item = &'a usize>,
    ) -> Result<bool, String> {
        let mut changes = false;

        for vec_idx in vec_idxs {
            let seen = self.rays[*vec_idx]
                .as_ref()
                .expect("empty cell should have precomputed sees map");

            // TODO: can I avoid clone here?
            let orthos = &self.orthos[*vec_idx].clone();

            let can_place = seen
                .iter()
                .all(|cell_idx| self.at(*cell_idx) != Cell::Light);

            if !can_place {
                return Err(format!(
                    "cell {:?} cannot be marked as Light: it sees another light",
                    self.from_vec_idx(*vec_idx),
                ));
            }

            let cell = self.at(*vec_idx);

            match cell {
                Cell::Empty => {
                    // mark everything that the cell sees as Lit
                    // TODO: can I avoid clone here?
                    let mark_as_lit = seen.clone();
                    match self.try_mark_lit(mark_as_lit.iter()) {
                        Err(err) => {
                            let (row, col) = self.from_vec_idx(*vec_idx);
                            return Err(format!(
                                "marking cell ({}, {}) as Light causes error: {}",
                                row, col, err
                            ));
                        }
                        // mark changes, but irrelevant since already done below and thus we have changes
                        Ok(_) => {}
                    }
                    // mark itself as Light
                    self.set(*vec_idx, Cell::Light);
                    // handle clue changes by placing a Light
                    for neigh in orthos {
                        let cell = self.at(*neigh);
                        let can_decrement =
                            matches!(cell, Cell::Clue1 | Cell::Clue2 | Cell::Clue3 | Cell::Clue4);
                        if can_decrement {
                            match self.try_decrement_clue(neigh) {
                                Ok(()) => {}
                                Err(err) => {
                                    let (row, col) = self.from_vec_idx(*neigh);
                                    return Err(format!(
                                        "marking cell ({}, {}) as Light causes error when decrementing clue at ({}, {})={:?}: {}",
                                        row, col, row, col, cell, err
                                    ));
                                }
                            }
                        }
                    }
                    changes = true;
                }
                Cell::Light => {
                    // do nothing, but don't error
                }
                _ => {
                    let (row, col) = self.from_vec_idx(*vec_idx);
                    return Err(format!(
                        "cell ({}, {})={:?} cannot be marked as Light",
                        row, col, cell
                    ));
                }
            }
        }

        // Not yet returned, so no changes were made, but still valid
        Ok(changes)
    }

    /// Tries to mark a particular cell as Lit, verifying it is allowed.
    /// If modification is not allowed, returns Err(reason).
    /// If modification is allowed, returns Ok(true) if a change was made, otherwise Ok(false).
    fn try_mark_lit<'a>(
        &mut self,
        vec_idxs: impl Iterator<Item = &'a usize>,
    ) -> Result<bool, String> {
        let mut changes = false;
        for vec_idx in vec_idxs {
            let cell = self.at(*vec_idx);
            match cell {
                Cell::Empty | Cell::DontPlace => {
                    self.set(*vec_idx, Cell::Lit);
                    changes = true;
                }
                Cell::Lit => {
                    // do nothing, but don't error
                }
                _ => {
                    return Err(format!(
                        "cell {:?}={:?} cannot be marked as Lit",
                        self.from_vec_idx(*vec_idx),
                        cell
                    ));
                }
            }
        }

        // Not yet returned, so no changes were made, but still valid
        Ok(changes)
    }

    /// Tries to decrement a single clue cell, verifying it is allowed.
    /// If modification is not allowed, returns Err(reason).
    /// If modification is allowed, returns Ok(()).
    fn try_decrement_clue<'a>(&mut self, vec_idx: &usize) -> Result<(), String> {
        let cell = self.at(*vec_idx);

        match cell.decrement() {
            Ok(new_cell) => {
                self.set(*vec_idx, new_cell);
                Ok(())
            }
            Err(err) => Err(format!(
                "cell {:?}={:?} cannot be decremented: {}",
                self.from_vec_idx(*vec_idx),
                cell,
                err
            )),
        }
    }

    fn handle_clue0(&mut self, vec_idx: usize) -> Result<bool, String> {
        let orthos = &self.orthos[vec_idx];
        let empty_orthos = orthos
            .iter()
            .filter(|idx| matches!(self.at(**idx), Cell::Empty | Cell::DontPlace))
            .cloned() // TODO: can I avoid this clone?
            .collect::<Vec<_>>();

        match self.try_mark_dont_place(empty_orthos.iter()) {
            Ok(res) => Ok(res),
            Err(err) => Err(err),
        }
    }

    fn handle_clue3(&mut self, vec_idx: usize) -> Result<bool, String> {
        let mut changes = false;
        // first the generic one
        match self.handle_clue_eq_neighs(vec_idx, 3) {
            Ok(res) => changes = changes | res,
            Err(err) => return Err(err),
        }

        // then diagonals
        let diags = Puzzle::get_diags(vec_idx, self.width, self.height)
            .into_iter()
            .filter(|i| matches!(self.at(*i), Cell::Empty | Cell::DontPlace))
            .collect::<Vec<_>>();
        match self.try_mark_dont_place(diags.iter()) {
            Ok(res) => changes = changes | res,
            Err(err) => return Err(err),
        }

        Ok(changes)
    }

    fn handle_clue_eq_neighs(&mut self, vec_idx: usize, n: usize) -> Result<bool, String> {
        let orthos = &self.orthos[vec_idx];
        let empty_orthos = orthos
            .iter()
            .filter(|idx| matches!(self.at(**idx), Cell::Empty | Cell::DontPlace))
            .cloned() // TODO: can I avoid this clone?
            .collect::<Vec<_>>();

        if empty_orthos.len() != n {
            return Ok(false);
        }

        match self.try_mark_light(empty_orthos.iter()) {
            Ok(res) => Ok(res),
            Err(err) => Err(err),
        }
    }

    fn handle_empty(&mut self, vec_idx: usize) -> Result<bool, String> {
        let seen = self.rays[vec_idx]
            .as_ref()
            .expect("Empty cell should have precomputed sees map");

        let cannot_see_empty = seen.iter().all(|idx| self.at(*idx) != Cell::Empty);
        if cannot_see_empty {
            match self.try_mark_light([vec_idx].iter()) {
                Ok(res) => return Ok(res),
                Err(err) => return Err(err),
            }
        }

        Ok(false)
    }

    fn handle_dont_place(&mut self, vec_idx: usize) -> Result<bool, String> {
        let seen = self.rays[vec_idx]
            .as_ref()
            .expect("Empty cell should have precomputed sees map");

        let seen_empties = seen
            .iter()
            .filter(|idx| self.at(**idx) == Cell::Empty)
            .collect::<Vec<_>>();

        if seen_empties.len() == 1 {
            let the_idx = *seen_empties[0];
            match self.try_mark_light([the_idx].iter()) {
                Ok(res) => return Ok(res),
                Err(err) => return Err(err),
            }
        }

        Ok(false)
    }

    // fn handle_clue(&mut self, vec_idx: usize, n: usize) -> Result<bool, String> {
    //     let mut changed = false;
    //     eprintln!("at init, changed = {:?}", &changed);

    //     let neighs = self
    //         .orthos
    //         .get(vec_idx)
    //         .expect("clue neighbours map should have entry for clue cell")
    //         .clone();

    //     let empty_neighs = neighs
    //         .into_iter()
    //         .filter(|idx| {
    //             let cell = self.at(*idx);
    //             cell == Cell::Empty || cell == Cell::DontPlace
    //         })
    //         .collect::<Vec<_>>();

    //     eprint!("\tneighs: {{");
    //     for neigh in &neighs {
    //         eprint!(" {}={:?} ", neigh, self.at(*neigh));
    //     }
    //     eprint!("}}");

    //     eprintln!("; changed = {:?}", changed);
    //     // For Clue3 we need to mark diagonals as DontPlace regardless
    //     if n == 3 {
    //         let diags = self.get_diags_by(vec_idx, |i| {
    //             matches!(self.at(i), Cell::Empty | Cell::DontPlace)
    //         });
    //         match self.try_mark(diags, Cell::DontPlace) {
    //             Ok(res) => changed = Self::update_changed(changed, res),
    //             Err(err) => return Err(err),
    //         }
    //     }

    //     if empty_neighs.len() != n {
    //         eprintln!("\t-> should not change, changes = {:?}", &changed);
    //         return Ok(changed);
    //     }

    //     // clue cell has precisely n neighbours that must be lights.

    //     // Mark all neighbours as Light
    //     // eprintln!("\tneighs -> Light");
    //     match self.try_mark(empty_neighs, Cell::Light) {
    //         Ok(res) => changed = Self::update_changed(changed, res),
    //         Err(err) => return Err(err),
    //     }

    //     // Decrease itself
    //     // eprintln!("\tclue itself -> Clue0");
    //     match self.try_mark(vec![vec_idx], Cell::Clue0) {
    //         Ok(res) => changed = Self::update_changed(changed, res),
    //         Err(err) => return Err(err),
    //     }

    //     // eprintln!("\tseen -> Lit");
    //     // Set seen lights as lit
    //     let lights_see_these = empty_neighs
    //         .into_iter()
    //         .flat_map(|vec_idx| {
    //             let light_sees = self
    //                 .rays
    //                 .get(vec_idx)
    //                 .expect("Light cell should have precomputed sees map")
    //                 .clone();
    //             light_sees
    //         })
    //         .filter(|lst| self.at(lst) == Cell::Empty || self.at(lst) == Cell::DontPlace)
    //         .collect::<Vec<_>>()
    //         .clone();
    //     match self.try_mark(lights_see_these, Cell::Lit) {
    //         Ok(res) => changed = Self::update_changed(changed, res),
    //         Err(err) => return Err(err),
    //     }

    //     eprint!("\tafter lights are placed: {{");
    //     for neigh in &neighs {
    //         eprint!(" {}={:?} ", neigh, self.at(*neigh));
    //     }
    //     eprintln!("}}");

    //     for light in &neighs {
    //         let light_neighs = self
    //             .orthos
    //             .get(light)
    //             .expect("Light cell should have precomputed neighbours map")
    //             .clone();
    //         eprint!("\t {} neighs with {{", light);
    //         for neigh in &light_neighs {
    //             eprint!(" {}={:?} ", neigh, self.at(*neigh));
    //         }
    //         eprintln!("}}");
    //     }

    //     // Decrease other clues neighbouring the lights
    //     let other_clues = empty_neighs
    //         .iter()
    //         .flat_map(|idx| {
    //             let neighs_of_neigh = self
    //                 .orthos
    //                 .get(&idx)
    //                 .expect("clue neighbours map should have entry for clue cell")
    //                 .clone();
    //             eprint!("\t\tneighs of {}: {{", idx);
    //             for neigh in &neighs_of_neigh {
    //                 eprint!(" {}={:?} ", neigh, self.at(*neigh));
    //             }
    //             eprintln!("}}");
    //             neighs_of_neigh
    //         })
    //         .filter(|idx| {
    //             matches!(
    //                 self.at(*idx),
    //                 Cell::Clue1 | Cell::Clue2 | Cell::Clue3 | Cell::Clue4
    //             )
    //         })
    //         .collect::<Vec<_>>()
    //         .clone();
    //     eprint!("\tDecrement: {{");
    //     for idx in &other_clues {
    //         eprint!(" {}={:?} ", idx, self.at(*idx));
    //     }
    //     eprintln!("}}");
    //     match self.try_decrement_clue(&other_clues) {
    //         Ok(()) => changed = Self::update_changed(changed, ChangesFound::Yes),
    //         Err(err) => return Err(err),
    //     }

    //     Ok(changed)
    // }

    fn solve_knowns_once(&mut self) -> Result<bool, String> {
        let mut changed = false;

        for vec_idx in 0..self.cells.len() {
            let cell = self.at(vec_idx);

            eprintln!("{:?} == {:?}", self.from_vec_idx(vec_idx), cell);
            match cell {
                // A clue 0 cell means that its orthogonal neighbours cannot be lights.
                Cell::Clue0 => match self.handle_clue0(vec_idx) {
                    Ok(res) => {
                        changed = changed | res;
                        if res {
                            eprintln!("changed!\n{}", self);
                        }
                    }
                    Err(err) => return Err(err),
                },

                Cell::Clue3 => match self.handle_clue3(vec_idx) {
                    Ok(res) => {
                        changed = changed | res;
                        if res {
                            eprintln!("changed!\n{}", self);
                        }
                    }
                    Err(err) => return Err(err),
                },

                Cell::Clue1 | Cell::Clue2 | Cell::Clue4 => {
                    let n = cell
                        .clue_value()
                        .expect("cell is guaranteed to be a clue cell with value > 0");
                    match self.handle_clue_eq_neighs(vec_idx, n) {
                        Ok(res) => {
                            changed = changed | res;
                            if res {
                                eprintln!("changed!\n{}", self);
                            }
                        }
                        Err(err) => return Err(err),
                    }
                }

                Cell::DontPlace => match self.handle_dont_place(vec_idx) {
                    Ok(res) => {
                        changed = changed | res;
                        if res {
                            eprintln!("changed!\n{}", self);
                        }
                    }
                    Err(err) => return Err(err),
                },

                Cell::Empty => match self.handle_empty(vec_idx) {
                    Ok(res) => {
                        changed = changed | res;
                        if res {
                            eprintln!("changed!\n{}", self);
                        }
                    }
                    Err(err) => return Err(err),
                },
                _ => {}
            }
        }

        Ok(changed)
    }

    pub fn solve(&mut self) -> Result<Puzzle, String> {
        eprintln!("Before solve: \n{}", self);
        match self.solve_knowns() {
            Ok(iterations) => {
                eprintln!("Finished solving knowns after {} iterations", iterations);
                Ok(self.clone())
            }
            Err(err) => Err(format!("Error while solving knowns: {}", err)),
        }
    }

    fn at(&self, vec_idx: usize) -> Cell {
        self.cells[vec_idx]
    }

    fn set(&mut self, vec_idx: usize, cell: Cell) {
        self.cells[vec_idx] = cell;
    }

    // TODO: implement these by guessing as "place light next to unsatisfied clue cell with most empty orthos"
    fn guess(&mut self) {
        self.history.push(self.cells.clone());
        todo!()
    }
    fn undo_guess(&mut self) -> bool {
        match self.history.pop() {
            Some(previous) => {
                self.cells = previous;
                true
            }
            None => false,
        }
    }

    // TODO: test this
    fn get_diags(vec_idx: usize, width: usize, height: usize) -> Vec<usize> {
        let mut diags = Vec::new();
        let (row, col) = (vec_idx / width, vec_idx % width);

        if row > 0 && col > 0 {
            diags.push((row - 1) * width + (col - 1));
        }
        if row > 0 && col + 1 < width {
            diags.push((row - 1) * width + (col + 1));
        }
        if row + 1 < height && col > 0 {
            diags.push((row + 1) * width + (col - 1));
        }
        if row + 1 < height && col + 1 < width {
            diags.push((row + 1) * width + (col + 1));
        }

        diags
    }

    // TODO: test this
    fn get_orthos(vec_idx: usize, width: usize, height: usize) -> Vec<usize> {
        let mut orthos = Vec::new();
        let (row, col) = (vec_idx / width, vec_idx % width);

        if row > 0 {
            orthos.push((row - 1) * width + col);
        }
        if row + 1 < height {
            orthos.push((row + 1) * width + col);
        }
        if col > 0 {
            orthos.push(row * width + (col - 1));
        }
        if col + 1 < width {
            orthos.push(row * width + (col + 1));
        }

        orthos
    }

    // TODO: test this
    fn sees_to(cells: &[Cell], width: usize, height: usize, vec_idx: usize) -> Vec<usize> {
        let mut sees = Vec::new();
        let (row, col) = (vec_idx / width, vec_idx % width);

        // up
        for r in (0..row).rev() {
            let vec_idx = r * width + col;
            if cells[vec_idx] != Cell::Empty {
                break;
            }
            sees.push(vec_idx);
        }

        // down
        for r in row + 1..height {
            let vec_idx = r * width + col;
            if cells[vec_idx] != Cell::Empty {
                break;
            }
            sees.push(vec_idx);
        }

        // left
        for c in (0..col).rev() {
            let vec_idx = row * width + c;
            if cells[vec_idx] != Cell::Empty {
                break;
            }
            sees.push(vec_idx);
        }

        // right
        for c in col + 1..width {
            let vec_idx = row * width + c;
            if cells[vec_idx] != Cell::Empty {
                break;
            }
            sees.push(vec_idx);
        }

        sees
    }

    fn solve_knowns(&mut self) -> Result<usize, String> {
        let mut iterations = 0;
        let mut done = false;
        while !done {
            // eprintln!("Iteration {}:", iterations);
            iterations += 1;
            // let copy = self.clone();
            match self.solve_knowns_once() {
                Ok(true) => {
                    // eprintln!("claim changes found");
                    // eprintln!("previous: \n{}", copy);
                    // eprintln!("current: \n{}", self);

                    // if copy == *self {
                    //     eprintln!("but no changes actually found");
                    //     done = true
                    // }
                }
                Ok(false) => {
                    // eprintln!("no changes");
                    done = true
                }
                Err(err) => return Err(err),
            }
        }

        Ok(iterations)
    }
}


// TODO: old tests, rewrite to avoid Idx {}
// #[cfg(test)]
// mod tests {
//     use super::*;

//     fn assert_idx_is(x: usize, y: usize, cell: &Cell, puzzle: &Puzzle) {
//         let idx = Idx { col: x, row: y };
//         assert_eq!(puzzle.at(idx), *cell);
//     }

//     fn assert_dimensions_are(height: usize, width: usize, puzzle: &Puzzle) {
//         assert_eq!(puzzle.width, width);
//         assert_eq!(puzzle.height, height);
//     }

//     #[test]
//     fn test_parse_puzzle() {
//         // valid puzzle to parse (not necessarily to solve) with all cell types
//         let input1 = "\
//             L.01\n\
//             .234\n\
//             .*x#\n";
//         let puzzle1 = Puzzle::from_str(input1).unwrap();
//         assert_dimensions_are(3, 4, &puzzle1);
//         assert_idx_is(0, 0, &Cell::Light, &puzzle1);
//         assert_idx_is(1, 0, &Cell::Empty, &puzzle1);
//         assert_idx_is(2, 0, &Cell::Clue0, &puzzle1);
//         assert_idx_is(3, 0, &Cell::Clue1, &puzzle1);
//         assert_idx_is(0, 1, &Cell::Empty, &puzzle1);
//         assert_idx_is(1, 1, &Cell::Clue2, &puzzle1);
//         assert_idx_is(2, 1, &Cell::Clue3, &puzzle1);
//         assert_idx_is(3, 1, &Cell::Clue4, &puzzle1);
//         assert_idx_is(0, 2, &Cell::Empty, &puzzle1);
//         assert_idx_is(1, 2, &Cell::Lit, &puzzle1);
//         assert_idx_is(2, 2, &Cell::DontPlace, &puzzle1);
//         assert_idx_is(3, 2, &Cell::Wall, &puzzle1);

//         // empty puzzle fails
//         let input2 = "";
//         assert!(Puzzle::from_str(input2).is_err());

//         // mismatched row lengths fail
//         let input3 = "\
//             ..\n\
//             .\n";
//         assert!(Puzzle::from_str(input3).is_err());
//     }

//     #[test]
//     fn test_idx_can_see_these() {
//         let puzzle = Puzzle::from_str(
//             "\
//             ....\n\
//             .#..\n\
//             ..#.\n\
//             ....\n",
//         )
//         .unwrap();
//         let dims = Idx {
//             col: puzzle.width,
//             row: puzzle.height,
//         };
//         let testcases: Vec<(Idx, Vec<Idx>)> = vec![
//             (
//                 // Top left sees all the way to the right and all the way down
//                 Idx { col: 0, row: 0 },
//                 vec![
//                     Idx { col: 0, row: 1 },
//                     Idx { col: 0, row: 2 },
//                     Idx { col: 0, row: 3 },
//                     Idx { col: 1, row: 0 },
//                     Idx { col: 2, row: 0 },
//                     Idx { col: 3, row: 0 },
//                 ],
//             ),
//             (
//                 // This cell can only see the top row due to the wall below it
//                 Idx { col: 1, row: 0 },
//                 vec![
//                     Idx { col: 0, row: 0 },
//                     Idx { col: 2, row: 0 },
//                     Idx { col: 3, row: 0 },
//                 ],
//             ),
//             (
//                 // This cell can see the top row, and a single cell below it
//                 Idx { col: 2, row: 0 },
//                 vec![
//                     Idx { col: 0, row: 0 },
//                     Idx { col: 1, row: 0 },
//                     Idx { col: 3, row: 0 },
//                     Idx { col: 2, row: 1 },
//                 ],
//             ),
//             (
//                 // Top right sees all the way to the left, and all the way down
//                 Idx { col: 3, row: 0 },
//                 vec![
//                     Idx { col: 0, row: 0 },
//                     Idx { col: 1, row: 0 },
//                     Idx { col: 2, row: 0 },
//                     Idx { col: 3, row: 1 },
//                     Idx { col: 3, row: 2 },
//                     Idx { col: 3, row: 3 },
//                 ],
//             ),
//         ];

//         for (idx, expected) in testcases {
//             // Testcase incorrect if expected indices don't occur in puzzle
//             expected.iter().for_each(|idx| {
//                 assert!(
//                     idx.is_valid_for(dims),
//                     "Testcase error: expected index {:?} is out of bounds for puzzle of width {} and height {}",
//                     idx, puzzle.width, puzzle.height
//                 );
//             });
//             let dims = Idx {
//                 col: puzzle.width,
//                 row: puzzle.height,
//             };
//             let is_wall = |i: Idx| {
//                 matches!(
//                     puzzle.at(i),
//                     Cell::Wall
//                         | Cell::Clue0
//                         | Cell::Clue1
//                         | Cell::Clue2
//                         | Cell::Clue3
//                         | Cell::Clue4
//                 )
//             };
//             let actual = idx.sees_to(dims, is_wall);

//             // Result incorrect if actual indices don't occur in puzzle
//             actual.iter().for_each(|idx| {
//                 assert!(
//                     idx.is_valid_for(dims),
//                     "Expected to only see indices within bounds, but got out-of-bounds index {:?} for puzzle of width {} and height {}",
//                     idx, puzzle.width, puzzle.height
//                 );
//             });

//             // Expect lengths to match, otherwise wrong
//             let actual_len = actual.len();
//             let expect_len = expected.len();
//             assert_eq!(
//                 actual_len, expect_len,
//                 "Length mismatch: expected to see {} cells from index {:?}, but actually saw {} cells",
//                 expect_len, idx, actual_len
//             );

//             let set_equal = actual.iter().all(|idx| expected.contains(idx))
//                 && expected.iter().all(|idx| actual.contains(idx));
//             assert!(
//                 set_equal,
//                 "Expected to see indices {:?} from index {:?}, but actually saw indices {:?}",
//                 expected, idx, actual
//             );
//         }
//     }

//     /// TODO: Before fixing the bugs above, I should write a proper test for solve_once, so I know what to work towards.
//     #[test]
//     fn test_solve_once() {
//         todo!()
//     }
// }
