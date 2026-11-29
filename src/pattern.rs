use crate::cell::Cell;
use crate::error::Error;
use crate::grid::{EdgeMode, Grid};
use std::fs;
use std::path::Path;

/// tworzy siatkę z tekstu: linia to wiersz, znak to komórka
pub fn parse<C: Cell>(text: &str) -> Result<Grid<C>, Error> {
    let lines: Vec<&str> = text.lines().collect();
    if lines.is_empty() || lines[0].is_empty() {
        return Err(Error::EmptyPattern);
    }

    let width = lines[0].chars().count();
    let height = lines.len();

    let mut grid = Grid::new(width, height, EdgeMode::Dead);

    for (y, line) in lines.iter().enumerate() {
        parse_row(&mut grid, y, line, width)?;
    }
    Ok(grid)
}

/// wpisuje jedną linię tekstu do wiersza y siatki
fn parse_row<C: Cell>(grid: &mut Grid<C>, y: usize, line: &str, width: usize) -> Result<(), Error> {
    let found = line.chars().count();
    if found != width {
        return Err(Error::RaggedRows {
            line: y,
            expected: width,
            found,
        });
    }

    for (x, ch) in line.chars().enumerate() {
        let Some(cell) = C::from_char(ch) else {
            return Err(Error::UnknownSymbol {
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
    // błąd odczytu -> Error::IoError
    let text: String = fs::read_to_string(path)?;
    parse(&text)
}
