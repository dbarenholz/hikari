use std::{
    fmt::{self}
};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub(crate) enum Cell {
    Empty,
    Light,
    Lit,
    DontPlace,
    Wall,
    Clue0,
    Clue1,
    Clue2,
    Clue3,
    Clue4,
}

impl fmt::Display for Cell {
    /// Pretty print a cell with terminal colors
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let red = "\x1b[38;5;1m";
        let green = "\x1b[38;5;2m";
        let yellow = "\x1b[38;5;3m";
        // let blue = "\x1b[38;5;4m";
        // let magenta = "\x1b[38;5;5m";
        let cyan = "\x1b[38;5;6m";
        // let white = "\x1b[38;5;7m";
        let gray = "\x1b[38;5;8m";
        let reset = "\x1b[0m";

        match self {
            Cell::Empty => write!(f, "{}{}{}", gray, '.', reset),
            Cell::Wall => write!(f, "#"),
            Cell::Light => write!(f, "{}{}{}", green, 'L', reset),
            Cell::Lit => write!(f, "{}{}{}", yellow, '*', reset),
            Cell::DontPlace => write!(f, "{}{}{}", red, 'x', reset),
            Cell::Clue0 => write!(f, "{}{}{}", cyan, '0', reset),
            Cell::Clue1 => write!(f, "{}{}{}", cyan, '1', reset),
            Cell::Clue2 => write!(f, "{}{}{}", cyan, '2', reset),
            Cell::Clue3 => write!(f, "{}{}{}", cyan, '3', reset),
            Cell::Clue4 => write!(f, "{}{}{}", cyan, '4', reset),
        }
    }
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Cell::Empty),
            '#' => Ok(Cell::Wall),
            'L' => Ok(Cell::Light),
            '*' => Ok(Cell::Lit),
            'x' => Ok(Cell::DontPlace),
            '0' => Ok(Cell::Clue0),
            '1' => Ok(Cell::Clue1),
            '2' => Ok(Cell::Clue2),
            '3' => Ok(Cell::Clue3),
            '4' => Ok(Cell::Clue4),
            _ => Err(format!("Invalid cell character: '{}'", c)),
        }
    }
}

impl Cell {
    pub(crate) fn clue_value(&self) -> Option<usize> {
        match self {
            Cell::Clue0 => Some(0),
            Cell::Clue1 => Some(1),
            Cell::Clue2 => Some(2),
            Cell::Clue3 => Some(3),
            Cell::Clue4 => Some(4),
            _ => None,
        }
    }

    pub(crate) fn decrement(&self) -> Result<Cell, String> {
        match self {
            Cell::Clue1 => Ok(Cell::Clue0),
            Cell::Clue2 => Ok(Cell::Clue1),
            Cell::Clue3 => Ok(Cell::Clue2),
            Cell::Clue4 => Ok(Cell::Clue3),
            _ => Err(format!(
                "Cannot decrement cell {:?} because it is not a clue cell with value > 0",
                self
            )),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_cell() {
        assert_eq!(Cell::try_from('.'), Ok(Cell::Empty));
        assert_eq!(Cell::try_from('#'), Ok(Cell::Wall));
        assert_eq!(Cell::try_from('L'), Ok(Cell::Light));
        assert_eq!(Cell::try_from('*'), Ok(Cell::Lit));
        assert_eq!(Cell::try_from('x'), Ok(Cell::DontPlace));
        assert_eq!(Cell::try_from('0'), Ok(Cell::Clue0));
        assert_eq!(Cell::try_from('1'), Ok(Cell::Clue1));
        assert_eq!(Cell::try_from('2'), Ok(Cell::Clue2));
        assert_eq!(Cell::try_from('3'), Ok(Cell::Clue3));
        assert_eq!(Cell::try_from('4'), Ok(Cell::Clue4));

        assert!(Cell::try_from(' ').is_err());
        assert!(Cell::try_from('\t').is_err());
        assert!(Cell::try_from('\n').is_err());
    }
}
