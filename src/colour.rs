use crate::cell::Cell;
use crate::grid::Grid;
use std::fmt;

/// powrót do domyślnego koloru
/// gdyt terminal widzi ESC[...m zmienia styl
const RESET: &str = "\x1B[0m";

/// lkista kolorów, których używamy
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TermColour {
    Red,
    Green,
    Yellow,
    Blue,
    Grey,
}

impl TermColour {
    /// zamieniua nazwę koloru na numer z tabeli ANSI
    pub fn ansi_code(&self) -> u8 {
        match self {
            TermColour::Red => 31,
            TermColour::Green => 32,
            TermColour::Yellow => 33,
            TermColour::Blue => 34,
            TermColour::Grey => 90,
        }
    }
}

/// struktura-krotka - drugi sposób wypisania tej samej siatki -> w koloracvh
/// 'a -> żyje najwyżej tak długo jak siatka, którą pożyczył
pub struct Coloured<'a, C: Cell>(pub &'a Grid<C>);

impl<C: Cell> fmt::Display for Coloured<'_, C> {
    /// wypisuje siatkę wiersz po wierszu, każdą komórkę w jej kolorze
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        // self.0 to opakowana siatka
        for row in self.0.rows() {
            // inny moduł -> nie widać prywatnego pola cells
            for cell in row {
                write_cell(f, cell)?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}

/// wypisuje jedną komórkę: w kolorze, jeśli go ma, inaczej sam znak
fn write_cell<C: Cell>(f: &mut fmt::Formatter, cell: &C) -> fmt::Result {
    match cell.colour() {
        // włącz kolor, wypisz znak, przywróć domyślny kolor
        Some(colour) => write!(f, "\x1B[{}m{}{RESET}", colour.ansi_code(), cell.to_char()),
        None => write!(f, "{}", cell.to_char()), // wypisuje sam znak, jak zwykły Display
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::rules::brain::BrainCell;
    use crate::rules::langton::{Colour, Direction, LangtonCell};
    use crate::rules::life::LifeCell;

    /// każdy automat ma oczekiwane kolory, stan pusty nie ma koloru
    #[test]
    fn colour_mapping() {
        assert_eq!(LifeCell::Dead.colour(), None);
        assert_eq!(LifeCell::Alive.colour(), Some(TermColour::Green));
        assert_eq!(BrainCell::Off.colour(), None);
        assert_eq!(BrainCell::On.colour(), Some(TermColour::Blue));
        assert_eq!(BrainCell::Dying.colour(), Some(TermColour::Red));
        assert_eq!(LangtonCell::Empty(Colour::White).colour(), None);
        assert_eq!(
            LangtonCell::Empty(Colour::Black).colour(),
            Some(TermColour::Grey)
        );
        let ant = LangtonCell::Ant(Colour::Black, Direction::Left);
        assert_eq!(ant.colour(), Some(TermColour::Red));
    }

    /// komórka z kolorem dostaje sekwencje ANSI, pusta zostaje zwykłym znakiem
    #[test]
    fn coloured_output() {
        let mut grid: Grid<LifeCell> = Grid::new(2, 1, EdgeMode::Dead);
        grid.set(1, 0, LifeCell::Alive).unwrap();
        assert_eq!(Coloured(&grid).to_string(), ".\x1B[32m#\x1B[0m\n");
    }

    /// siatka bez kolorowych komórek wygląda tak samo jak zwykły Display
    #[test]
    fn no_colour_same_as_display() {
        let grid: Grid<BrainCell> = Grid::new(3, 2, EdgeMode::Dead);
        assert_eq!(Coloured(&grid).to_string(), grid.to_string());
    }
}
