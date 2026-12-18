//! F2 Grilă: potrivire de trei prin schimbul a două pietre vecine.
//!
//! Tabla pornește fără șiruri gata făcute și cu cel puțin o mutare posibilă.
//! Un schimb este valid doar dacă formează un șir de trei sau mai multe;
//! pietrele dispar, cele de deasupra cad, iar golurile se umplu din generator.
pub mod build;
pub mod invent;
pub use invent::Invented;
use polyarcade_core::{bg, Game, Rng, Status, View};

const N: usize = 7;
const KINDS: usize = 5;
type Board = [u8; N * N];

fn matched(b: &Board) -> [bool; N * N] {
    let mut m = [false; N * N];
    for r in 0..N {
        for c in 0..N {
            let k = b[r * N + c];
            if c + 2 < N && b[r * N + c + 1] == k && b[r * N + c + 2] == k {
                (0..3).for_each(|d| m[r * N + c + d] = true);
            }
            if r + 2 < N && b[(r + 1) * N + c] == k && b[(r + 2) * N + c] == k {
                (0..3).for_each(|d| m[(r + d) * N + c] = true);
            }
        }
    }
    m
}

fn any_match(b: &Board) -> bool {
    matched(b).iter().any(|&x| x)
}

/// Prima mutare validă, ca pereche de indici vecini.
fn find_move(b: &Board) -> Option<(usize, usize)> {
    let mut t = *b;
    for i in 0..N * N {
        for j in [i + 1, i + N] {
            if j >= N * N || (j == i + 1 && i % N == N - 1) {
                continue;
            }
            t.swap(i, j);
            let ok = any_match(&t);
            t.swap(i, j);
            if ok {
                return Some((i, j));
            }
        }
    }
    None
}

fn fresh(rng: &mut Rng) -> Board {
    loop {
        let mut b = [0u8; N * N];
        for i in 0..N * N {
            b[i] = loop {
                let k = rng.below(KINDS) as u8;
                let row = i % N >= 2 && b[i - 1] == k && b[i - 2] == k;
                let col = i >= 2 * N && b[i - N] == k && b[i - 2 * N] == k;
                if !row && !col {
                    break k;
                }
            };
        }
        if find_move(&b).is_some() {
            return b;
        }
    }
}

pub struct GemSwap {
    b: Board,
    rng: Rng,
    sel: Option<usize>,
    score: u32,
    moves_left: u32,
}

impl GemSwap {
    pub const TARGET: u32 = 1500;
    pub const MOVES: u32 = 20;

    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let b = fresh(&mut rng);
        GemSwap {
            b,
            rng,
            sel: None,
            score: 0,
            moves_left: Self::MOVES,
        }
    }

    /// O mutare validă, ca două celule (x, y).
    pub fn hint_pair(&self) -> Option<((usize, usize), (usize, usize))> {
        find_move(&self.b).map(|(i, j)| ((i % N, i / N), (j % N, j / N)))
    }
    pub fn score(&self) -> u32 {
        self.score
    }
    pub fn moves_left(&self) -> u32 {
        self.moves_left
    }

    fn resolve(&mut self) {
        let mut chain = 0;
        loop {
            let m = matched(&self.b);
            let cleared = m.iter().filter(|&&x| x).count() as u32;
            if cleared == 0 {
                break;
            }
            chain += 1;
            self.score += cleared * 10 * chain;
            for c in 0..N {
                let kept: Vec<u8> = (0..N)
                    .rev()
                    .filter(|&r| !m[r * N + c])
                    .map(|r| self.b[r * N + c])
                    .collect();
                for (k, r) in (0..N).rev().enumerate() {
                    self.b[r * N + c] = match kept.get(k) {
                        Some(&v) => v,
                        None => self.rng.below(KINDS) as u8,
                    };
                }
            }
        }
        if find_move(&self.b).is_none() {
            self.b = fresh(&mut self.rng); // tablă blocată: una nouă, fără penalizare
        }
    }
}

