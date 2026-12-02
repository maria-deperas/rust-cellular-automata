use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use crate::colour::TermColour;

/// stan komórki gry w życie
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum LifeCell {
    #[default]
    Dead,
    Alive,
}

impl Cell for LifeCell {
    fn to_char(&self) -> char {
        match self {
            LifeCell::Dead => '.',
            LifeCell::Alive => '#',
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(LifeCell::Dead),
            '#' => Some(LifeCell::Alive),
            _ => None, // nieznany symbol
        }
    }

    /// żywa komórka jest zielona, martwa ma zwykły kolor
    fn colour(&self) -> Option<TermColour> {
        match self {
            LifeCell::Dead => None,
            LifeCell::Alive => Some(TermColour::Green),
        }
    }
}

pub struct GameOfLife;

impl Rule<LifeCell> for GameOfLife {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        // liczba żywych sąsiadów
        let mut alive_count = 0;
        for &n in neighbours {
            if let LifeCell::Alive = n {
                alive_count += 1;
            }
        }
        match (cell, alive_count) {
            (&LifeCell::Dead, 3) => LifeCell::Alive,
            (&LifeCell::Alive, 2 | 3) => LifeCell::Alive,
            _ => LifeCell::Dead,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    #[test]
    fn blinker_oscillates() {
        let mut grid: Grid<LifeCell> = Grid::new(5, 5, EdgeMode::Dead);
        grid.set(1, 2, LifeCell::Alive).unwrap();
        grid.set(2, 2, LifeCell::Alive).unwrap();
        grid.set(3, 2, LifeCell::Alive).unwrap();
        grid.step(&GameOfLife);
        assert_eq!(grid.get(2, 1).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.get(2, 2).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.get(2, 3).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.get(1, 2).unwrap(), &LifeCell::Dead);
        assert_eq!(grid.get(3, 2).unwrap(), &LifeCell::Dead);
    }
}
