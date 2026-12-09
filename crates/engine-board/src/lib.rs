//! F12 Masă: Reversi împotriva calculatorului (reguli tradiționale).
//!
//! Jucătorul are discurile pline și mută primul. Calculatorul alege mutarea
//! care întoarce cele mai multe discuri, cu preferință pentru colțuri și
//! reținere față de pătratele de lângă ele; sămânța rupe egalitățile.
use polyarcade_core::{bg, Game, Rng, Status, View};

const N: i32 = 8;
const ME: u8 = 1;
const AI: u8 = 2;
type Board = [u8; 64];

/// Discurile întoarse dacă `who` joacă pe `i` (gol = mutare nepermisă).
pub fn flips(b: &Board, i: usize, who: u8) -> Vec<usize> {
    let mut out = Vec::new();
    if b[i] != 0 {
        return out;
    }
    let (x, y) = (i as i32 % N, i as i32 / N);
    for dy in -1..=1 {
        for dx in -1..=1 {
            if dx == 0 && dy == 0 {
                continue;
            }
            let mut line = Vec::new();
            let (mut cx, mut cy) = (x + dx, y + dy);
            while (0..N).contains(&cx) && (0..N).contains(&cy) {
                let j = (cy * N + cx) as usize;
                if b[j] == 0 {
                    break;
                }
                if b[j] == who {
                    out.append(&mut line);
                    break;
                }
                line.push(j);
                cx += dx;
                cy += dy;
            }
        }
    }
    out
}

fn moves(b: &Board, who: u8) -> Vec<usize> {
    (0..64).filter(|&i| !flips(b, i, who).is_empty()).collect()
}

fn play(b: &mut Board, i: usize, who: u8) -> bool {
    let f = flips(b, i, who);
    if f.is_empty() {
        return false;
    }
    b[i] = who;
    for j in f {
        b[j] = who;
    }
    true
}

fn weight(i: usize) -> i32 {
    let (x, y) = (i % 8, i / 8);
    let edge = |v: usize| v == 0 || v == 7;
    let near = |v: usize| v == 1 || v == 6;
    if edge(x) && edge(y) {
        30
    } else if (near(x) || edge(x)) && (near(y) || edge(y)) {
        -8
    } else if edge(x) || edge(y) {
        4
    } else {
        0
    }
}

pub struct Reversi {
    b: Board,
    rng: Rng,
    last_ai: Option<usize>,
}

impl Reversi {
    pub fn new(seed: u64) -> Self {
        let mut b = [0u8; 64];
        b[27] = AI;
        b[36] = AI;
        b[28] = ME;
        b[35] = ME;
        Reversi { b, rng: Rng::new(seed), last_ai: None }
    }

    pub fn count(&self, who: u8) -> usize {
        self.b.iter().filter(|&&c| c == who).count()
    }
    pub fn legal_moves(&self) -> Vec<(usize, usize)> {
        moves(&self.b, ME).into_iter().map(|i| (i % 8, i / 8)).collect()
    }

    fn ai_move(&mut self) -> bool {
        let options = moves(&self.b, AI);
        let best = options.iter().map(|&i| flips(&self.b, i, AI).len() as i32 + weight(i)).max();
        let Some(best) = best else { return false };
        let top: Vec<usize> = options.into_iter().filter(|&i| flips(&self.b, i, AI).len() as i32 + weight(i) == best).collect();
        let i = top[self.rng.below(top.len())];
        self.last_ai = Some(i);
        play(&mut self.b, i, AI)
    }

    fn over(&self) -> bool {
        moves(&self.b, ME).is_empty() && moves(&self.b, AI).is_empty()
    }
}

impl Game for Reversi {
    fn view(&self) -> View {
        let mut v = View::new(8, 8);
        let legal = moves(&self.b, ME);
        for i in 0..64 {
            let (t, c) = match self.b[i] {
                ME => ("●", bg::BLACK_CARD),
                AI => ("○", bg::ALT),
                _ if legal.contains(&i) => ("·", bg::GOOD),
                _ => ("", bg::DIM),
            };
            v.set(i % 8, i / 8, t, c, self.last_ai == Some(i));
        }
        let (me, ai) = (self.count(ME), self.count(AI));
        let tail = if !self.over() {
            "mută pe un pătrat marcat"
        } else if me == ai {
            "egalitate"
        } else {
            "partidă încheiată"
        };
        v.info = format!("Tu ●: {me}  ·  calculator ○: {ai}  ·  {tail}");
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if x >= 8 || y >= 8 || !play(&mut self.b, y * 8 + x, ME) {
            return;
        }
        // Calculatorul răspunde; dacă jucătorul rămâne fără mutări, calculatorul continuă.
        while self.ai_move() && moves(&self.b, ME).is_empty() {}
    }

    fn key(&mut self, _k: &str) {}

    fn status(&self) -> Status {
        if !self.over() {
            Status::Playing
        } else if self.count(ME) > self.count(AI) {
            Status::Won
        } else {
            Status::Lost // egalitatea nu e victorie
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_has_the_four_standard_moves() {
        let g = Reversi::new(1);
        let mut m = g.legal_moves();
        m.sort();
        assert_eq!(m, vec![(2, 3), (3, 2), (4, 5), (5, 4)]);
        assert_eq!((g.count(ME), g.count(AI)), (2, 2));
    }

    #[test]
    fn a_move_flips_the_bracketed_line_only() {
        let mut b = [0u8; 64];
        b[0] = ME;
        b[1] = AI;
        b[2] = AI;
        b[10] = AI; // sub (2,0), fără disc propriu la capăt: nu se întoarce
        assert_eq!(flips(&b, 3, ME), vec![2, 1]);
        assert!(flips(&b, 3, AI).is_empty());
        assert!(flips(&b, 1, ME).is_empty()); // pătrat ocupat
    }

    #[test]
    fn illegal_click_changes_nothing_and_legal_click_gets_an_answer() {
        let mut g = Reversi::new(2);
        let before = g.view();
        g.click(0, 0);
        assert_eq!(g.view(), before);
        g.click(2, 3);
        assert_eq!(g.count(ME) + g.count(AI), 6);
        assert!(g.last_ai.is_some());
    }

    #[test]
    fn full_games_end_with_a_consistent_board() {
        let (mut won, mut lost) = (0, 0);
        for seed in 0..30 {
            let mut g = Reversi::new(seed);
            let mut rng = Rng::new(seed + 500);
            let mut turns = 0;
            while g.status() == Status::Playing {
                let m = g.legal_moves();
                assert!(!m.is_empty(), "seed {seed}: jucătorul e la mutare fără mutări");
                let (x, y) = m[rng.below(m.len())];
                let total = g.count(ME) + g.count(AI);
                g.click(x, y);
                assert!(g.count(ME) + g.count(AI) > total);
                turns += 1;
                assert!(turns <= 32);
            }
            assert!(g.count(ME) + g.count(AI) <= 64);
            if g.status() == Status::Won { won += 1 } else { lost += 1 }
        }
        println!("reversi, jucător la întâmplare: {won} câștigate, {lost} pierdute sau egale");
        assert_eq!(Reversi::new(7).view(), Reversi::new(7).view());
    }
}
