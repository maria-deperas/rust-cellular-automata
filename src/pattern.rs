use crate::cell::Cell;
use crate::error::Error;
use crate::grid::{EdgeMode, Grid};
use std::fs;
use std::path::Path;

/// tworzy siatkę z tekstu: linia to wiersz, znak to komórka
pub fn parse<C: Cell>(text: &str) -> Result<Grid<C>, Error> {
    let lines: Vec<&str> = text.lines().collect(); // dzielimy tekst na linie
    if lines.is_empty() || lines[0].is_empty() {
        return Err(Error::EmptyPattern);
    }

    let width = lines[0].chars().count();
    let height = lines.len();

    let mut grid = Grid::new(width, height, EdgeMode::Dead);

    for (y, line) in lines.iter().enumerate() {
        parse_row(&mut grid, y, line, width)?; // przerywamy parsowanie przy pierwszym błędzie i przekazujemy wyżej
    }
    Ok(grid)
}

/// wpisuje jedną linię tekstu do wiersza y siatki
fn parse_row<C: Cell>(grid: &mut Grid<C>, y: usize, line: &str, width: usize) -> Result<(), Error> {
    // wszytskie linie muszą mieć tyle samo znaków co pierwsza
    let found = line.chars().count();
    if found != width {
        return Err(Error::RaggedRows {
            line: y + 1,
            expected: width,
            found,
        });
    }

    for (x, ch) in line.chars().enumerate() {
        let Some(cell) = C::from_char(ch) else {
            return Err(Error::UnknownSymbol {
                // None -> nieznany znak dla danego automatu
                symbol: ch,
                line: y + 1,
                column: x + 1,
            });
        };
        grid.set(x, y, cell)?;
    }
    Ok(())
}

/// wczytuje wzorzec z pliku
pub fn load<C: Cell>(path: &Path) -> Result<Grid<C>, Error> {
    // błąd odczytu -> Error::IoError (#[from])
    let text: String = fs::read_to_string(path)?;
    parse(&text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rules::life::LifeCell;

    /// poprawny tekst daje siatkę o dobrych wymiarach i komórkach
    #[test]
    fn parse_builds_grid_from_text() {
        let grid: Grid<LifeCell> = parse(".#.\n###").unwrap();
        assert_eq!(grid.width(), 3);
        assert_eq!(grid.height(), 2);
        assert_eq!(grid.get(1, 0).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.get(0, 0).unwrap(), &LifeCell::Dead);
        assert_eq!(grid.get(2, 1).unwrap(), &LifeCell::Alive);
    }

    /// nieznany znak -> UnknownSymbol z numerem linii i kolumny
    #[test]
    fn parse_unknown_symbol() {
        let result: Result<Grid<LifeCell>, Error> = parse("..\n.x");
        assert!(matches!(
            result,
            Err(Error::UnknownSymbol {
                symbol: 'x',
                line: 2,
                column: 2
            })
        ));
    }

    /// linia innej długości niż pierwsza -> RaggedRows
    #[test]
    fn parse_ragged_rows() {
        let result: Result<Grid<LifeCell>, Error> = parse("...\n..");
        assert!(matches!(
            result,
            Err(Error::RaggedRows {
                line: 2,
                expected: 3,
                found: 2
            })
        ));
    }

    /// pusty tekst -> EmptyPattern
    #[test]
    fn parse_empty_pattern() {
        let result: Result<Grid<LifeCell>, Error> = parse("");
        assert!(matches!(result, Err(Error::EmptyPattern)));
    }

    /// nieistniejący plik -> IoError
    #[test]
    fn load_missing_file() {
        let result: Result<Grid<LifeCell>, Error> = load(Path::new("nie_ma_takiego_pliku.txt"));
        assert!(matches!(result, Err(Error::IoError(_))));
    }
}
