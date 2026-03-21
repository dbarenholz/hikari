use std::fmt::{self};

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Cell {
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
            Self::Empty => write!(f, "{gray}.{reset}"),
            Self::Wall => write!(f, "#"),
            Self::Light => write!(f, "{green}L{reset}"),
            Self::Lit => write!(f, "{yellow}*{reset}"),
            Self::DontPlace => write!(f, "{red}x{reset}"),
            Self::Clue0 => write!(f, "{cyan}0{reset}"),
            Self::Clue1 => write!(f, "{cyan}1{reset}"),
            Self::Clue2 => write!(f, "{cyan}2{reset}"),
            Self::Clue3 => write!(f, "{cyan}3{reset}"),
            Self::Clue4 => write!(f, "{cyan}4{reset}"),
        }
    }
}

impl TryFrom<char> for Cell {
    type Error = String;

    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '.' => Ok(Self::Empty),
            '#' => Ok(Self::Wall),
            'L' => Ok(Self::Light),
            '*' => Ok(Self::Lit),
            'x' => Ok(Self::DontPlace),
            '0' => Ok(Self::Clue0),
            '1' => Ok(Self::Clue1),
            '2' => Ok(Self::Clue2),
            '3' => Ok(Self::Clue3),
            '4' => Ok(Self::Clue4),
            _ => Err(format!("Invalid cell character: '{c}'")),
        }
    }
}

impl Cell {
    pub const fn clue_value(self) -> Option<usize> {
        match self {
            Self::Clue0 => Some(0),
            Self::Clue1 => Some(1),
            Self::Clue2 => Some(2),
            Self::Clue3 => Some(3),
            Self::Clue4 => Some(4),
            _ => None,
        }
    }

    pub fn decrement(self) -> Result<Self, String> {
        match self {
            Self::Clue1 => Ok(Self::Clue0),
            Self::Clue2 => Ok(Self::Clue1),
            Self::Clue3 => Ok(Self::Clue2),
            Self::Clue4 => Ok(Self::Clue3),
            _ => Err(format!(
                "Cannot decrement cell {self:?} because it is not a clue cell with value > 0"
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
