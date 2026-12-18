//! Conjectura zilei: o afirmație despre un joc, pe care jucătorii caută s-o contrazică.
//!
//! Afirmația: „pe orice sămânță, jucătorul automat câștigă jocul în cel mult N intrări".
//! N este cel mai lung rezultat văzut pe primele `SAMPLE` semințe. Un contraexemplu este o
//! sămânță pe care jucătorul automat are nevoie de mai mult sau nu câștigă deloc. Motorul
//! verifică rejucând; „nu s-a găsit niciun contraexemplu" nu dovedește afirmația.
use crate::analysis::bot_proof;

/// Jocurile pe care jucătorul automat le câștigă pe primele douăsprezece semințe.
pub const ELIGIBLE: [&str; 13] = [
    "diferente-in-fractal",
    "intrusul-din-fractal",
    "jocul-inventat",
    "echipa-de-drum",
    "perechi-de-piese",
    "tablou-fractal",
    "tablou-din-cifre",
    "drumul-fractal",
    "vanatoare-de-cuvinte",
    "lant",
    "restauratorul",
    "arheologul",
    "stinge-luminile",
];
/// Câte semințe se măsoară pentru a fixa pragul.
pub const SAMPLE: u64 = 40;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conjecture {
    pub id: &'static str,
    pub limit: usize,
}

/// Intrările necesare jucătorului automat, sau `None` dacă nu câștigă.
pub fn measure(id: &str, seed: u64) -> Option<usize> {
    bot_proof(id, seed, "en").map(|p| p.log.len())
}

/// Conjectura unei zile (zile de la 1 ianuarie 1970, UTC): același joc și același prag pentru toți.
pub fn of_day(day: u32) -> Conjecture {
    let id = ELIGIBLE[crate::daily_seed("conjectura", day) as usize % ELIGIBLE.len()];
    let limit = (0..SAMPLE)
        .map(|s| measure(id, s).unwrap_or(usize::MAX))
        .max()
        .unwrap_or(0);
    Conjecture { id, limit }
}

impl Conjecture {
    /// Contrazice sămânța afirmația? `Some(None)` = jucătorul automat nu câștigă; `Some(Some(n))` = are nevoie de n > limită.
    pub fn refuted_by(&self, seed: u64) -> Option<Option<usize>> {
        match measure(self.id, seed) {
            None => Some(None),
            Some(n) if n > self.limit => Some(Some(n)),
            Some(_) => None,
        }
    }

    /// Prima sămânță din `[from, from + count)` care contrazice afirmația.
    pub fn search(&self, from: u64, count: u64) -> Option<u64> {
        (from..from + count).find(|&s| self.refuted_by(s).is_some())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GAMES;

    #[test]
    fn eligible_games_exist_and_the_bot_wins_the_sample_start() {
        for id in ELIGIBLE {
            assert!(GAMES.iter().any(|e| e.id == id), "{id}");
            for s in 0..12 {
                assert!(measure(id, s).is_some(), "{id} {s}");
            }
        }
    }

    #[test]
    fn a_day_is_stable_and_the_sample_never_refutes_its_own_limit() {
        let c = of_day(20_000);
        assert_eq!(c, of_day(20_000));
        assert!(c.limit > 0 && c.limit < usize::MAX);
        assert_eq!(c.search(0, SAMPLE), None);
    }

    #[test]
    fn a_tight_limit_is_refuted_and_the_witness_checks_out() {
        let c = Conjecture {
            id: "arheologul",
            limit: 0,
        };
        let w = c.search(0, 5).expect("limita 0 cade imediat");
        assert!(c.refuted_by(w).is_some());
        assert_eq!(
            Conjecture {
                id: "arheologul",
                limit: usize::MAX - 1
            }
            .search(0, 5),
            None
        );
    }
}
