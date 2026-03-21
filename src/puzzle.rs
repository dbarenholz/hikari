use std::{
    fmt::{self},
    str::FromStr,
};

/// An Akari puzzle.
#[derive(Debug, PartialEq, Eq, Clone)]
pub struct Puzzle {
    /// The width of the puzzle grid, immutable.
    pub(crate) width: usize,
    /// The height of the puzzle grid, immutable.
    pub(crate) height: usize,
    /// The cells of the puzzle grid, stored in row-major order.
    pub(crate) cells: Box<[u8]>, // mut
    /// A history of guesses: idx_changed, cells before change. Used for undoing guesses.
    pub(crate) history: Vec<(usize, Box<[u8]>)>, // mut
    /// A precomputed map that stores, for each empty cell, the set of cells it can see by shooting a ray orthogonally until a non-empty cell is hit.
    pub(crate) rays: Vec<Option<Vec<usize>>>, // immutable
    /// A precomputed map that stores, for each cell, the set of its orthogonal in-bounds neighbours (regardless of cell type).
    pub(crate) orthos: Vec<Vec<usize>>, // immutable
}

const CELL_CLUE_0: u8 = 0;
const CELL_CLUE_1: u8 = 1;
const CELL_CLUE_2: u8 = 2;
const CELL_CLUE_3: u8 = 3;
const CELL_CLUE_4: u8 = 4;
const CELL_WALL: u8 = 5;
const CELL_EMPTY: u8 = 6;
const CELL_DONT_PLACE: u8 = 7;
const CELL_LIT: u8 = 8;
const CELL_LIGHT: u8 = 9;

fn parse_cell(c: char) -> Result<u8, String> {
    match c {
        '0' => Ok(CELL_CLUE_0),
        '1' => Ok(CELL_CLUE_1),
        '2' => Ok(CELL_CLUE_2),
        '3' => Ok(CELL_CLUE_3),
        '4' => Ok(CELL_CLUE_4),
        '#' => Ok(CELL_WALL),
        '.' => Ok(CELL_EMPTY),
        'x' => Ok(CELL_DONT_PLACE),
        '*' => Ok(CELL_LIT),
        'L' => Ok(CELL_LIGHT),
        _ => Err(format!("Invalid cell character: '{}'", c)),
    }
}

