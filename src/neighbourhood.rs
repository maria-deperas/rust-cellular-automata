/// Rodzaj sąsiedztwa komórki
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Neighbourhood {
    /// 8 sąsiadów -> wszyscy dookoła
    Moore,
    /// 4 sąsiadów -> tylko w pionie i poziomie
    VonNeumann,
}

impl Neighbourhood {
    /// Przesunięcia sąsiadów (dx, dy) względem (0, 0), wiersz po wierszu od lewego górnego.
    pub fn relative_positions(&self) -> Vec<(i32, i32)> {
        match self {
            Neighbourhood::Moore => vec![
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, 0),
                (1, 0),
                (-1, 1),
                (0, 1),
                (1, 1),
            ],
            Neighbourhood::VonNeumann => vec![(0, -1), (-1, 0), (1, 0), (0, 1)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Moore ma 8 sąsiadów i nie zawiera (0, 0)
    #[test]
    fn moore_has_eight_neighbours() {
        let positions = Neighbourhood::Moore.relative_positions();
        assert_eq!(
            positions,
            vec![
                (-1, -1),
                (0, -1),
                (1, -1),
                (-1, 0),
                (1, 0),
                (-1, 1),
                (0, 1),
                (1, 1),
            ]
        );
    }

    /// von Neumann ma 4 sąsiadów: góra, lewo, prawo, dół, kolejność ma znaczenie
    #[test]
    fn von_neumann_has_four_neighbours() {
        let positions = Neighbourhood::VonNeumann.relative_positions();
        assert_eq!(positions, vec![(0, -1), (-1, 0), (1, 0), (0, 1)]);
    }
}
