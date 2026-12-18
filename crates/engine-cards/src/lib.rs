//! F4 Cărți: pasiența cu șapte coloane (reguli tradiționale, domeniu public).
use polyarcade_core::{bg, Game, Rng, Status, View};

type Card = u8; // 0..52: culoare = c / 13 (0,1 roșii; 2,3 negre), rang = c % 13 (0 = as)

fn rank(c: Card) -> u8 {
    c % 13
}
fn suit(c: Card) -> usize {
    (c / 13) as usize
}
fn red(c: Card) -> bool {
    suit(c) < 2
}
pub fn label(c: Card) -> String {
    const R: [&str; 13] = [
        "A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K",
    ];
    const S: [char; 4] = ['♥', '♦', '♣', '♠'];
    format!("{}{}", R[rank(c) as usize], S[suit(c)])
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sel {
    Waste,
    Tab(usize, usize),
}

pub struct SevenColumns {
    stock: Vec<Card>,
    waste: Vec<Card>,
    found: [Vec<Card>; 4],
    tab: Vec<Vec<(Card, bool)>>,
    sel: Option<Sel>,
    moves: u32,
}

impl SevenColumns {
    pub fn new(seed: u64) -> Self {
        let mut deck: Vec<Card> = (0..52).collect();
        Rng::new(seed).shuffle(&mut deck);
        let mut tab = Vec::new();
        for col in 0..7 {
            let mut pile: Vec<(Card, bool)> = Vec::new();
            for k in 0..=col {
                pile.push((deck.pop().unwrap(), k == col));
            }
            tab.push(pile);
        }
        SevenColumns {
            stock: deck,
            waste: Vec::new(),
            found: Default::default(),
            tab,
            sel: None,
            moves: 0,
        }
    }

    pub fn card_count(&self) -> usize {
        self.stock.len()
            + self.waste.len()
            + self.found.iter().map(Vec::len).sum::<usize>()
            + self.tab.iter().map(Vec::len).sum::<usize>()
    }

    fn fits_found(&self, c: Card) -> bool {
        self.found[suit(c)].len() == rank(c) as usize
    }
    fn fits_tab(&self, c: Card, col: usize) -> bool {
        match self.tab[col].last() {
            None => rank(c) == 12,
            Some(&(t, up)) => up && red(t) != red(c) && rank(t) == rank(c) + 1,
        }
    }
    fn flip_top(&mut self, col: usize) {
        if let Some(top) = self.tab[col].last_mut() {
            top.1 = true;
        }
    }
    #[allow(clippy::wrong_self_convention)]
    fn to_found(&mut self, s: Sel) -> bool {
        match s {
            Sel::Waste => {
                let Some(&c) = self.waste.last() else {
                    return false;
                };
                if !self.fits_found(c) {
                    return false;
                }
                self.waste.pop();
                self.found[suit(c)].push(c);
            }
            Sel::Tab(col, i) => {
                if i + 1 != self.tab[col].len() {
                    return false;
                }
                let c = self.tab[col][i].0;
                if !self.fits_found(c) {
                    return false;
                }
                self.tab[col].pop();
                self.found[suit(c)].push(c);
                self.flip_top(col);
            }
        }
        self.moves += 1;
        true
    }
    #[allow(clippy::wrong_self_convention)]
    fn to_tab(&mut self, s: Sel, col: usize) -> bool {
        match s {
            Sel::Waste => {
                let Some(&c) = self.waste.last() else {
                    return false;
                };
                if !self.fits_tab(c, col) {
                    return false;
                }
                self.waste.pop();
                self.tab[col].push((c, true));
            }
            Sel::Tab(from, i) => {
                if from == col || i >= self.tab[from].len() {
                    return false;
                }
                let c = self.tab[from][i].0;
                if !self.fits_tab(c, col) {
                    return false;
                }
                let run = self.tab[from].split_off(i);
                self.tab[col].extend(run);
                self.flip_top(from);
            }
        }
        self.moves += 1;
        true
    }
}

impl Game for SevenColumns {
    fn view(&self) -> View {
        let rows = self.tab.iter().map(Vec::len).max().unwrap_or(0).max(1);
        let mut v = View::new(7, 2 + rows);
        let face = |c: Card| if red(c) { bg::RED_CARD } else { bg::BLACK_CARD };
        if self.stock.is_empty() {
            v.set(0, 0, "↺", bg::DIM, false);
        } else {
            v.set(0, 0, self.stock.len().to_string(), bg::BACK, false);
        }
        if let Some(&c) = self.waste.last() {
            v.set(1, 0, label(c), face(c), self.sel == Some(Sel::Waste));
        }
        for s in 0..4 {
            match self.found[s].last() {
                Some(&c) => v.set(3 + s, 0, label(c), face(c), false),
                None => v.set(3 + s, 0, ["♥", "♦", "♣", "♠"][s], bg::DIM, false),
            }
        }
        for (col, pile) in self.tab.iter().enumerate() {
            if pile.is_empty() {
                v.set(col, 2, "", bg::DIM, false);
            }
            for (i, &(c, up)) in pile.iter().enumerate() {
                let hi = matches!(self.sel, Some(Sel::Tab(sc, si)) if sc == col && i >= si);
                if up {
                    v.set(col, 2 + i, label(c), face(c), hi);
                } else {
                    v.set(col, 2 + i, "▒", bg::BACK, false);
                }
            }
        }
        v.info = format!("{{moves}}: {}  ·  {{h_cards}}", self.moves);
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if x >= 7 {
            return;
        }
        let sel = self.sel.take();
        match (x, y) {
            (0, 0) => {
                if let Some(c) = self.stock.pop() {
                    self.waste.push(c);
                } else {
                    while let Some(c) = self.waste.pop() {
                        self.stock.push(c);
                    }
                }
                self.moves += 1;
            }
            (1, 0) => {
                if self.waste.is_empty() {
                } else if sel == Some(Sel::Waste) {
                    self.to_found(Sel::Waste);
                } else {
                    self.sel = Some(Sel::Waste);
                }
            }
            (3..=6, 0) => {
                if let Some(s) = sel {
                    self.to_found(s);
                }
            }
            (col, y) if y >= 2 => {
                let len = self.tab[col].len();
                let i = (y - 2).min(len.saturating_sub(1));
                let here = Sel::Tab(col, i);
                if let Some(s) = sel {
                    if s == here {
                        self.to_found(s);
                        return;
                    }
                    if self.to_tab(s, col) {
                        return;
                    }
                }
                if len > 0 && self.tab[col][i].1 {
                    self.sel = Some(here);
                }
            }
            _ => {}
        }
    }

    fn key(&mut self, _k: &str) {}

    fn status(&self) -> Status {
        if self.found.iter().all(|f| f.len() == 13) {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deal_is_standard_and_deterministic() {
        let g = SevenColumns::new(3);
        assert_eq!(g.stock.len(), 24);
        for (col, pile) in g.tab.iter().enumerate() {
            assert_eq!(pile.len(), col + 1);
            assert!(pile.last().unwrap().1);
            assert!(pile[..col].iter().all(|c| !c.1));
        }
        assert_eq!(g.view(), SevenColumns::new(3).view());
        assert_ne!(g.view(), SevenColumns::new(4).view());
    }

    #[test]
    fn random_play_never_loses_or_duplicates_cards() {
        for seed in 0..10 {
            let mut g = SevenColumns::new(seed);
            let mut rng = Rng::new(seed + 100);
            for _ in 0..3000 {
                g.click(rng.below(7), rng.below(16));
                assert_eq!(g.card_count(), 52);
            }
            let mut all: Vec<Card> = g.stock.clone();
            all.extend(&g.waste);
            all.extend(g.found.iter().flatten());
            all.extend(g.tab.iter().flatten().map(|c| c.0));
            all.sort();
            assert_eq!(all, (0..52).collect::<Vec<_>>());
            // Fundațiile cresc de la as, în ordine.
            for f in &g.found {
                assert!(f.iter().enumerate().all(|(i, &c)| rank(c) as usize == i));
            }
            // Șirurile cu fața în sus alternează culoarea și coboară cu un rang.
            for pile in &g.tab {
                for w in pile.windows(2) {
                    if w[0].1 {
                        assert!(
                            w[1].1
                                && red(w[0].0) != red(w[1].0)
                                && rank(w[0].0) == rank(w[1].0) + 1
                        );
                    }
                }
            }
        }
    }
}
