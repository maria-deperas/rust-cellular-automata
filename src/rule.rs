use crate::cell::Cell;
use crate::neighbourhood::Neighbourhood;

/// czym jest reguła
pub trait Rule<C: Cell> {
    /// Sąsiedztwo, z którego korzysta reguła
    fn neighbourhood(&self) -> Neighbourhood;
    /// Następny stan komórki, sąsiedzi w kolejności relative_positions
    fn next_state(&self, cell: &C, neighbours: &[C]) -> C;
}
