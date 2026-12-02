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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::EdgeMode;
    use crate::rules::life::{GameOfLife, LifeCell};

    /// nowa symulacja zaczyna od pokolenia 0
    #[test]
    fn starts_at_generation_zero() {
        let grid: Grid<LifeCell> = Grid::new(3, 3, EdgeMode::Dead);
        let sim = Simulation::new(grid, GameOfLife);
        assert_eq!(sim.generation(), 0);
    }

    /// step zwiększa licznik pokoleń i zmienia siatkę
    #[test]
    fn step_counts_generations_and_updates_grid() {
        let mut grid: Grid<LifeCell> = Grid::new(3, 3, EdgeMode::Dead);
        grid.set(1, 1, LifeCell::Alive).unwrap();
        let mut sim = Simulation::new(grid, GameOfLife);
        sim.step();
        sim.step();
        assert_eq!(sim.generation(), 2);
        // samotna komórka umiera w pierwszym kroku
        assert_eq!(sim.grid().get(1, 1).unwrap(), &LifeCell::Dead);
    }
}
