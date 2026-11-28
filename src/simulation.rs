use crate::cell::Cell;
use crate::grid::Grid;
use crate::rule::Rule;

/// symulacja: siatka, reguła i licznik pokoleń
pub struct Simulation<C: Cell, R: Rule<C>> {
    grid: Grid<C>,
    rule: R,
    generation: usize,
}

impl<C: Cell, R: Rule<C>> Simulation<C, R> {
    /// nowa symulacja od pokolenia 0
    pub fn new(grid: Grid<C>, rule: R) -> Self {
        Simulation {
            grid,
            rule,
            generation: 0,
        }
    }

    /// wykonuje jeden krok symulacji
    pub fn step(&mut self) {
        self.grid.step(&self.rule);
        self.generation += 1;
    }

    /// aktualna siatka
    pub fn grid(&self) -> &Grid<C> {
        &self.grid
    }

    /// numer bieżącego pokolenia
    pub fn generation(&self) -> usize {
        self.generation
    }
}
