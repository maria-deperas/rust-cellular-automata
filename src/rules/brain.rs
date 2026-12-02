use crate::cell::Cell;
use crate::colour::TermColour;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

/// stan komórki Brian's Brain
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum BrainCell {
    #[default]
    Off,
    On,
    Dying,
}

impl Cell for BrainCell {
    fn to_char(&self) -> char {
        match self {
            BrainCell::Off => '.',
            BrainCell::On => '#',
            BrainCell::Dying => 'o',
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(BrainCell::Off),
            '#' => Some(BrainCell::On),
            'o' => Some(BrainCell::Dying),
            _ => None, // nieznany symbol
        }
    }

    /// włączona - niebieska, umierająca - czerwona, wyłączona - bez koloru
    fn colour(&self) -> Option<TermColour> {
        match self {
            BrainCell::Off => None,
            BrainCell::On => Some(TermColour::Blue),
            BrainCell::Dying => Some(TermColour::Red),
        }
    }
}

pub struct BriansBrain;

impl Rule<BrainCell> for BriansBrain {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    fn next_state(&self, cell: &BrainCell, neighbours: &[BrainCell]) -> BrainCell {
        // liczba włączonych sąsiadów
        let mut on_count = 0;
        for &n in neighbours {
            if let BrainCell::On = n {
                on_count += 1;
            }
        }
        match (cell, on_count) {
            (&BrainCell::Off, 2) => BrainCell::On,
            (&BrainCell::On, _) => BrainCell::Dying,
            (&BrainCell::Dying, _) => BrainCell::Off,
            _ => BrainCell::Off,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    #[test]
    fn on_becomes_dying_then_off() {
        let mut grid: Grid<BrainCell> = Grid::new(5, 5, EdgeMode::Dead);
        grid.set(2, 2, BrainCell::On).unwrap();

        grid.step(&BriansBrain);
        assert_eq!(grid.get(2, 2).unwrap(), &BrainCell::Dying);
        assert_eq!(grid.get(1, 2).unwrap(), &BrainCell::Off);

        grid.step(&BriansBrain);
        assert_eq!(grid.get(2, 2).unwrap(), &BrainCell::Off);
    }

    #[test]
    fn off_with_two_on_neighbours_turns_on() {
        let mut grid: Grid<BrainCell> = Grid::new(5, 5, EdgeMode::Dead);
        grid.set(1, 2, BrainCell::On).unwrap();
        grid.set(3, 2, BrainCell::On).unwrap();

        grid.step(&BriansBrain);
        assert_eq!(grid.get(2, 2).unwrap(), &BrainCell::On);
        assert_eq!(grid.get(1, 2).unwrap(), &BrainCell::Dying);
    }
}
