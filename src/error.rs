#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Współrzędne ({x}, {y}) są poza siatką")]
    OutOfBounds { x: usize, y: usize },
}
