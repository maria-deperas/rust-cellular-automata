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

    /// niepoprawny napis reguły w notacji B/S, np. "B9/S23" albo "B3S23"
    #[error("Niepoprawna reguła '{rule}': {reason}")]
    InvalidRule { rule: String, reason: String },

    /// błąd odczytu pliku ze wzorcem
    #[error("Błąd odczytu pliku: {0}")]
    IoError(#[from] std::io::Error),
}

#[cfg(test)]
mod tests {
    use super::*;

    /// komunikat błędu zawiera dane z wariantu
    #[test]
    fn error_message_contains_details() {
        let error = Error::UnknownSymbol {
            symbol: 'x',
            line: 2,
            column: 5,
        };
        assert_eq!(
            error.to_string(),
            "Nieznany symbol 'x' w linii 2, kolumnie 5"
        );
    }

    /// std::io::Error zamienia się w Error::IoError przez #[from]
    #[test]
    fn io_error_converts() {
        let io = std::io::Error::new(std::io::ErrorKind::NotFound, "brak");
        let error: Error = io.into();
        assert!(matches!(error, Error::IoError(_))); // Error nie ma PartialEq -> matches!
    }
}
