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
