use crate::cell::Cell;
use crate::colour::TermColour;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Colour {
    White,
    Black,
}

impl Colour {
    // zmiana koloru na przeciwny
    fn flip(&self) -> Colour {
        match self {
            Colour::Black => Colour::White,
            Colour::White => Colour::Black,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

impl Direction {
    fn turn_right(&self) -> Direction {
        match self {
            Direction::Up => Direction::Right,
            Direction::Left => Direction::Up,
            Direction::Down => Direction::Left,
            Direction::Right => Direction::Down,
        }
    }

    fn turn_left(&self) -> Direction {
        match self {
            Direction::Up => Direction::Left,
            Direction::Right => Direction::Up,
            Direction::Down => Direction::Right,
            Direction::Left => Direction::Down,
        }
    }

    /// przesunięcie (dx, dy) o jeden krok w tym kierunku
    fn offset(&self) -> (i32, i32) {
        match self {
            Direction::Up => (0, -1), // y rośnie w dół
            Direction::Right => (1, 0),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub enum LangtonCell {
    Empty(Colour),
    Ant(Colour, Direction),
}

// #[default] działa tylko na wariantach bez danych
impl Default for LangtonCell {
    fn default() -> Self {
        LangtonCell::Empty(Colour::White)
    }
}

impl Cell for LangtonCell {
    // komórka -> znak
    fn to_char(&self) -> char {
        match self {
            LangtonCell::Empty(Colour::White) => '.',
            LangtonCell::Empty(Colour::Black) => '#',
            LangtonCell::Ant(Colour::White, Direction::Up) => '^',
            LangtonCell::Ant(Colour::White, Direction::Right) => '>',
            LangtonCell::Ant(Colour::White, Direction::Down) => 'v',
            LangtonCell::Ant(Colour::White, Direction::Left) => '<',
            LangtonCell::Ant(Colour::Black, Direction::Up) => 'U',
            LangtonCell::Ant(Colour::Black, Direction::Right) => 'R',
            LangtonCell::Ant(Colour::Black, Direction::Down) => 'D',
            LangtonCell::Ant(Colour::Black, Direction::Left) => 'L',
        }
    }

    // znak -> komórka
    fn from_char(c: char) -> Option<Self> {
        match c {
            '.' => Some(LangtonCell::Empty(Colour::White)),
            '#' => Some(LangtonCell::Empty(Colour::Black)),
            '^' => Some(LangtonCell::Ant(Colour::White, Direction::Up)),
            '>' => Some(LangtonCell::Ant(Colour::White, Direction::Right)),
            'v' => Some(LangtonCell::Ant(Colour::White, Direction::Down)),
            '<' => Some(LangtonCell::Ant(Colour::White, Direction::Left)),
            'U' => Some(LangtonCell::Ant(Colour::Black, Direction::Up)),
            'R' => Some(LangtonCell::Ant(Colour::Black, Direction::Right)),
            'D' => Some(LangtonCell::Ant(Colour::Black, Direction::Down)),
            'L' => Some(LangtonCell::Ant(Colour::Black, Direction::Left)),
            _ => None, // nieznany symbol
        }
    }

    // kolor w terminalu
    /// mrówka -> czerwona, czarne pole -> szare, białe pole -> bez koloru
    fn colour(&self) -> Option<TermColour> {
        match self {
            LangtonCell::Ant(..) => Some(TermColour::Red),
            LangtonCell::Empty(Colour::Black) => Some(TermColour::Grey),
            LangtonCell::Empty(Colour::White) => None,
        }
    }
}

pub struct LangtonsAnt;

impl Rule<LangtonCell> for LangtonsAnt {
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::VonNeumann
    }

    fn next_state(&self, cell: &LangtonCell, neighbours: &[LangtonCell]) -> LangtonCell {
        let colour = new_colour(cell);
        match incoming_ant(neighbours) {
            Some(d) => LangtonCell::Ant(colour, d),
            None => LangtonCell::Empty(colour),
        }
    }
}

/// nowy kierunek mrówki stojącej na komórce, None jeśli nie ma mrówki
fn moved_ant(cell: &LangtonCell) -> Option<Direction> {
    match cell {
        // d we wzorcu wyciąga kierunek z wariantu
        LangtonCell::Ant(Colour::White, d) => Some(d.turn_right()),
        LangtonCell::Ant(Colour::Black, d) => Some(d.turn_left()),
        LangtonCell::Empty(_) => None,
    }
}

/// kolor komórki w następnym kroku: mrówka odwraca kolor, na którym stała
fn new_colour(cell: &LangtonCell) -> Colour {
    match cell {
        LangtonCell::Empty(c) => *c,
        LangtonCell::Ant(c, _) => c.flip(),
    }
}

/// kierunek mrówki, która wchodzi na komórkę z sąsiedniej, None jeśli żadna
fn incoming_ant(neighbours: &[LangtonCell]) -> Option<Direction> {
    let positions = Neighbourhood::VonNeumann.relative_positions(); // pozycje sąsiadów względem mnie
    for i in 0..neighbours.len() {
        let (nx, ny) = positions[i];
        // sąsiad ma mrówkę -> w którą stronę pójdzie?
        if let Some(d) = moved_ant(&neighbours[i]) {
            let (dx, dy) = d.offset(); // o ile przesunie się mrówka
            // (0, 0) -> mrówka trafi na tą komórkę
            if nx + dx == 0 && ny + dy == 0 {
                return Some(d);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    // siatka 5x5 z jedną mrówką skierowaną w górę na białej komórce (x, 2)
    fn grid_with_ant(x: usize, mode: EdgeMode) -> Grid<LangtonCell> {
        let mut grid = Grid::new(5, 5, mode);
        grid.set(x, 2, LangtonCell::Ant(Colour::White, Direction::Up))
            .unwrap();
        grid
    }

    // mrówka na białej skręca w prawo, odwraca kolor i idzie do przodu
    #[test]
    fn ant_turns_right_and_moves() {
        let mut grid = grid_with_ant(2, EdgeMode::Dead);
        grid.step(&LangtonsAnt);
        assert_eq!(grid.get(2, 2).unwrap(), &LangtonCell::Empty(Colour::Black));
        assert_eq!(
            grid.get(3, 2).unwrap(),
            &LangtonCell::Ant(Colour::White, Direction::Right)
        );
    }

    // w trybie Dead mrówka wychodząca poza siatkę znika
    #[test]
    fn ant_vanishes_at_dead_edge() {
        let mut grid = grid_with_ant(4, EdgeMode::Dead);
        grid.step(&LangtonsAnt);
        let has_ant =
            (0..5).any(|y| (0..5).any(|x| matches!(grid.get(x, y).unwrap(), LangtonCell::Ant(..))));
        assert!(!has_ant);
    }

    // w trybie Wrap mrówka pojawia się po drugiej stronie
    #[test]
    fn ant_wraps_around() {
        let mut grid = grid_with_ant(4, EdgeMode::Wrap);
        grid.step(&LangtonsAnt);
        assert_eq!(grid.get(4, 2).unwrap(), &LangtonCell::Empty(Colour::Black));
        assert_eq!(
            grid.get(0, 2).unwrap(),
            &LangtonCell::Ant(Colour::White, Direction::Right)
        );
    }
}
