//! F1 Scene: găsește diferențele dintre două imagini.
//!
//! Scena este o mulțime Julia desenată pe o grilă: fiecare celulă primește o
//! treaptă de culoare după timpul de evadare. Imaginea din dreapta diferă de
//! cea din stânga în câteva celule. Nicio imagine nu e desenată de mână, deci
//! numărul de scene e practic nelimitat.
use polyarcade_core::{bg, fractal, Game, Rng, Status, View};

const N: usize = 8;
const STEPS: usize = 7;
const DIFFS: usize = 6;
const MISTAKES: u32 = 3;
const LIMITS: [u32; STEPS - 1] = [2, 4, 6, 9, 14, 24];

fn step(escape: u32) -> u8 {
    LIMITS.iter().position(|&l| escape < l).unwrap_or(STEPS - 1) as u8
}

pub struct FractalDifferences {
    left: [u8; N * N],
    right: [u8; N * N],
    found: [bool; N * N],
    mistakes: u32,
}

impl FractalDifferences {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut left = [0u8; N * N];
        let mut from_map = fractal::map_point(seed); // sămânță de pe hartă: scena e mulțimea Julia a acelui punct
        loop {
            let c = from_map
                .take()
                .unwrap_or_else(|| fractal::JULIA[rng.below(fractal::JULIA.len())]);
            let center = (
                rng.below(1001) as f64 / 1000.0 - 0.5,
                rng.below(1001) as f64 / 1000.0 - 0.5,
            );
            let half = 0.5 + rng.below(1001) as f64 / 1000.0;
            let grid = fractal::julia_grid(c, center, half, N, 48);
            for i in 0..N * N {
                left[i] = step(grid[i]);
            }
            // O scenă bună are destule trepte diferite și nicio treaptă dominantă.
            let mut count = [0usize; STEPS];
            left.iter().for_each(|&s| count[s as usize] += 1);
            if count.iter().filter(|&&n| n > 0).count() >= 4
                && count.iter().all(|&n| n <= N * N / 2)
            {
                break;
            }
        }
        let mut right = left;
        let mut cells: Vec<usize> = (0..N * N).collect();
        rng.shuffle(&mut cells);
        for &i in &cells[..DIFFS] {
            right[i] = (left[i] + 1 + rng.below(STEPS - 1) as u8) % STEPS as u8;
        }
        FractalDifferences {
            left,
            right,
            found: [false; N * N],
            mistakes: 0,
        }
    }

    /// Celulele (x, y) în care imaginile diferă.
    pub fn differences(&self) -> Vec<(usize, usize)> {
        (0..N * N)
            .filter(|&i| self.left[i] != self.right[i])
            .map(|i| (i % N, i / N))
            .collect()
    }
    pub fn mistakes(&self) -> u32 {
        self.mistakes
    }
    fn remaining(&self) -> usize {
        (0..N * N)
            .filter(|&i| self.left[i] != self.right[i] && !self.found[i])
            .count()
    }
}

impl Game for FractalDifferences {
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        Some(("{w_julia}".to_string(), Vec::new()))
    }
    fn view(&self) -> View {
        const LOOK: [(&str, u8); STEPS] = [
            ("", bg::DIM),
            ("·", bg::PLAIN),
            ("░", bg::ALT),
            ("▒", bg::BACK),
            ("▓", bg::GOOD),
            ("█", bg::ACCENT),
            ("◆", bg::RED_CARD),
        ];
        let mut v = View::new(2 * N + 1, N);
        for i in 0..N * N {
            let (l, r) = (LOOK[self.left[i] as usize], LOOK[self.right[i] as usize]);
            v.set(i % N, i / N, l.0, l.1, self.found[i]);
            v.set(N + 1 + i % N, i / N, r.0, r.1, self.found[i]);
            // În 3D, mulțimea Julia devine relief: treapta de culoare e și înălțime.
            v.lift(i % N, i / N, self.left[i] + 1);
            v.lift(N + 1 + i % N, i / N, self.right[i] + 1);
        }
        v.info = format!(
            "{{diffs_left}}: {}  ·  {{mistakes}}: {}/{}  ·  {{h_diff}}",
            self.remaining(),
            self.mistakes,
            MISTAKES
        );
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if y >= N || x == N || x > 2 * N || self.status() != Status::Playing {
            return;
        }
        let i = y * N + if x < N { x } else { x - N - 1 };
        if self.found[i] {
            return;
        }
        if self.left[i] != self.right[i] {
            self.found[i] = true;
        } else {
            self.mistakes += 1;
        }
    }

    fn key(&mut self, _k: &str) {}

    fn hint(&self) -> Option<(usize, usize)> {
        (0..N * N)
            .find(|&i| self.left[i] != self.right[i] && !self.found[i])
            .map(|i| (i % N, i / N))
    }

    fn status(&self) -> Status {
        if self.remaining() == 0 {
            Status::Won
        } else if self.mistakes >= MISTAKES {
            Status::Lost
        } else {
            Status::Playing
        }
    }
}

