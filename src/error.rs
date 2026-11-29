#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Współrzędne ({x}, {y}) są poza siatką")]
    OutOfBounds { x: usize, y: usize },

    #[error("Nieznany symbol '{symbol}' w linii {line}, kolumnie {column}")]
    UnknownSymbol {
        symbol: char,
        line: usize,
        column: usize,
    },

    #[error("Linia {line} ma {found} znaków, oczekiwano {expected}")]
    RaggedRows {
        line: usize,
        expected: usize,
        found: usize,
    },

    #[error("Wzorzec jest pusty")]
    EmptyPattern,

    #[error("Wzorzec {width}x{height} nie mieści się na pozycji ({x}, {y})")]
    PatternDoesNotFit {
        x: usize,
        y: usize,
        width: usize,
        height: usize,
    },

    /// błąd odczytu pliku ze wzorcem
    #[error("Błąd odczytu pliku: {0}")]
    IoError(#[from] std::io::Error),
}