fn fmt_cell(f: &mut fmt::Formatter, cell: u8) -> fmt::Result {
    let red = "\x1b[38;5;1m";
    let green = "\x1b[38;5;2m";
    let yellow = "\x1b[38;5;3m";
    // let blue = "\x1b[38;5;4m";
    // let magenta = "\x1b[38;5;5m";
    let cyan = "\x1b[38;5;6m";
    // let white = "\x1b[38;5;7m";
    let gray = "\x1b[38;5;8m";
    let reset = "\x1b[0m";

    match cell {
        CELL_EMPTY => write!(f, " {gray}.{reset} "),
        CELL_WALL => write!(f, " # "),
        CELL_LIGHT => write!(f, " {green}L{reset} "),
        CELL_LIT => write!(f, " {yellow}*{reset} "),
        CELL_DONT_PLACE => write!(f, " {red}x{reset} "),
        CELL_CLUE_0 => write!(f, " {cyan}0{reset} "),
        CELL_CLUE_1 => write!(f, " {cyan}1{reset} "),
        CELL_CLUE_2 => write!(f, " {cyan}2{reset} "),
        CELL_CLUE_3 => write!(f, " {cyan}3{reset} "),
        CELL_CLUE_4 => write!(f, " {cyan}4{reset} "),
        _ => write!(f, " ? "),
    }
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
                let cell = match parse_cell(c) {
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
            cells: cells.into_boxed_slice(),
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
                fmt_cell(f, self.at(self.to_1d_idx(col, row)))?;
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
    /// Reads a puzzle from a file at the given path.
    pub fn from_file(path: &str) -> Result<Self, String> {
        let contents = std::fs::read_to_string(path)
            .map_err(|e| format!("Error reading puzzle from file {}: {}", path, e))?;
        Self::from_str(&contents)
    }

    /// Precomputes two sets of data we want to use during solving:
    /// 1) For each empty cell, the set of cells it can see by shooting a ray orthogonally until a non-empty cell is hit.
    /// 2) For each cell, the set of its orthogonal in-bounds neighbours (regardless of cell type).
    fn precompute(
        cells: &[u8],
        width: usize,
        height: usize,
    ) -> (Vec<Option<Vec<usize>>>, Vec<Vec<usize>>) {
        let mut rays = Vec::with_capacity(cells.len());
        let mut orthos = Vec::with_capacity(cells.len());

        for vec_idx in 0..cells.len() {
            let cell = &cells[vec_idx];
            let neighs = Self::get_orthos(vec_idx, width, height);
            orthos.insert(vec_idx, neighs);

            match cell {
                6 => {
                    let sees = Self::sees_to(cells, width, height, vec_idx);
                    rays.insert(vec_idx, Some(sees));
                }
                _ => {
                    rays.insert(vec_idx, None);
                }
            }
        }

        (rays, orthos)
    }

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

    fn sees_to(cells: &[u8], width: usize, height: usize, vec_idx: usize) -> Vec<usize> {
        let mut sees = Vec::new();
        let (row, col) = (vec_idx / width, vec_idx % width);

        // up
        for r in (0..row).rev() {
            let vec_idx = r * width + col;
            if cells[vec_idx] != CELL_EMPTY {
                break;
            }
            sees.push(vec_idx);
        }

        // down
        for r in row + 1..height {
            let vec_idx = r * width + col;
            if cells[vec_idx] != CELL_EMPTY {
                break;
            }
            sees.push(vec_idx);
        }

        // left
        for c in (0..col).rev() {
            let vec_idx = row * width + c;
            if cells[vec_idx] != CELL_EMPTY {
                break;
            }
            sees.push(vec_idx);
        }

        // right
        for c in col + 1..width {
            let vec_idx = row * width + c;
            if cells[vec_idx] != CELL_EMPTY {
                break;
            }
            sees.push(vec_idx);
        }

        sees
    }

    /// Convert a 2D index to a linear 1D index.
    fn to_1d_idx(&self, col: usize, row: usize) -> usize {
        row * self.width + col
    }

    /// Convert a linear 1D index to a 2D index.
    fn to_2d_idx(&self, vec_idx: usize) -> (usize, usize) {
        (vec_idx / self.width, vec_idx % self.width)
    }

    /// Tries to mark cells as DontPlace.
    ///
    /// Valid cell types to mark DontPlace are:
    /// - Empty => should make changes.
    /// - DontPlace or Lit => should not make changes.
    ///
    /// returns Err(idx, msg) for first cell at idx that cannot be marked DontPlace
    /// returns Ok(true) if at least one cell was changed
    /// returns Ok(false) if no cells were changed
    fn try_mark_dont_place<'a>(
        &mut self,
        vec_idxs: impl Iterator<Item = &'a usize>,
    ) -> Result<bool, (usize, String)> {
        let mut changes = false;
        for vec_idx in vec_idxs {
            let cell = self.at(*vec_idx);
            match cell {
                CELL_EMPTY => {
                    self.set(*vec_idx, CELL_DONT_PLACE);
                    changes = true;
                }
                CELL_DONT_PLACE | CELL_LIT => {
                    // do nothing, but don't error
                }
                _ => {
                    return Err((
                        *vec_idx,
                        format!(
                            "Cell {:?}={:?} cannot be marked as DontPlace",
                            self.to_2d_idx(*vec_idx),
                            cell
                        ),
                    ));
                }
            }
        }

        // Not yet returned, so no changes were made, but still valid
        Ok(changes)
    }

    /// Tries to mark cells as Light.
    ///
    /// Valid cell types to mark Light are:
    /// - Empty => should make changes.
    /// - Light => should not make changes.
    ///
    /// Note that even if Empty is a valid cell type, the cell itself might not be valid due to it being able to see another Light.
    ///
    /// returns Err(idx, msg) for first cell at idx that cannot be marked Light
    /// returns Ok(true) if at least one cell was changed
    /// returns Ok(false) if no cells were changed
    fn try_mark_light<'a>(
        &mut self,
        vec_idxs: impl Iterator<Item = &'a usize>,
    ) -> Result<bool, (usize, String)> {
        let mut changes = false;

        for vec_idx in vec_idxs {
            let seen = self.rays[*vec_idx]
                .as_ref()
                .expect("empty cell should have precomputed sees map");

            // TODO: can I avoid clone here?
            let orthos = &self.orthos[*vec_idx].clone();

            let can_place = seen.iter().all(|cell_idx| self.at(*cell_idx) != CELL_LIGHT);

            if !can_place {
                return Err((
                    *vec_idx,
                    format!(
                        "cell {:?} cannot be marked as Light: it sees another light",
                        self.to_2d_idx(*vec_idx),
                    ),
                ));
            }

            let cell = self.at(*vec_idx);
            match cell {
                CELL_EMPTY => {
                    // mark everything that the cell sees as Lit
                    // TODO: can I avoid clone here?
                    for seen_idx in seen.clone().iter() {
                        let cell = self.at(*seen_idx);

                        match cell {
                            CELL_LIT => {}
                            CELL_EMPTY | CELL_DONT_PLACE => {
                                self.set(*seen_idx, CELL_LIT);
                                // changes = true;
                            }
                            _ => {
                                let (light_row, light_col) = self.to_2d_idx(*vec_idx);
                                let (seen_row, seen_col) = self.to_2d_idx(*seen_idx);
                                return Err((
                                    *vec_idx,
                                    format!(
                                        "marking cell ({}, {}) as Light causes error at ({}, {})={:?}: cell cannot be marked as Lit",
                                        light_row, light_col, seen_row, seen_col, cell
                                    ),
                                ));
                            }
                        }
                    }

                    // mark itself as Light
                    self.set(*vec_idx, CELL_LIGHT);
                    // handle clue changes by placing a Light
                    for clue_idx in orthos {
                        let cell = self.at(*clue_idx);
                        let can_decrement =
                            matches!(cell, CELL_CLUE_1 | CELL_CLUE_2 | CELL_CLUE_3 | CELL_CLUE_4);
                        if can_decrement {
                            let decremented = cell - 1;
                            self.set(*clue_idx, decremented);
                        }
                    }
                    changes = true;
                }
                CELL_LIGHT => {
                    // do nothing, but don't error
                }
                _ => {
                    let (row, col) = self.to_2d_idx(*vec_idx);
                    return Err((
                        *vec_idx,
                        format!(
                            "cell ({}, {})={:?} cannot be marked as Light",
                            row, col, cell
                        ),
                    ));
                }
            }
        }

        // Not yet returned, so no changes were made, but still valid
        Ok(changes)
    }

    fn handle_clue0(&mut self, vec_idx: usize) -> Result<bool, (usize, String)> {
        let orthos = &self.orthos[vec_idx];
        let empty_orthos = orthos
            .iter()
            .filter(|&&idx| matches!(self.at(idx), CELL_EMPTY | CELL_DONT_PLACE))
            .cloned() // TODO: can I avoid this clone?
            .collect::<Vec<_>>();

        match self.try_mark_dont_place(empty_orthos.iter()) {
            Ok(res) => Ok(res),
            Err(err) => Err(err),
        }
    }

    fn handle_clue3(&mut self, vec_idx: usize) -> Result<bool, (usize, String)> {
        let mut changes = false;
        // first the generic one
        match self.handle_clue_eq_neighs(vec_idx, 3) {
            Ok(res) => changes |= res,
            Err(err) => return Err(err),
        }

        // then diagonals
        let diags = Puzzle::get_diags(vec_idx, self.width, self.height)
            .into_iter()
            .filter(|i| matches!(self.at(*i), CELL_EMPTY | CELL_DONT_PLACE))
            .collect::<Vec<_>>();
        match self.try_mark_dont_place(diags.iter()) {
            Ok(res) => changes |= res,
            Err(err) => return Err(err),
        }

        Ok(changes)
    }

    fn handle_clue_eq_neighs(&mut self, vec_idx: usize, n: u8) -> Result<bool, (usize, String)> {
        let orthos = &self.orthos[vec_idx];
        let empty_orthos = orthos
            .iter()
            .filter(|&&idx| matches!(self.at(idx), CELL_EMPTY))
            .cloned() // TODO: can I avoid this clone?
            .collect::<Vec<_>>();

        // More than n empty orthos, we don't know anything
        if empty_orthos.len() > n.into() {
            return Ok(false);
        }

        // Less than n empty neighbours -- unsatisfiable clue cell
        if empty_orthos.len() < n.into() {
            return Err((
                vec_idx,
                format!(
                    "clue cell {:?} has value {}, but only {} empty orthogonal neighbours",
                    self.to_2d_idx(vec_idx),
                    n,
                    empty_orthos.len()
                ),
            ));
        }

        match self.try_mark_light(empty_orthos.iter()) {
            Ok(res) => Ok(res),
            Err(err) => Err(err),
        }
    }

    fn handle_empty(&mut self, vec_idx: usize) -> Result<bool, (usize, String)> {
        let seen = self.rays[vec_idx]
            .as_ref()
            .expect("Empty cell should have precomputed sees map");

        let cannot_see_empty = seen.iter().all(|idx| self.at(*idx) != CELL_EMPTY);
        if cannot_see_empty {
            match self.try_mark_light([vec_idx].iter()) {
                Ok(res) => return Ok(res),
                Err(err) => return Err(err),
            }
        }

        Ok(false)
    }

    fn handle_dont_place(&mut self, vec_idx: usize) -> Result<bool, (usize, String)> {
        let seen = self.rays[vec_idx]
            .as_ref()
            .expect("Empty cell should have precomputed sees map");

        // A cell that cannot host a light is already satisfied if a visible light exists.
        if seen.iter().any(|&idx| self.at(idx) == CELL_LIGHT) {
            self.set(vec_idx, CELL_LIT);
            return Ok(true);
        }

        let seen_empties = seen
            .iter()
            .filter(|&&idx| self.at(idx) == CELL_EMPTY)
            .collect::<Vec<_>>();

        // No visible light and no remaining place to put one -> unsatisfiable branch.
        if seen_empties.is_empty() {
            return Err((
                vec_idx,
                format!(
                    "cell {:?}=DontPlace cannot be lit: no visible Light and no visible Empty",
                    self.to_2d_idx(vec_idx)
                ),
            ));
        }

        if seen_empties.len() == 1 {
            let the_idx = *seen_empties[0];
            match self.try_mark_light([the_idx].iter()) {
                Ok(res) => return Ok(res),
                Err(err) => return Err(err),
            }
        }

        Ok(false)
    }

    fn solve_knowns_once(&mut self) -> Result<bool, (usize, String)> {
        let mut changed = false;

        for vec_idx in 0..self.cells.len() {
            let cell = self.at(vec_idx);
            // let mut cell_changes = false;

            match cell {
                // A clue 0 cell means that its orthogonal neighbours cannot be lights.
                CELL_CLUE_0 => match self.handle_clue0(vec_idx) {
                    Ok(res) => {
                        changed |= res;
                        // cell_changes = cell_changes | res;
                    }
                    Err(err) => return Err(err),
                },

                CELL_CLUE_3 => match self.handle_clue3(vec_idx) {
                    Ok(res) => {
                        changed |= res;
                        // cell_changes = cell_changes | res;
                    }
                    Err(err) => return Err(err),
                },

                CELL_CLUE_1 | CELL_CLUE_2 | CELL_CLUE_4 => {
                    let n = cell;
                    match self.handle_clue_eq_neighs(vec_idx, n) {
                        Ok(res) => {
                            changed |= res;
                            // cell_changes = cell_changes | res;
                        }
                        Err(err) => return Err(err),
                    }
                }

                CELL_DONT_PLACE => match self.handle_dont_place(vec_idx) {
                    Ok(res) => {
                        changed |= res;
                        // cell_changes = cell_changes | res;
                    }
                    Err(err) => return Err(err),
                },

                CELL_EMPTY => match self.handle_empty(vec_idx) {
                    Ok(res) => {
                        changed |= res;
                        // cell_changes = cell_changes | res;
                    }
                    Err(err) => return Err(err),
                },
                _ => {}
            }
            // if cell_changes {
            //     eprintln!(
            //         // "Changes at {:?} == {:?}:\n{}",
            //         "Changes at {:?} == {:?}",
            //         self.from_vec_idx(vec_idx),
            //         cell,
            //     );
            // }
        }

        Ok(changed)
    }

    fn at(&self, vec_idx: usize) -> u8 {
        self.cells[vec_idx]
    }

    fn set(&mut self, vec_idx: usize, cell: u8) {
        self.cells[vec_idx] = cell;
    }

    // All possible spots to guess a light, sorted by my opinion of likelihood.
    fn get_guess_candidates(&self) -> Vec<usize> {
        let mut candidates: Vec<usize> = Vec::new();

        // First all clue cells with empty orthos
        for vec_idx in 0..self.cells.len() {
            let cell = self.at(vec_idx);
            if matches!(cell, CELL_CLUE_1 | CELL_CLUE_2 | CELL_CLUE_3 | CELL_CLUE_4) {
                let orthos = &self.orthos[vec_idx];
                let empty_orthos = orthos
                    .iter()
                    .filter(|&&idx| matches!(self.at(idx), CELL_EMPTY))
                    .collect::<Vec<_>>();

                candidates.extend(empty_orthos);
            }
        }

        // Then other empty cells, sorted by how many empty cells they see
        let mut empty_cells = self
            .cells
            .iter()
            .enumerate()
            .filter(|&(idx, cell)| *cell == CELL_EMPTY && !candidates.contains(&idx))
            .map(|(idx, _)| idx)
            .collect::<Vec<_>>();

        // then sort by how many they sey, ascending
        empty_cells.sort_by_key(|idx| {
            let seen = self.rays[*idx]
                .as_ref()
                .expect("empty cell should have precomputed sees map");
            seen.iter()
                .filter(|&&seen_idx| self.at(seen_idx) == CELL_EMPTY)
                .count()
        });

        // add in reverse order (most empty cells seen first)
        candidates.extend(empty_cells.into_iter().rev());

        candidates
    }

    fn make_guess(&mut self, vec_idx: usize) -> Result<(), (usize, String)> {
        // store the guess
        self.history.push((vec_idx, self.cells.clone()));
        // then do the guess
        match self.try_mark_light([vec_idx].iter()) {
            Err((err_idx, msg)) => Err((
                vec_idx,
                format!(
                    "guessing cell {:?} as Light causes error due to {:?}=={:?}: {}",
                    self.to_2d_idx(vec_idx),
                    self.to_2d_idx(err_idx),
                    self.at(err_idx),
                    msg
                ),
            )),
            Ok(_) => Ok(()),
        }
    }

    fn undo_guess(&mut self) -> bool {
        match self.history.pop() {
            Some((vec_idx, prev_state)) => {
                // first restore previous cells
                self.cells = prev_state;
                // then set idx as don't place
                self.set(vec_idx, CELL_DONT_PLACE);

                // eprintln!(
                //     "previously incorrectly guessed {:?} as {:?}, setting to {:?}; remaining history length: {}",
                //     self.from_vec_idx(vec_idx),
                //     CELL_LIGHT,
                //     CELL_DONT_PLACE,
                //     self.history.len()
                // );
                true
            }
            None => false,
        }
    }

    fn solve_knowns(&mut self) -> Result<usize, (usize, String)> {
        let mut iterations = 0;
        let mut done = false;

        while !done {
            iterations += 1;
            // eprintln!("solve_knowns iteration {} ..", iterations);
            match self.solve_knowns_once() {
                Ok(true) => {}
                Ok(false) => done = true,
                Err(err) => return Err(err),
            }
        }

        Ok(iterations)
    }

    /// The puzzle is solved if:
    /// - there are no empty or dont place cells,
    /// - all clue cells are satisfied (have value 0),
    /// - no two light cells see each other.
    fn is_solved(&self) -> bool {
        let all_cells_ok = self
            .cells
            .iter()
            .all(|cell| matches!(*cell, CELL_LIGHT | CELL_LIT | CELL_WALL | CELL_CLUE_0));

        // verify no two light cells see each other
        let no_lights_see_each_other = self
            .cells
            .iter()
            .enumerate()
            .filter(|(_, cell)| **cell == CELL_LIGHT)
            .all(|(vec_idx, _)| {
                let seen = self.rays[vec_idx]
                    .as_ref()
                    .expect("empty cell should have precomputed sees map");
                seen.iter().all(|idx| self.at(*idx) != CELL_LIGHT)
            });

        all_cells_ok && no_lights_see_each_other
    }

    fn fixed_clue_nos(&self, original: Puzzle) -> Self {
        let mut new_cells = self.cells.clone();

        for (idx, cell) in self.cells.iter().enumerate() {
            if matches!(
                *cell,
                CELL_CLUE_0 | CELL_CLUE_1 | CELL_CLUE_2 | CELL_CLUE_3 | CELL_CLUE_4
            ) {
                new_cells[idx] = original.at(idx);
            }
        }

        Puzzle {
            width: self.width,
            height: self.height,
            cells: new_cells,
            history: self.history.clone(),
            rays: self.rays.clone(),
            orthos: self.orthos.clone(),
        }
    }

    pub fn solve(&mut self) -> Result<Puzzle, String> {
        // Keep a copy so we can put original clue numbers back
        let copy = self.clone();

        // let mut total_guesses = 0;
        // let mut total_wrong_guesses = 0;

        loop {
            match self.solve_knowns() {
                Ok(_iterations) => {
                    // eprintln!("Solve knowns done: {} iterations.\n{}", iterations, self)
                }
                Err((_err_idx, msg)) => {
                    // eprintln!(
                    //     "Error while solving knowns: {:?}={:?}: {}.\n{}",
                    //     self.from_vec_idx(err_idx),
                    //     self.at(err_idx),
                    //     msg,
                    //     self
                    // );
                    if self.history.is_empty() {
                        return Err(format!(
                            "No guesses made, but error while solving knowns: {}",
                            msg
                        ));
                    }

                    match self.undo_guess() {
                        true => {
                            // total_wrong_guesses += 1;
                            // eprintln!("have undone previous guess: {}.\n{}", msg, self);
                            continue;
                        }
                        false => {
                            return Err(format!(
                                "Error while solving knowns after guess, no history -- puzzle unsolvable: {}.\n{}",
                                msg, self
                            ));
                        }
                    }
                }
            } // solve_knowns

            if self.is_solved() {
                // eprintln!(
                //     "Puzzle solved in {} guesses ({} wrong guesses).\n{}",
                //     total_guesses, total_wrong_guesses, self
                // );
                return Ok(self.fixed_clue_nos(copy));
            } // is_solved

            let mut guess_ok = false;
            for candidate in self.get_guess_candidates() {
                // total_guesses += 1;
                // make a guess
                match self.make_guess(candidate) {
                    // Guess not allowed, so try next guess candidate.
                    Err((err_idx, msg)) => match self.undo_guess() {
                        true => {
                            // total_wrong_guesses += 1;
                            // eprintln!(
                            //     "Guess at {:?} failed due to {:?}={:?}, could undo: {}.\n{}",
                            //     self.from_vec_idx(candidate),
                            //     self.from_vec_idx(err_idx),
                            //     self.at(err_idx),
                            //     msg,
                            //     self
                            // );
                        }
                        false => {
                            return Err(format!(
                                "Guess at {:?} failed due to {:?}={:?}, no history -- puzzle unsolvable: {}.\n{}",
                                self.to_2d_idx(candidate),
                                self.to_2d_idx(err_idx),
                                self.at(err_idx),
                                msg,
                                self
                            ));
                        }
                    },
                    // Guess allowed, continue solving
                    Ok(_) => {
                        guess_ok = true;
                        // eprintln!(
                        //     "Guess {}: guessed {:?}==Light\n{}",
                        //     total_guesses,
                        //     self.from_vec_idx(candidate),
                        //     self
                        // );
                        break;
                    }
                }
            } // guess fst candidate

            if !guess_ok {
                match self.undo_guess() {
                    true => {
                        // total_wrong_guesses += 1;
                        // eprintln!(
                        //     "No valid guesses in current branch, backtracked; wrong guesses so far: {}.\n{}",
                        //     total_wrong_guesses, self
                        // );
                        continue;
                    }
                    false => {
                        return Err(format!(
                            "No valid guesses and no history to backtrack. Puzzle cannot be solved. Current state: \n{}",
                            self
                        ));
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_idx_is(x: usize, y: usize, cell: u8, puzzle: &Puzzle) {
        let vec_idx = Puzzle::to_1d_idx(puzzle, x, y);
        assert_eq!(
            puzzle.at(vec_idx),
            cell,
            "Expected cell at ({}, {}) to be {:?}, but got {:?}",
            y,
            x,
            cell,
            puzzle.at(vec_idx)
        );
    }

    fn assert_dimensions_are(height: usize, width: usize, puzzle: &Puzzle) {
        assert_eq!(puzzle.width, width);
        assert_eq!(puzzle.height, height);
    }

    fn assert_set_eq(mut a: Vec<usize>, mut b: Vec<usize>) {
        a.sort_unstable();
        b.sort_unstable();
        assert_eq!(a, b);
    }

    #[test]
    fn test_parse_puzzle() {
        // valid puzzle to parse (not necessarily to solve) with all cell types
        let input1 = "\
            L.01\n\
            .234\n\
            .*x#\n";
        let puzzle1 = Puzzle::from_str(input1).unwrap();
        assert_dimensions_are(3, 4, &puzzle1);
        assert_idx_is(0, 0, CELL_LIGHT, &puzzle1);
        assert_idx_is(1, 0, CELL_EMPTY, &puzzle1);
        assert_idx_is(2, 0, CELL_CLUE_0, &puzzle1);
        assert_idx_is(3, 0, CELL_CLUE_1, &puzzle1);
        assert_idx_is(0, 1, CELL_EMPTY, &puzzle1);
        assert_idx_is(1, 1, CELL_CLUE_2, &puzzle1);
        assert_idx_is(2, 1, CELL_CLUE_3, &puzzle1);
        assert_idx_is(3, 1, CELL_CLUE_4, &puzzle1);
        assert_idx_is(0, 2, CELL_EMPTY, &puzzle1);
        assert_idx_is(1, 2, CELL_LIT, &puzzle1);
        assert_idx_is(2, 2, CELL_DONT_PLACE, &puzzle1);
        assert_idx_is(3, 2, CELL_WALL, &puzzle1);

        // empty puzzle fails
        let input2 = "";
        assert!(Puzzle::from_str(input2).is_err());

        // mismatched row lengths fail
        let input3 = "\
            ..\n\
            .\n";
        assert!(Puzzle::from_str(input3).is_err());
    }

    #[test]
    fn test_get_diags() {
        let width = 4;
        let height = 3;

        // grid:
        // 0  1  2  3
        // 4  5  6  7
        // 8  9 10 11

        // 0 has 5 has diag
        assert_set_eq(Puzzle::get_diags(0, width, height), vec![5]);

        // 3 has 6 as diag
        assert_set_eq(Puzzle::get_diags(3, width, height), vec![6]);

        // 8 has 5 as diag
        assert_set_eq(Puzzle::get_diags(8, width, height), vec![5]);

        // 11 has 6 as diag
        assert_set_eq(Puzzle::get_diags(11, width, height), vec![6]);

        // 5 has 0, 2, 8, 10 as diags
        assert_set_eq(Puzzle::get_diags(5, width, height), vec![0, 2, 8, 10]);
    }

    #[test]
    fn test_get_orthos() {
        let width = 4;
        let height = 3;

        // grid:
        // 0  1  2  3
        // 4  5  6  7
        // 8  9 10 11

        // 0 has 1 and 4 as orthos
        assert_set_eq(Puzzle::get_orthos(0, width, height), vec![1, 4]);

        // 3 has 2 and 7 as orthos
        assert_set_eq(Puzzle::get_orthos(3, width, height), vec![2, 7]);

        // 8 has 4 and 9 as orthos
        assert_set_eq(Puzzle::get_orthos(8, width, height), vec![4, 9]);

        // 11 has 7 and 10 as orthos
        assert_set_eq(Puzzle::get_orthos(11, width, height), vec![7, 10]);

        // 5 has 1, 4, 6, 9 as orthos
        assert_set_eq(Puzzle::get_orthos(5, width, height), vec![1, 4, 6, 9]);
    }

    #[test]
    fn test_sees_to() {
        let width = 4;
        let height = 3;

        // grid idx:
        // 0  1  2  3
        // 4  5  6  7
        // 8  9 10 11

        // grid:
        // . . # .
        // . . . .
        // # . . .
        let cells = vec![
            CELL_EMPTY, CELL_EMPTY, CELL_WALL, CELL_EMPTY, CELL_EMPTY, CELL_EMPTY, CELL_EMPTY,
            CELL_EMPTY, CELL_WALL, CELL_EMPTY, CELL_EMPTY, CELL_EMPTY,
        ];

        // 0 sees 1 and 4
        assert_set_eq(Puzzle::sees_to(&cells, width, height, 0), vec![1, 4]);

        // 5 sees 1, 6, 7, 9, 4
        assert_set_eq(
            Puzzle::sees_to(&cells, width, height, 5),
            vec![1, 6, 7, 9, 4],
        );

        // 10 sees 6, 11, 9
        assert_set_eq(Puzzle::sees_to(&cells, width, height, 10), vec![6, 11, 9]);
    }
}