// ------------------------------------------------------------- Intrusul din fractal
/// Un desen autosimilar în care câteva celule încalcă regula. Jucătorul nu caută un obiect,
/// ci o abatere de la o lege pe care o deduce privind.
pub struct FractalIntruder {
    n: usize,
    rule: usize,
    cells: Vec<bool>,
    wrong: Vec<bool>,
    found: Vec<bool>,
    mistakes: u32,
}

const INTRUDERS: usize = 5;

/// Regulile: (latura grilei, legea). Toate sunt fractali clasici pe grilă.
fn law(rule: usize, x: usize, y: usize) -> bool {
    match rule {
        0 => fractal::sierpinski(x, y),     // triunghiul lui Sierpinski
        1 => fractal::carpet(x, y),         // covorul lui Sierpinski
        2 => (x ^ y).count_ones().is_multiple_of(2), // tabla Thue–Morse
        _ => !has_one_in_base3(x) && !has_one_in_base3(y), // praful lui Cantor
    }
}
fn has_one_in_base3(mut v: usize) -> bool {
    while v > 0 {
        if v % 3 == 1 {
            return true;
        }
        v /= 3;
    }
    false
}
const SIDES: [usize; 4] = [8, 9, 8, 9];

impl FractalIntruder {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x696e_7472);
        let rule = rng.below(SIDES.len());
        let n = SIDES[rule];
        let (flip_x, flip_y) = (rng.below(2) == 1, rng.below(2) == 1);
        let mut cells: Vec<bool> = (0..n * n)
            .map(|i| {
                law(
                    rule,
                    if flip_x { n - 1 - i % n } else { i % n },
                    if flip_y { n - 1 - i / n } else { i / n },
                )
            })
            .collect();
        let mut order: Vec<usize> = (0..n * n).collect();
        rng.shuffle(&mut order);
        let mut wrong = vec![false; n * n];
        for &i in &order[..INTRUDERS] {
            cells[i] = !cells[i];
            wrong[i] = true;
        }
        FractalIntruder {
            n,
            rule,
            cells,
            wrong,
            found: vec![false; n * n],
            mistakes: 0,
        }
    }
    pub fn rule(&self) -> usize {
        self.rule
    }
    pub fn side(&self) -> usize {
        self.n
    }
    pub fn intruders(&self) -> Vec<(usize, usize)> {
        (0..self.n * self.n)
            .filter(|&i| self.wrong[i])
            .map(|i| (i % self.n, i / self.n))
            .collect()
    }
    fn left(&self) -> usize {
        (0..self.n * self.n)
            .filter(|&i| self.wrong[i] && !self.found[i])
            .count()
    }
}

