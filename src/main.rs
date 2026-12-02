mod cli;

use clap::Parser;
use cli::{Args, RuleChoice};
use pd1::cell::Cell;
use pd1::error::Error;
use pd1::grid::Grid;
use pd1::pattern::load;
use pd1::rule::Rule;
use pd1::rules::brain::{BrainCell, BriansBrain};
use pd1::rules::langton::{Colour, Direction, LangtonCell, LangtonsAnt};
use pd1::rules::life::{GameOfLife, LifeCell};
use pd1::simulation::Simulation;
use std::path::Path;
use std::process::ExitCode;
use std::thread;
use std::time::Duration;
use pd1::colour::Coloured;

/// odsetek żywych komórek w losowej siatce
const DENSITY: f64 = 0.3;

/// uruchamia aplikację i zwraca kod wyjścia
fn main() -> ExitCode {
    let args = Args::parse();
    match run_app(&args) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("Błąd: {e}");
            ExitCode::FAILURE
        }
    }
}

/// wybiera automat i uruchamia symulację
fn run_app(args: &Args) -> Result<(), Error> {
    match args.rule {
        RuleChoice::GameOfLife => {
            let grid = start_grid(args, &LifeCell::Alive)?;
            run(Simulation::new(grid, GameOfLife), args);
        }
        RuleChoice::BriansBrain => {
            let grid = start_grid(args, &BrainCell::On)?;
            run(Simulation::new(grid, BriansBrain), args);
        }
        RuleChoice::LangtonsAnt => {
            let grid = ant_grid(args)?;
            run(Simulation::new(grid, LangtonsAnt), args);
        }
        // reguła B/S -> komórki jak w life
        RuleChoice::LifeLike(rule) => {
            let grid = start_grid(args, &LifeCell::Alive)?;
            run(Simulation::new(grid, rule), args);
        }
    }
    Ok(())
}

/// siatka z wzorcem z pliku na środku
fn from_file<C: Cell>(args: &Args, path: &Path) -> Result<Grid<C>, Error> {
    let pattern = load(path)?;
    let mut grid = Grid::new(args.width, args.height, args.edge.into());
    grid.paste_centered(&pattern)?;
    Ok(grid)
}

/// siatka startowa -> wzorzec z pliku na środku albo losowa
fn start_grid<C: Cell>(args: &Args, alive: &C) -> Result<Grid<C>, Error> {
    match &args.pattern {
        Some(path) => from_file(args, path),
        None => Ok(Grid::random(
            args.width,
            args.height,
            args.edge.into(),
            alive,
            DENSITY,
        )),
    }
}

/// siatka dla mrówki -> wzorzec z pliku albo jedna mrówka na środku
fn ant_grid(args: &Args) -> Result<Grid<LangtonCell>, Error> {
    match &args.pattern {
        Some(path) => from_file(args, path),
        None => {
            let mut grid = Grid::new(args.width, args.height, args.edge.into());
            grid.set(
                args.width / 2,
                args.height / 2,
                LangtonCell::Ant(Colour::White, Direction::Up),
            )?;
            Ok(grid)
        }
    }
}

/// wyświetla kolejne pokolenia w terminalu
fn run<C: Cell, R: Rule<C>>(mut sim: Simulation<C, R>, args: &Args) {
    for _ in 0..=args.steps {
        print!("\x1B[2J\x1B[H");
        println!("pokolenie {}", sim.generation());
        // kolory z biblioteki (Cell::colour), tu tylko wybór sposobu wypisania
        if args.colour {
            print!("{}", Coloured(sim.grid()));
        } else {
            print!("{}", sim.grid());
        }
        thread::sleep(Duration::from_millis(args.delay));
        sim.step();
    }
}
