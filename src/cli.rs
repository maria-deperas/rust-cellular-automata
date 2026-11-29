use clap::{Parser, ValueEnum};
use pd1::grid::EdgeMode;
use std::path::PathBuf;

/// symulator automatów komórkowych
#[derive(Parser)]
pub struct Args {
    /// reguła automatu
    #[arg(short, long, value_enum, default_value_t = RuleKind::GameOfLife)]
    pub rule: RuleKind,

    /// plik ze wzorcem (bez niego losowa siatka)
    #[arg(short, long)]
    pub pattern: Option<PathBuf>,

    /// szerokość siatki
    #[arg(short, long, default_value_t = 40)]
    pub width: usize,

    /// wysokość siatki
    #[arg(short = 'H', long, default_value_t = 20)]
    pub height: usize,

    /// zachowanie na krawędziach siatki
    #[arg(long, value_enum, default_value_t = EdgeKind::Dead)]
    pub edge: EdgeKind,

    /// liczba pokoleń do wykonania
    #[arg(long, default_value_t = 100)]
    pub steps: usize,

    /// opóźnienie między klatkami w ms
    #[arg(long, default_value_t = 200)]
    pub delay: u64,
}

/// dostępne reguły
#[derive(Clone, Copy, ValueEnum)]
pub enum RuleKind {
    #[value(name = "life")]
    GameOfLife,
    #[value(name = "brain")]
    BriansBrain,
    #[value(name = "ant")]
    LangtonsAnt,
}

/// tryb krawędzi z linii poleceń
#[derive(Clone, Copy, ValueEnum)]
pub enum EdgeKind {
    Dead,
    Wrap,
}

// zamienia tryb z cli na tryb biblioteki
impl From<EdgeKind> for EdgeMode {
    fn from(kind: EdgeKind) -> Self {
        match kind {
            EdgeKind::Dead => EdgeMode::Dead,
            EdgeKind::Wrap => EdgeMode::Wrap,
        }
    }
}
