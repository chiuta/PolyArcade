//! Jocuri înlănțuite: două sau trei jocuri pe ture jucate la rând, legate printr-o resursă comună — mutările.
//! Fiecare etapă are un buget (de o dată și jumătate câte mutări face cine urmează indiciile), iar ce
//! economisești într-o etapă se adaugă la bugetul următoarei. Lanțul e compus de jucător și încape în sămânță:
//! biții 0–2 și 3–5 aleg primele două jocuri, biții 6–9 pe al treilea (8 sau mai mult = fără), restul e sămânța de bază.
use crate::create;
use polyarcade_core::{Game, Status, View};

/// Jocurile care pot intra într-un lanț: pe ture, din clicuri, câștigate de cine urmează indiciile.
pub const POOL: [&str; 8] = [
    "stinge-luminile",
    "arheologul",
    "jocul-inventat",
    "intrusul-din-fractal",
    "perechi-de-piese",
    "restauratorul",
    "tablou-din-cifre",
    "diferente-in-fractal",
];

/// Sămânța unui lanț compus din jocurile cu indicii `a`, `b` și, opțional, `c` din `POOL`.
pub fn compose(base: u64, a: usize, b: usize, c: Option<usize>) -> u64 {
    base << 10 | (c.map_or(8, |c| c & 7) as u64) << 6 | ((b & 7) as u64) << 3 | (a & 7) as u64
}

pub fn stages(seed: u64) -> Vec<&'static str> {
    let mut s = vec![POOL[(seed & 7) as usize], POOL[(seed >> 3 & 7) as usize]];
    if seed >> 6 & 15 < 8 {
        s.push(POOL[(seed >> 6 & 7) as usize]);
    }
    s
}

pub struct Chain {
    stages: Vec<&'static str>,
    base: u64,
    lang: String,
    k: usize,
    inner: Box<dyn Game>,
    used: u32,
    budget: u32,
    carried: u32,
    done: Option<Status>,
}

/// Câte mutări face cine urmează indiciile, până la sfârșitul partidei.
fn par(id: &str, seed: u64, lang: &str) -> u32 {
    let mut g = create(id, seed, lang).expect("jocurile din lanț sunt în catalog");
    let mut n = 0;
    while let (Status::Playing, Some((x, y)), true) = (g.status(), g.hint(), n < 400) {
        g.click(x, y);
        n += 1;
    }
    n.max(1)
}

impl Chain {
    pub fn new(seed: u64, lang: &str) -> Self {
        let (stages, base) = (stages(seed), seed >> 10);
        let inner = create(stages[0], base, lang).expect("jocurile din lanț sunt în catalog");
        let budget = Self::allowance(stages[0], base, lang);
        Chain {
            stages,
            base,
            lang: lang.to_string(),
            k: 0,
            inner,
            used: 0,
            budget,
            carried: 0,
            done: None,
        }
    }
    fn allowance(id: &str, seed: u64, lang: &str) -> u32 {
        let p = par(id, seed, lang);
        p + p.div_ceil(2)
    }
    fn stage_seed(&self, k: usize) -> u64 {
        self.base + k as u64
    }
    pub fn budget(&self) -> u32 {
        self.budget
    }
    pub fn carried(&self) -> u32 {
        self.carried
    }
    fn after_move(&mut self) {
        match self.inner.status() {
            Status::Won => {
                let saved = self.budget - self.used;
                if self.k + 1 == self.stages.len() {
                    self.done = Some(Status::Won);
                } else {
                    self.k += 1;
                    let (id, seed) = (self.stages[self.k], self.stage_seed(self.k));
                    self.inner =
                        create(id, seed, &self.lang).expect("jocurile din lanț sunt în catalog");
                    self.carried = saved;
                    self.budget = Self::allowance(id, seed, &self.lang) + saved;
                    self.used = 0;
                }
            }
            Status::Playing if self.used < self.budget => {}
            _ => self.done = Some(Status::Lost), // etapă pierdută sau buget terminat
        }
    }
}

impl Game for Chain {
    fn view(&self) -> View {
        let mut v = self.inner.view();
        v.info = format!(
            "{{chain_stage}} {}/{}  ·  {{moves_left}}: {} (+{})  ·  {}",
            self.k + 1,
            self.stages.len(),
            self.budget - self.used,
            self.carried,
            v.info
        );
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if self.done.is_some() {
            return;
        }
        let before = self.inner.view().to_text();
        self.inner.click(x, y);
        if self.inner.view().to_text() != before {
            self.used += 1; // doar un clic care schimbă ceva costă o mutare
            self.after_move();
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        if self.done.is_some() {
            None
        } else {
            self.inner.hint()
        }
    }
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        self.inner.why()
    }
    fn status(&self) -> Status {
        self.done.unwrap_or(Status::Playing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seeds_carry_the_composition() {
        let s = compose(77, 1, 5, Some(3));
        assert_eq!(stages(s), vec![POOL[1], POOL[5], POOL[3]]);
        assert_eq!(s >> 10, 77);
        assert_eq!(stages(compose(77, 0, 2, None)), vec![POOL[0], POOL[2]]);
        for id in POOL {
            assert!(create(id, 1, "ro").is_some());
        }
    }

    #[test]
    fn savings_flow_forward_and_hint_followers_finish_every_chain() {
        for (a, b, c) in [
            (0, 1, Some(2)),
            (3, 4, None),
            (5, 6, Some(7)),
            (7, 0, Some(1)),
            (2, 3, Some(4)),
        ] {
            for base in 0..3 {
                let mut g = Chain::new(compose(base, a, b, c), "ro");
                let first = g.budget();
                let (mut moves, mut seen_carry) = (0, false);
                while let Some((x, y)) = g.hint() {
                    let stage = g.k;
                    g.click(x, y);
                    moves += 1;
                    if g.k != stage {
                        seen_carry = true;
                        // Cine urmează indiciile cheltuie două treimi din buget, deci duce mai departe restul.
                        assert!(
                            g.carried() > 0 && g.budget() > g.carried(),
                            "lanțul {a}-{b}-{c:?}, baza {base}"
                        );
                    }
                    assert!(moves < 2000);
                }
                assert_eq!(g.status(), Status::Won, "lanțul {a}-{b}-{c:?}, baza {base}");
                assert!(seen_carry && first >= 2);
            }
        }
    }

    #[test]
    fn wasting_moves_runs_the_budget_out() {
        let mut g = Chain::new(compose(4, 0, 1, None), "ro"); // Stinge luminile, apoi Arheologul
        let budget = g.budget();
        // Aceeași celulă apăsată de două ori se anulează: mutări cheltuite fără niciun progres.
        for _ in 0..budget {
            g.click(0, 0);
        }
        assert_eq!(g.status(), Status::Lost);
        g.click(0, 0);
        assert!(g.hint().is_none());
    }
}
