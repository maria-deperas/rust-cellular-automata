use rand::RngExt;

use crate::cell::Cell;
use crate::error::Error;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use rand::Rng;
use std::fmt;

/// siatka komórek o rozmiarze ustalanym w czasie działania
pub struct Grid<C: Cell> {
    // komórka (x, y) leży pod indeksem y * width + x
    cells: Vec<C>,
    width: usize,
    height: usize,
    edge_mode: EdgeMode,
}

/// Sposób traktowania komórek poza siatką
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum EdgeMode {
    Dead, // komórki poza siatką mają wartość domyślną
    Wrap, // siatka jest torusem
}

impl<C: Cell> Grid<C> {
    /// tworzy siatkę o podanych wymiarach, wypełnioną komórkami domyślnymi
    pub fn new(width: usize, height: usize, edge_mode: EdgeMode) -> Self {
        let cells = vec![C::default(); width * height];
        Self {
            cells,
            width,
            height,
            edge_mode,
        }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// zwraca indeks komórki w wektorze lub błąd jeśli współrzędne są poza siatką
    fn index(&self, x: usize, y: usize) -> Result<usize, Error> {
        if x >= self.width || y >= self.height {
            return Err(Error::OutOfBounds { x, y });
        }
        Ok(y * self.width + x)
    }

    /// zwraca referencję do komórki w podanych współrzędnych lub zwraca błąd jeśli współrzędne są poza siatką
    pub fn get(&self, x: usize, y: usize) -> Result<&C, Error> {
        let index = self.index(x, y)?;
        Ok(&self.cells[index])
    }

    /// ustawia komórkę w podanych współrzędnych lub zwraca błąd jeśli współrzędne są poza siatką
    pub fn set(&mut self, x: usize, y: usize, cell: C) -> Result<(), Error> {
        let index = self.index(x, y)?;
        self.cells[index] = cell;
        Ok(())
    }

    /// zwraca stan sąsiada komórki (x, y) przesuniętego o (dx, dy)
    fn neighbour(&self, x: usize, y: usize, dx: i32, dy: i32) -> C {
        let nx = (x as i32) + dx;
        let ny = (y as i32) + dy;
        let (w, h) = (self.width as i32, self.height as i32);

        match self.edge_mode {
            EdgeMode::Wrap => {
                let wx = ((nx + w) % w) as usize;
                let wy = ((ny + h) % h) as usize;
                self.cells[wy * self.width + wx].clone()
            }
            EdgeMode::Dead => {
                if nx < 0 || nx >= w || ny < 0 || ny >= h {
                    C::default()
                } else {
                    self.cells[ny as usize * self.width + nx as usize].clone()
                }
            }
        }
    }

    /// Sąsiedzi komórki (x, y) w kolejności relative_positions
    fn neighbours(&self, x: usize, y: usize, neighbourhood: Neighbourhood) -> Vec<C> {
        neighbourhood
            .relative_positions()
            .into_iter()
            .map(|(dx, dy)| self.neighbour(x, y, dx, dy))
            .collect()
    }

    /// Oblicza następne pokolenie według reguły rule
    pub fn step<R: Rule<C>>(&mut self, rule: &R) {
        let mut new_cells: Vec<C> = Vec::new();
        let (w, h) = (self.width, self.height);
        for y in 0..h {
            for x in 0..w {
                let neighbours = self.neighbours(x, y, rule.neighbourhood());
                let cell = &self.cells[y * w + x];
                new_cells.push(rule.next_state(cell, &neighbours));
            }
        }
        self.cells = new_cells;
    }

    /// wkleja wzorzec lewym górnym rogiem na (x, y) albo zwraca błąd, gdy się nie mieści
    pub fn paste(&mut self, pattern: &Grid<C>, x: usize, y: usize) -> Result<(), Error> {
        // czy wzorzec mieści się w poziomie i w pionie
        if x + pattern.width() > self.width || y + pattern.height() > self.height {
            return Err(Error::PatternDoesNotFit {
                x,
                y,
                width: pattern.width(),
                height: pattern.height(),
            });
        }

        // przepisz każdą komórkę wzorca z przesunięciem o (x, y)
        for py in 0..pattern.height() {
            for px in 0..pattern.width() {
                self.set(x + px, y + py, pattern.get(px, py)?.clone())?;
            }
        }

        Ok(())
    }

    /// losowa siatka: każda komórka to alive z prawdopodobieństwem density
    pub fn random(
        width: usize,
        height: usize,
        edge_mode: EdgeMode,
        alive: &C,
        density: f64,
    ) -> Self {
        let mut rng = rand::rng();
        let mut grid = Self::new(width, height, edge_mode);
        for cell in grid.cells.iter_mut() {
            // random_bool panikuje, gdy density jest spoza 0.0 - 1.0 -> clamp
            if rng.random_bool(density.clamp(0.0, 1.0)) {
                *cell = alive.clone();
            }
        }
        grid
    }

    /// wkleja wzorzec na środek siatki
    pub fn paste_centered(&mut self, pattern: &Grid<C>) -> Result<(), Error> {
        if pattern.width > self.width || pattern.height > self.height {
            return Err(Error::PatternDoesNotFit {
                x: 0,
                y: 0,
                width: pattern.width,
                height: pattern.height,
            });
        }
        let x = (self.width - pattern.width) / 2;
        let y = (self.height - pattern.height) / 2;
        self.paste(pattern, x, y)
    }
}

impl<C: Cell> fmt::Display for Grid<C> {
    /// wypisuje siatkę
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let (w, h) = (self.width, self.height);
        for y in 0..h {
            for x in 0..w {
                write!(f, "{}", self.cells[y * w + x].to_char())?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
