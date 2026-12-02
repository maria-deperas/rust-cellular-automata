use clap::{Parser, ValueEnum};
use pd1::error::Error;
use pd1::grid::EdgeMode;
use pd1::rules::lifelike::LifeLike;
use std::path::PathBuf;

/// symulator automatów komórkowych
#[derive(Parser)]
pub struct Args {
    /// reguła automatu: life, brain, ant lub napis B/S
    // value_parser -> clap zamienia tekst na RuleChoice funkcją parse_rule
    #[arg(short, long, value_parser = parse_rule, default_value = "life")]
    pub rule: RuleChoice,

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

    /// wyświetla stany komórek w kolorach
    #[arg(long)]
    pub colour: bool,

    /// plik CSV na liczbę żywych komórek w każdym pokoleniu
    #[arg(long)]
    pub csv: Option<PathBuf>,
}

/// reguła wybrana w linii poleceń
/// ValueEnum już nie wystarczy, bo LifeLike niesie dane
#[derive(Clone, Copy)]
pub enum RuleChoice {
    GameOfLife,
    BriansBrain,
    LangtonsAnt,
    /// reguła z napisu B/S
    LifeLike(LifeLike),
}

/// tekst z --rule -> RuleChoice
fn parse_rule(text: &str) -> Result<RuleChoice, Error> {
    match text {
        "life" => Ok(RuleChoice::GameOfLife),
        "brain" => Ok(RuleChoice::BriansBrain),
        "ant" => Ok(RuleChoice::LangtonsAnt),
        _ => match LifeLike::parse(text) {
            Ok(rule) => Ok(RuleChoice::LifeLike(rule)), // pakujemy regułę w wariant RuleChoice::LifeLike
            Err(e) => Err(e),
        },
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    /// bez opcji -> wartości domyślne
    #[test]
    fn default_args() {
        let args = Args::try_parse_from(["pd1"]).unwrap();
        assert!(matches!(args.rule, RuleChoice::GameOfLife));
        assert!(matches!(args.edge, EdgeKind::Dead));
        assert_eq!(args.width, 40);
        assert_eq!(args.height, 20);
        assert!(args.pattern.is_none());
    }

    /// opcje z linii poleceń trafiają do odpowiednich pól
    #[test]
    fn parses_given_args() {
        let args =
            Args::try_parse_from(["pd1", "--rule", "ant", "--edge", "wrap", "-H", "7"]).unwrap();
        assert!(matches!(args.rule, RuleChoice::LangtonsAnt));
        assert_eq!(EdgeMode::from(args.edge), EdgeMode::Wrap);
        assert_eq!(args.height, 7);
    }

    /// nieznana reguła -> błąd clap, a nie panika
    #[test]
    fn unknown_rule_is_error() {
        assert!(Args::try_parse_from(["pd1", "--rule", "xyz"]).is_err());
    }

    /// stałe nazwy dają odpowiednie warianty
    #[test]
    fn parses_named_rules() {
        assert!(matches!(parse_rule("life"), Ok(RuleChoice::GameOfLife)));
        assert!(matches!(parse_rule("brain"), Ok(RuleChoice::BriansBrain)));
        assert!(matches!(parse_rule("ant"), Ok(RuleChoice::LangtonsAnt)));
    }

    /// napis B/S daje wariant LifeLike, a zły napis - błąd z biblioteki
    #[test]
    fn parses_bs_strings() {
        assert!(matches!(parse_rule("B36/S23"), Ok(RuleChoice::LifeLike(_))));
        assert!(matches!(
            parse_rule("B9/S23"),
            Err(Error::InvalidRule { .. })
        ));
    }
}
