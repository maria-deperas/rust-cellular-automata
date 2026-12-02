use crate::cell::Cell;
use crate::error::Error;
use crate::grid::Grid;
use std::fmt;
use std::fs;
use std::path::Path;

/// wykryty cykl w ewolucji
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cycle {
    /// układ stały-> siatka nie zmienia się od pokolenia since
    /// pusta siatka, też jest układem stałym
    StillLife { since: usize },
    /// oscylator: od pokolenia since siatka powtarza się co period pokoleń
    Oscillator { period: usize, since: usize },
}

impl Cycle {
    /// tworzy odpowiedni wariant na podstawie okresu
    fn new(period: usize, since: usize) -> Cycle {
        if period == 1 {
            Cycle::StillLife { since }
        } else {
            Cycle::Oscillator { period, since }
        }
    }
}

/// opis cyklu po polsku
impl fmt::Display for Cycle {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Cycle::StillLife { since } => write!(f, "układ stały (od pokolenia {since})"),
            Cycle::Oscillator { period, since } => {
                write!(f, "oscylator o okresie {period} (od pokolenia {since})")
            }
        }
    }
}

/// liczba żywych komórek (stan inny niż domyślny)
pub fn live_cells<C: Cell>(grid: &Grid<C>) -> usize {
    let empty = C::default(); // komórka do porównań
    // flatten skleja wiersze w jeden ciąg komórek
    grid.rows().flatten().filter(|&cell| *cell != empty).count() // ile komórek przeszło przez filtr
}

/// zbiera dane o kolejnych pokoleniach: wykrywa cykl i liczy żywe komórki
#[derive(Debug, Default)]
pub struct Analysis {
    /// stan siatki z danego pokolenia
    seen: Vec<String>,
    /// pary (pokolenie, liczba żywych komórek)
    live_counts: Vec<(usize, usize)>,
    /// pierwszy wykryty cykl; None, dopóki nic się nie powtórzyło
    cycle: Option<Cycle>,
}

impl Analysis {
    /// pusta analiza, przed pierwszym pokoleniem
    pub fn new() -> Self {
        Self::default()
    }

    /// zapisuje stan siatki z pokolenia generation, woła się raz na każde pokolenie
    pub fn record<C: Cell>(&mut self, grid: &Grid<C>, generation: usize) {
        self.live_counts.push((generation, live_cells(grid))); // liczba żywych komórek
        // cykl już znaleziony -> nie trzeba dalej zapamiętywać stanów
        if self.cycle.is_some() {
            return;
        }
        let state = grid.to_string(); // siatka -> tekst, do porównania
        // position -> indeks pierwszego takiego samego stanu w historii, jeśli był
        match self.seen.iter().position(|old| *old == state) {
            Some(first) => self.cycle = Some(Cycle::new(generation - first, first)), // jest cykl, wybieramy jego typ
            None => self.seen.push(state), // dopisujemy na koniec historii
        }
    }

    /// wykryty cykl, jeśli już jakiś wystąpił
    /// Copy na Cycle -> zwraca kopię
    pub fn cycle(&self) -> Option<Cycle> {
        self.cycle
    }

    /// liczby żywych komórek -> pary (pokolenie, liczba)
    /// // zwraca pożyczony widok na wektpor bez kopiowania
    pub fn live_counts(&self) -> &[(usize, usize)] {
        &self.live_counts
    }

    /// dane w formacie CSV -> nagłówek i jedna linia na pokolenie
    pub fn to_csv(&self) -> String {
        let mut csv = String::from("generation,live_cells\n");
        for (generation, live) in &self.live_counts {
            csv.push_str(&format!("{generation},{live}\n"));
        }
        csv
    }

    /// zapisuje dane CSV do pliku, błąd zapisu -> Error::IoError
    pub fn write_csv(&self, path: &Path) -> Result<(), Error> {
        fs::write(path, self.to_csv())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::rules::life::{GameOfLife, LifeCell};
    use std::env;

    /// siatka 6x6 z żywymi komórkami w podanych miejscach
    fn grid_with(cells: &[(usize, usize)]) -> Grid<LifeCell> {
        let mut grid = Grid::new(6, 6, EdgeMode::Dead);
        for &(x, y) in cells {
            grid.set(x, y, LifeCell::Alive).unwrap();
        }
        grid
    }

    /// gra w życie przez `steps` pokoleń, każde zapisane w analizie
    fn analyse(mut grid: Grid<LifeCell>, steps: usize) -> Analysis {
        let mut analysis = Analysis::new();
        for generation in 0..=steps {
            analysis.record(&grid, generation);
            grid.step(&GameOfLife);
        }
        analysis
    }

    /// blok 2x2 jest układem stałym od pokolenia 0
    #[test]
    fn block_is_still_life() {
        let analysis = analyse(grid_with(&[(1, 1), (2, 1), (1, 2), (2, 2)]), 5);
        assert_eq!(analysis.cycle(), Some(Cycle::StillLife { since: 0 }));
    }

    /// blinker to oscylator o okresie 2
    #[test]
    fn blinker_has_period_two() {
        let analysis = analyse(grid_with(&[(1, 2), (2, 2), (3, 2)]), 5);
        let expected = Cycle::Oscillator {
            period: 2,
            since: 0,
        };
        assert_eq!(analysis.cycle(), Some(expected));
        assert_eq!(
            expected.to_string(),
            "oscylator o okresie 2 (od pokolenia 0)"
        );
    }

    /// trzy komórki w kształcie L po jednym kroku stają się blokiem
    #[test]
    fn tromino_becomes_block() {
        let analysis = analyse(grid_with(&[(1, 1), (2, 1), (1, 2)]), 5);
        assert_eq!(analysis.cycle(), Some(Cycle::StillLife { since: 1 }));
    }

    /// za mało pokoleń, żeby blinker wrócił -> brak cyklu
    #[test]
    fn no_cycle_yet() {
        let analysis = analyse(grid_with(&[(1, 2), (2, 2), (3, 2)]), 1);
        assert_eq!(analysis.cycle(), None);
    }

    /// liczenie żywych komórek i zawartość CSV
    #[test]
    fn live_counts_and_csv() {
        let analysis = analyse(grid_with(&[(1, 1), (2, 1), (1, 2)]), 2);
        assert_eq!(analysis.live_counts(), &[(0, 3), (1, 4), (2, 4)]);
        assert_eq!(analysis.to_csv(), "generation,live_cells\n0,3\n1,4\n2,4\n");
    }

    /// zapis CSV do pliku i błąd zapisu do nieistniejącego folderu
    #[test]
    fn write_csv_file() {
        let analysis = analyse(grid_with(&[(1, 1)]), 1);
        let path = env::temp_dir().join("pd1_analysis_test.csv");
        analysis.write_csv(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), analysis.to_csv());
        fs::remove_file(&path).unwrap();
        let bad = Path::new("nie_ma_takiego_folderu/plik.csv");
        assert!(matches!(analysis.write_csv(bad), Err(Error::IoError(_))));
    }
}
