use crate::error::Error;
use crate::neighbourhood::Neighbourhood;
use crate::rule::Rule;
use crate::rules::life::LifeCell;

/// największa możliwa liczba żywych sąsiadów w sąsiedztwie Moore'a
const MAX_NEIGHBOURS: usize = 8;

/// true pod indeksem n, jeśli liczba n jest wymieniona w napisie
type Counts = [bool; MAX_NEIGHBOURS + 1];

/// oba pola mają zawsze znaczenie -> struct a nie enum
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LifeLike {
    birth: Counts,
    survive: Counts,
}

impl LifeLike {
    /// tworzy regułę z napisu, każda cyfra musi być z zakresu 0-8, listy cyfr mogą być puste
    pub fn parse(text: &str) -> Result<LifeLike, Error> {
        // dzielimy napis na dokładnie dwie części po pierwszym znaku '/'
        let Some((b_part, s_part)) = text.trim().split_once('/') else {
            return Err(invalid(text, "brak znaku '/' rozdzielającego części B i S"));
        };
        // każda część musi zaczynać się od swojej litery, dalej są same cyfry
        let birth = parse_counts(text, b_part, 'B')?;
        let survive = parse_counts(text, s_part, 'S')?;
        Ok(LifeLike { birth, survive })
    }

    /// czy komórka będzie żywa w następnym pokoleniu
    fn becomes_alive(&self, cell: &LifeCell, alive: usize) -> bool {
        // martwa -> sprawdzamy listę B, żywa -> listę S
        let table = match cell {
            LifeCell::Dead => &self.birth,
            LifeCell::Alive => &self.survive,
        };
        // czy liczba żywych sąsiadów jest na tej liście
        matches!(table.get(alive), Some(true))
    }
}

/// tworzy błąd niepoprawnej reguły z całym napisem i powodem
fn invalid(rule: &str, reason: &str) -> Error {
    Error::InvalidRule {
        rule: rule.to_string(),
        reason: reason.to_string(),
    }
}

/// zamienia jedną część napisu na tablicę dozwolonych liczb sąsiadów
fn parse_counts(whole: &str, part: &str, letter: char) -> Result<Counts, Error> {
    let mut chars = part.chars();
    // pierwszy znak musi być oczekiwaną literą
    match chars.next() {
        Some(c) if c == letter => {}
        _ => {
            let reason = format!("część powinna zaczynać się od '{letter}'");
            return Err(invalid(whole, &reason));
        }
    }
    let mut counts = [false; MAX_NEIGHBOURS + 1];
    // pozostałe znaki to cyfry 0-8, zaznaczamy w tablicy
    for c in chars {
        match c.to_digit(10) {
            Some(d) if d as usize <= MAX_NEIGHBOURS => counts[d as usize] = true,
            _ => return Err(invalid(whole, &format!("niedozwolony znak '{c}'"))),
        }
    }
    Ok(counts)
}

impl Rule<LifeCell> for LifeLike {
    /// tak jak w life liczymy 8 sąsiadów dookoła
    fn neighbourhood(&self) -> Neighbourhood {
        Neighbourhood::Moore
    }

    /// kolejność sąsiadów nie ma znaczenia - liczymy ilu z nich żyje
    fn next_state(&self, cell: &LifeCell, neighbours: &[LifeCell]) -> LifeCell {
        // liczba żywych sąsiadów
        let alive = neighbours.iter().filter(|&&n| n == LifeCell::Alive).count();
        if self.becomes_alive(cell, alive) {
            LifeCell::Alive
        } else {
            LifeCell::Dead
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::grid::{EdgeMode, Grid};

    /// tablica z true pod podanymi indeksami
    fn counts(digits: &[usize]) -> Counts {
        let mut table = [false; MAX_NEIGHBOURS + 1];
        for &d in digits {
            table[d] = true;
        }
        table
    }

    /// poprawne napisy dają dobre tablice birth i survive
    #[test]
    fn parses_known_rules() {
        let cases: [(&str, &[usize], &[usize]); 4] = [
            ("B3/S23", &[3], &[2, 3]),
            ("B36/S23", &[3, 6], &[2, 3]),
            ("B2/S", &[2], &[]),
            (" B36/S23 ", &[3, 6], &[2, 3]),
        ];
        for (text, birth, survive) in cases {
            let rule = LifeLike::parse(text).unwrap();
            assert_eq!(rule.birth, counts(birth), "{text}: zła część B");
            assert_eq!(rule.survive, counts(survive), "{text}: zła część S");
        }
    }

    // niepoprawne napisy dają błąd InvalidRule
    #[test]
    fn rejects_invalid_rules() {
        let wrong = [
            "", "B3S23", "S23/B3", "B9/S23", "B3/S2x", "X3/S23", "B3/23", "B3/S2/3",
        ];
        for text in wrong {
            let result = LifeLike::parse(text);
            assert!(
                matches!(result, Err(Error::InvalidRule { .. })),
                "{text} powinien być błędny"
            );
        }
    }

    // B3/S23 zachowuje się jak gra w życie: blinker zmienia orientację
    #[test]
    fn b3_s23_blinker() {
        let rule = LifeLike::parse("B3/S23").unwrap();
        let mut grid: Grid<LifeCell> = Grid::new(5, 5, EdgeMode::Dead);
        for x in 1..=3 {
            grid.set(x, 2, LifeCell::Alive).unwrap();
        }
        grid.step(&rule);
        assert_eq!(grid.get(2, 1).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.get(2, 3).unwrap(), &LifeCell::Alive);
        assert_eq!(grid.get(1, 2).unwrap(), &LifeCell::Dead);
    }

    // B36 (Highlife) -> martwa komórka z 6 sąsiadami ożywa, w Life nie
    #[test]
    fn highlife_birth_on_six() {
        let highlife = LifeLike::parse("B36/S23").unwrap();
        let life = LifeLike::parse("B3/S23").unwrap();
        let mut neighbours = vec![LifeCell::Alive; 6];
        neighbours.extend([LifeCell::Dead; 2]);
        assert_eq!(
            highlife.next_state(&LifeCell::Dead, &neighbours),
            LifeCell::Alive
        );
        assert_eq!(
            life.next_state(&LifeCell::Dead, &neighbours),
            LifeCell::Dead
        );
    }

    // B2/S -> żadna żywa komórka nie przeżywa, a martwa z 2 sąsiadami ożywa
    #[test]
    fn seeds_nothing_survives() {
        let seeds = LifeLike::parse("B2/S").unwrap();
        let mut neighbours = vec![LifeCell::Dead; 8];
        neighbours[0] = LifeCell::Alive;
        neighbours[1] = LifeCell::Alive;
        assert_eq!(
            seeds.next_state(&LifeCell::Alive, &neighbours),
            LifeCell::Dead
        );
        assert_eq!(
            seeds.next_state(&LifeCell::Dead, &neighbours),
            LifeCell::Alive
        );
    }
}
