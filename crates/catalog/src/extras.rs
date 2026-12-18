//! Trei lucruri sprijinite doar pe dovezi și pe semințe: provocările cu constrângeri, sămânța locului
//! și Restauratorul (o partidă câștigată din care lipsesc mutări).
use crate::{create, Proof};
use polyarcade_core::{replay::Input, Game, Rng, Status, View};

// ---------------------------------------------------------------- constrângeri
/// O regulă în plus peste cele ale jocului, verificată doar din lista de mutări a dovezii.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Constraint {
    /// Niciun clic pe coloana dată (de la 0).
    AvoidColumn(usize),
    /// Un număr par de mutări.
    EvenMoves,
    /// Coloanele clicurilor se citesc la fel din ambele capete.
    Palindrome,
    /// Niciodată două clicuri la rând pe același rând.
    ChangeRow,
}

impl Constraint {
    /// Provocarea unei partide: aceeași pentru toți cei care joacă aceeași sămânță.
    pub fn of(id: &str, seed: u64, lang: &str) -> Option<Constraint> {
        let game = create(id, seed, lang)?;
        if game.tick_ms() > 0 {
            return None; // în timp real mutările nu se aleg în liniște
        }
        let mut rng = Rng::new(seed ^ 0x636f_6e73 ^ id.len() as u64);
        Some(match rng.below(4) {
            0 => Constraint::AvoidColumn(rng.below(game.view().w)),
            1 => Constraint::EvenMoves,
            2 => Constraint::Palindrome,
            _ => Constraint::ChangeRow,
        })
    }
    pub fn code(&self) -> (u8, usize) {
        match *self {
            Constraint::AvoidColumn(c) => (0, c + 1),
            Constraint::EvenMoves => (1, 0),
            Constraint::Palindrome => (2, 0),
            Constraint::ChangeRow => (3, 0),
        }
    }
    /// Respectă lista de mutări constrângerea? (Câștigul se verifică separat, prin rejucare.)
    pub fn holds(&self, log: &[Input]) -> bool {
        let clicks: Vec<(usize, usize)> = log
            .iter()
            .filter_map(|i| {
                if let Input::Click(x, y) = i {
                    Some((*x, *y))
                } else {
                    None
                }
            })
            .collect();
        let moves = log.iter().filter(|i| **i != Input::Tick).count();
        match *self {
            Constraint::AvoidColumn(c) => clicks.iter().all(|&(x, _)| x != c),
            Constraint::EvenMoves => moves % 2 == 0,
            Constraint::Palindrome => clicks
                .iter()
                .map(|c| c.0)
                .eq(clicks.iter().rev().map(|c| c.0)),
            Constraint::ChangeRow => clicks.windows(2).all(|w| w[0].1 != w[1].1),
        }
    }
}

/// Provocarea unei dovezi și dacă e îndeplinită: partida câștigată și constrângerea respectată.
pub fn challenge(proof: &Proof) -> Option<(Constraint, bool)> {
    let c = Constraint::of(&proof.id, proof.seed, &proof.lang)?;
    let won = proof.replay()?.status() == Status::Won;
    Some((c, won && c.holds(&proof.log)))
}

// ---------------------------------------------------------------- sămânța locului
/// Sămânța unui loc într-o zi: aceeași pentru toți cei aflați în aceeași celulă geografică
/// (latitudine și longitudine înmulțite cu 200 și rotunjite în jos, adică aproximativ 550 m pe latitudine).
pub fn place_seed(id: &str, lat_cell: i32, lon_cell: i32, day: u32) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for b in id
        .bytes()
        .chain(lat_cell.to_le_bytes())
        .chain(lon_cell.to_le_bytes())
        .chain(day.to_le_bytes())
    {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    (h >> 20) & 0xffff_ffff // încape în câmpul de sămânță al paginii
}

// ---------------------------------------------------------------- Restauratorul
/// O partidă câștigată din care lipsesc mutări. Mutările știute se joacă singure; jucătorul le pune la loc
/// pe cele lipsă, iar la sfârșit partida trebuie să iasă tot câștigată. Verificarea e chiar rejucarea.
pub struct Restorer {
    inner: Box<dyn Game>,
    record: Vec<(usize, usize)>,
    gaps: Vec<usize>,
    pos: usize,
}

/// Jocurile care se pot restaura: câștigate doar din clicuri, după indicii.
const SOURCES: [&str; 2] = ["stinge-luminile", "arheologul"];