impl Game for FractalIntruder {
    fn secret(&self) -> Option<String> {
        (self.status() == Status::Won).then(|| {
            self.wrong
                .iter()
                .map(|&w| if w { '1' } else { '0' })
                .collect()
        })
    }
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        let cells = (0..self.n * self.n)
            .filter(|&i| self.found[i])
            .map(|i| (i % self.n, i / self.n))
            .collect();
        Some((format!("{{w_rule{}}} {{w_mirror}}", self.rule), cells))
    }
    fn view(&self) -> View {
        let mut v = View::new(self.n, self.n);
        for i in 0..self.n * self.n {
            let (x, y) = (i % self.n, i / self.n);
            if self.found[i] {
                v.set(x, y, "◆", bg::GOOD, true);
                v.lift(x, y, 1);
            } else if self.cells[i] {
                v.set(x, y, "■", bg::ALT, false);
                v.lift(x, y, 2);
            } else {
                v.set(x, y, "", bg::DIM, false);
            }
        }
        v.info = format!(
            "{{intruders_left}}: {}  ·  {{mistakes}}: {}/{}  ·  {{h_intruder}}",
            self.left(),
            self.mistakes,
            MISTAKES
        );
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if x >= self.n || y >= self.n || self.status() != Status::Playing {
            return;
        }
        let i = y * self.n + x;
        if self.found[i] {
            return;
        }
        if self.wrong[i] {
            self.found[i] = true;
        } else {
            self.mistakes += 1;
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        (0..self.n * self.n)
            .find(|&i| self.wrong[i] && !self.found[i])
            .map(|i| (i % self.n, i / self.n))
    }
    fn status(&self) -> Status {
        if self.left() == 0 {
            Status::Won
        } else if self.mistakes >= MISTAKES {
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
    fn scenes_are_varied_and_have_exactly_six_differences() {
        let mut scenes = Vec::new();
        for seed in 0..60 {
            let g = FractalDifferences::new(seed);
            assert_eq!(g.differences().len(), DIFFS, "seed {seed}");
            let mut kinds: Vec<u8> = g.left.to_vec();
            kinds.sort();
            kinds.dedup();
            assert!(kinds.len() >= 4, "seed {seed}: scenă prea uniformă");
            scenes.push(g.left);
        }
        scenes.sort();
        scenes.dedup();
        assert!(
            scenes.len() >= 55,
            "doar {} scene distincte din 60",
            scenes.len()
        );
        assert_eq!(
            FractalDifferences::new(9).view(),
            FractalDifferences::new(9).view()
        );
    }

    #[test]
    fn map_seeds_use_their_own_julia_set() {
        let (a, b) = (
            fractal::map_seed(-0.74, 0.11),
            fractal::map_seed(-0.1, 0.65),
        );
        let (ga, gb) = (FractalDifferences::new(a), FractalDifferences::new(b));
        assert_eq!(ga.left, FractalDifferences::new(a).left);
        assert_ne!(ga.left, gb.left);
        assert_eq!(ga.differences().len(), DIFFS);
        // Un punct adânc în mulțime dă o scenă uniformă; jocul cade atunci pe o scenă obișnuită, jucabilă.
        let flat = FractalDifferences::new(fractal::map_seed(0.0, 0.0));
        let mut kinds = flat.left.to_vec();
        kinds.sort();
        kinds.dedup();
        assert!(kinds.len() >= 4);
    }

    #[test]
    fn intruders_break_a_real_rule_and_can_all_be_found() {
        let mut rules = [0usize; 4];
        for seed in 0..80 {
            let mut g = FractalIntruder::new(seed);
            rules[g.rule()] += 1;
            let n = g.side();
            assert_eq!(g.intruders().len(), INTRUDERS);
            assert_eq!(g.view(), FractalIntruder::new(seed).view());
            // Fără intruși, desenul respectă legea într-una dintre cele patru oglindiri.
            let clean: Vec<bool> = (0..n * n).map(|i| g.cells[i] != g.wrong[i]).collect();
            let fits = (0..4).any(|m| {
                (0..n * n).all(|i| {
                    let (x, y) = (
                        if m & 1 == 1 { n - 1 - i % n } else { i % n },
                        if m & 2 == 2 { n - 1 - i / n } else { i / n },
                    );
                    clean[i] == law(g.rule(), x, y)
                })
            });
            assert!(fits, "seed {seed}");
            for (x, y) in g.intruders() {
                assert_eq!(g.status(), Status::Playing);
                g.click(x, y);
                g.click(x, y);
            }
            assert_eq!((g.status(), g.mistakes), (Status::Won, 0));
            assert!(g.hint().is_none());
        }
        assert!(
            rules.iter().all(|&r| r >= 8),
            "regulile apar inegal: {rules:?}"
        );
        // Trei clicuri pe celule care respectă regula pierd partida.
        let mut g = FractalIntruder::new(1);
        let honest: Vec<usize> = (0..g.side() * g.side())
            .filter(|&i| !g.wrong[i])
            .take(3)
            .collect();
        for i in honest {
            g.click(i % g.side(), i / g.side());
        }
        assert_eq!(g.status(), Status::Lost);
        // Praful lui Cantor pe 9×9 are 16 celule pline; tabla Thue–Morse e pe jumătate plină.
        assert_eq!((0..81).filter(|&i| law(3, i % 9, i / 9)).count(), 16);
        assert_eq!((0..64).filter(|&i| law(2, i % 8, i / 8)).count(), 32);
    }

    #[test]
    fn finding_all_differences_wins_from_either_panel() {
        let mut g = FractalDifferences::new(4);
        for (k, (x, y)) in g.differences().into_iter().enumerate() {
            assert_eq!(g.status(), Status::Playing);
            if k % 2 == 0 {
                g.click(x, y)
            } else {
                g.click(x + N + 1, y)
            }
            g.click(x, y); // al doilea clic pe aceeași diferență nu e greșeală
        }
        assert_eq!((g.status(), g.mistakes()), (Status::Won, 0));
    }

    #[test]
    fn three_wrong_guesses_lose_and_the_gap_is_inert() {
        let mut g = FractalDifferences::new(5);
        let diffs = g.differences();
        g.click(N, 0); // coloana dintre imagini
        assert_eq!(g.mistakes(), 0);
        let same: Vec<(usize, usize)> = (0..N * N)
            .map(|i| (i % N, i / N))
            .filter(|c| !diffs.contains(c))
            .take(3)
            .collect();
        for (x, y) in same {
            g.click(x, y);
        }
        assert_eq!(g.status(), Status::Lost);
        let end = g.view();
        g.click(diffs[0].0, diffs[0].1);
        assert_eq!(g.view(), end);
    }
}