impl Game for GemSwap {
    fn view(&self) -> View {
        const SHAPE: [&str; KINDS] = ["◆", "●", "▲", "■", "★"];
        const COLOR: [u8; KINDS] = [bg::ALT, bg::ACCENT, bg::GOOD, bg::BAD, bg::PLAIN];
        let mut v = View::new(N, N);
        for i in 0..N * N {
            let k = self.b[i] as usize;
            v.set(i % N, i / N, SHAPE[k], COLOR[k], self.sel == Some(i));
        }
        v.info = format!(
            "{{score}}: {}/{}  ·  {{moves_left}}: {}  ·  {{h_gems}}",
            self.score,
            Self::TARGET,
            self.moves_left
        );
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if x >= N || y >= N || self.status() != Status::Playing {
            return;
        }
        let i = y * N + x;
        let Some(j) = self.sel.take() else {
            self.sel = Some(i);
            return;
        };
        if i == j {
            return;
        }
        let adjacent = (i / N == j / N && i.abs_diff(j) == 1) || i.abs_diff(j) == N;
        if !adjacent {
            self.sel = Some(i);
            return;
        }
        self.b.swap(i, j);
        if any_match(&self.b) {
            self.moves_left -= 1;
            self.resolve();
        } else {
            self.b.swap(i, j);
        }
    }

    fn key(&mut self, _k: &str) {}

    fn hint(&self) -> Option<(usize, usize)> {
        // Dacă prima piatră a perechii e deja aleasă, indiciul arată a doua.
        let (a, b) = self.hint_pair()?;
        Some(if self.sel == Some(a.1 * N + a.0) {
            b
        } else {
            a
        })
    }

    fn status(&self) -> Status {
        if self.score >= Self::TARGET {
            Status::Won
        } else if self.moves_left == 0 {
            Status::Lost
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn boards_start_clean_and_playable() {
        for seed in 0..50 {
            let g = GemSwap::new(seed);
            assert!(!any_match(&g.b), "seed {seed}");
            assert!(g.hint_pair().is_some(), "seed {seed}");
            assert!(g.b.iter().all(|&k| (k as usize) < KINDS));
        }
        assert_eq!(GemSwap::new(8).view(), GemSwap::new(8).view());
    }

    #[test]
    fn a_swap_that_matches_nothing_is_undone() {
        let mut g = GemSwap::new(1);
        // Caută un schimb vecin care nu formează niciun șir.
        let mut t = g.b;
        let bad = (0..N * N - 1)
            .filter(|i| i % N != N - 1)
            .find(|&i| {
                t.swap(i, i + 1);
                let m = any_match(&t);
                t.swap(i, i + 1);
                !m
            })
            .unwrap();
        let before = g.b;
        g.click(bad % N, bad / N);
        g.click(bad % N + 1, bad / N);
        assert_eq!(g.b, before);
        assert_eq!((g.score(), g.moves_left()), (0, GemSwap::MOVES));
    }

    #[test]
    fn a_valid_swap_scores_and_leaves_a_settled_board() {
        for seed in 0..30 {
            let mut g = GemSwap::new(seed);
            let (a, b) = g.hint_pair().unwrap();
            g.click(a.0, a.1);
            g.click(b.0, b.1);
            assert!(g.score() >= 30, "seed {seed}");
            assert_eq!(g.moves_left(), GemSwap::MOVES - 1);
            assert!(!any_match(&g.b) && g.hint_pair().is_some(), "seed {seed}");
        }
    }

    #[test]
    fn following_hints_always_ends_the_game() {
        let (mut won, mut lost) = (0, 0);
        for seed in 0..40 {
            let mut g = GemSwap::new(seed);
            let mut steps = 0;
            while g.status() == Status::Playing {
                let (a, b) = g.hint_pair().unwrap();
                g.click(a.0, a.1);
                g.click(b.0, b.1);
                steps += 1;
                assert!(steps <= GemSwap::MOVES);
            }
            if g.status() == Status::Won {
                won += 1
            } else {
                lost += 1
            }
            // După final, clicurile nu mai schimbă nimic.
            let end = g.view();
            g.click(0, 0);
            g.click(1, 0);
            assert_eq!(g.view(), end);
        }
        println!("cu prima mutare găsită: {won} câștigate, {lost} pierdute");
        assert_eq!(won + lost, 40);
    }

    #[test]
    fn non_adjacent_click_moves_the_selection() {
        let mut g = GemSwap::new(2);
        g.click(0, 0);
        g.click(6, 0); // capătul aceluiași rând nu e vecin
        assert_eq!(g.sel, Some(6));
        g.click(0, 1); // (6,0) și (0,1) sunt consecutive ca index, dar nu vecine
        assert_eq!(g.sel, Some(7));
        assert_eq!(g.moves_left(), GemSwap::MOVES);
    }
}