impl Restorer {
    pub fn new(seed: u64, lang: &str) -> Self {
        let id = SOURCES[(seed % SOURCES.len() as u64) as usize];
        let mut played = create(id, seed, lang).expect("sursele sunt în catalog");
        let mut record = Vec::new();
        while let (Status::Playing, Some((x, y)), true) =
            (played.status(), played.hint(), record.len() < 200)
        {
            played.click(x, y);
            record.push((x, y));
        }
        let mut rng = Rng::new(seed ^ 0x7265_7374);
        let mut order: Vec<usize> = (0..record.len()).collect();
        rng.shuffle(&mut order);
        let mut gaps: Vec<usize> = order
            .into_iter()
            .take(if record.len() >= 6 { 2 } else { 1 })
            .collect();
        gaps.sort_unstable();
        let mut g = Restorer {
            inner: create(id, seed, lang).expect("sursele sunt în catalog"),
            record,
            gaps,
            pos: 0,
        };
        g.advance();
        g
    }
    /// Joacă mutările știute până la următoarea lipsă.
    fn advance(&mut self) {
        while self.pos < self.record.len() && !self.gaps.contains(&self.pos) {
            let (x, y) = self.record[self.pos];
            self.inner.click(x, y);
            self.pos += 1;
        }
    }
    pub fn gaps(&self) -> usize {
        self.gaps.len()
    }
}

impl Game for Restorer {
    fn view(&self) -> View {
        let mut v = self.inner.view();
        let mut list = String::new();
        for k in self.pos..self.record.len() {
            if self.gaps.contains(&k) {
                list.push_str(" ?");
            } else {
                let (x, y) = self.record[k];
                list.push_str(&format!(" ({},{})", x + 1, y + 1));
                if let Some(c) = v.cells.get_mut(y * v.w + x) {
                    c.hi = true; // mutările care urmează sigur sunt marcate pe tablă
                }
            }
        }
        v.info = format!("{{h_restore}}{list}");
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if self.status() != Status::Playing {
            return;
        }
        let before = self.inner.view().to_text();
        self.inner.click(x, y);
        if self.inner.view().to_text() != before {
            // doar o mutare care schimbă ceva umple un gol
            self.pos += 1;
            self.advance();
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        (self.status() == Status::Playing).then(|| self.record[self.pos])
    }
    fn status(&self) -> Status {
        if self.pos < self.record.len() {
            Status::Playing
        } else if self.inner.status() == Status::Won {
            Status::Won
        } else {
            Status::Lost
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constraints_are_read_from_the_move_list() {
        let c = |x, y| Input::Click(x, y);
        let log = [c(0, 0), Input::Tick, c(2, 1), c(0, 2)];
        assert!(Constraint::AvoidColumn(1).holds(&log) && !Constraint::AvoidColumn(2).holds(&log));
        assert!(!Constraint::EvenMoves.holds(&log) && Constraint::EvenMoves.holds(&log[..3]));
        assert!(Constraint::Palindrome.holds(&log) && !Constraint::Palindrome.holds(&log[..3]));
        assert!(
            Constraint::ChangeRow.holds(&log) && !Constraint::ChangeRow.holds(&[c(0, 1), c(3, 1)])
        );
        // Aceeași partidă, aceeași provocare; jocurile în timp real nu au; o partidă neterminată nu o îndeplinește.
        assert_eq!(
            Constraint::of("stinge-luminile", 4, "ro"),
            Constraint::of("stinge-luminile", 4, "en")
        );
        assert!(Constraint::of("sarpele", 4, "ro").is_none());
        let unplayed = Proof {
            id: "stinge-luminile".into(),
            seed: 4,
            lang: "ro".into(),
            log: Vec::new(),
        };
        assert!(!challenge(&unplayed).unwrap().1);
        let kinds: std::collections::HashSet<u8> = (0..40)
            .filter_map(|s| Constraint::of("stinge-luminile", s, "ro"))
            .map(|c| c.code().0)
            .collect();
        assert_eq!(kinds.len(), 4);
    }

    #[test]
    fn place_seeds_are_shared_by_a_place_and_a_day_only() {
        let here = place_seed("sudoku", 8886, 5220, 20_000);
        assert_eq!(here, place_seed("sudoku", 8886, 5220, 20_000));
        for other in [
            place_seed("sudoku", 8887, 5220, 20_000),
            place_seed("sudoku", 8886, 5221, 20_000),
            place_seed("sudoku", 8886, 5220, 20_001),
            place_seed("reversi", 8886, 5220, 20_000),
        ] {
            assert_ne!(here, other);
        }
        assert!(here <= u32::MAX as u64);
    }

    #[test]
    fn restoring_the_missing_moves_wins_and_a_wrong_one_loses() {
        let mut both = [false; 2];
        for seed in 0..20u64 {
            both[(seed % 2) as usize] = true;
            let mut g = Restorer::new(seed, "ro");
            assert!(
                g.gaps() >= 1 && g.status() == Status::Playing,
                "sămânța {seed}"
            );
            let mut filled = 0;
            while g.status() == Status::Playing {
                let (x, y) = g.hint().unwrap();
                g.click(x, y);
                filled += 1;
            }
            assert_eq!(
                (g.status(), filled),
                (Status::Won, g.gaps()),
                "sămânța {seed}"
            );
        }
        assert!(both[0] && both[1]);
        // La Stinge luminile, o altă apăsare decât cea lipsă lasă lumini aprinse.
        let mut g = Restorer::new(0, "ro");
        let (x, y) = g.hint().unwrap();
        g.click((x + 1) % 5, y);
        while g.status() == Status::Playing {
            let (x, y) = g.hint().unwrap();
            g.click(x, y);
        }
        assert_eq!(g.status(), Status::Lost);
    }
}
