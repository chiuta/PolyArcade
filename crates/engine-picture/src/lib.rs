//! F7 Imagine: tablou din cifre (nonogramă).
//!
//! Cifrele de pe margine spun lungimile grupurilor de celule pline din fiecare
//! rând și coloană. Partida e câștigată când grupurile jucătorului dau aceleași
//! cifre, chiar dacă desenul diferă de cel generat (cifrele pot avea mai multe
//! soluții).
use polyarcade_core::{bg, fractal, Game, Rng, Status, View};

const N: usize = 8;

/// Lungimile grupurilor de `true` consecutive.
pub fn clues(line: impl Iterator<Item = bool>) -> Vec<u8> {
    let (mut out, mut run) = (Vec::new(), 0u8);
    for on in line {
        if on {
            run += 1;
        } else if run > 0 {
            out.push(run);
            run = 0;
        }
    }
    if run > 0 {
        out.push(run);
    }
    out
}

fn row_clues(cell: &dyn Fn(usize) -> bool, r: usize) -> Vec<u8> {
    clues((0..N).map(|c| cell(r * N + c)))
}
fn col_clues(cell: &dyn Fn(usize) -> bool, c: usize) -> Vec<u8> {
    clues((0..N).map(|r| cell(r * N + c)))
}
fn text(c: &[u8]) -> String {
    if c.is_empty() {
        "0".into()
    } else {
        c.iter().map(u8::to_string).collect::<Vec<_>>().join(" ")
    }
}

pub struct PictureGrid {
    pic: [bool; N * N],
    /// 0 = necunoscut, 1 = plin, 2 = marcat gol.
    st: [u8; N * N],
}

impl PictureGrid {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut pic = [false; N * N];
        loop {
            for p in pic.iter_mut() {
                *p = rng.below(100) < 55;
            }
            if pic.iter().any(|&p| p) {
                break;
            }
        }
        PictureGrid {
            pic,
            st: [0; N * N],
        }
    }
    /// Tablou luat dintr-un fractal: triunghiul lui Sierpinski în una dintre cele patru
    /// orientări, covorul lui Sierpinski sau conturul unei mulțimi Julia.
    pub fn fractal(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut pic = [false; N * N];
        match rng.below(8) {
            k @ 0..=3 =>
            {
                #[allow(clippy::needless_range_loop)]
                for i in 0..N * N {
                    let (x, y) = (i % N, i / N);
                    let (x, y) = (
                        if k & 1 == 1 { N - 1 - x } else { x },
                        if k & 2 == 2 { N - 1 - y } else { y },
                    );
                    pic[i] = fractal::sierpinski(x, y);
                }
            }
            4 => {
                let (ox, oy) = (rng.below(2), rng.below(2));
                #[allow(clippy::needless_range_loop)]
                for i in 0..N * N {
                    pic[i] = fractal::carpet(i % N + ox, i / N + oy);
                }
            }
            _ => loop {
                let c = fractal::JULIA[rng.below(fractal::JULIA.len())];
                let grid =
                    fractal::julia_grid(c, (0.0, 0.0), 1.2 + rng.below(5) as f64 / 10.0, N, 40);
                let cut = 5 + rng.below(6) as u32;
                for i in 0..N * N {
                    pic[i] = grid[i] >= cut;
                }
                let full = pic.iter().filter(|&&p| p).count();
                if (12..=44).contains(&full) {
                    break;
                }
            },
        }
        PictureGrid {
            pic,
            st: [0; N * N],
        }
    }
    pub fn picture(&self) -> [bool; N * N] {
        self.pic
    }
}

impl Game for PictureGrid {
    fn split(&self) -> Option<Vec<bool>> {
        // Ghidul vede cifrele de pe margini, pilotul vede grila.
        Some(
            (0..(N + 1) * (N + 1))
                .map(|i| i % (N + 1) == 0 || i / (N + 1) == 0)
                .collect(),
        )
    }
    fn view(&self) -> View {
        let (pic, st) = (&self.pic, &self.st);
        let goal = |i: usize| pic[i];
        let mine = |i: usize| st[i] == 1;
        let mut v = View::new(N + 1, N + 1);
        for k in 0..N {
            let (rc, cc) = (row_clues(&goal, k), col_clues(&goal, k));
            let row_ok = rc == row_clues(&mine, k);
            let col_ok = cc == col_clues(&mine, k);
            v.set(
                0,
                k + 1,
                text(&rc),
                if row_ok { bg::GOOD } else { bg::DIM },
                false,
            );
            v.set(
                k + 1,
                0,
                text(&cc),
                if col_ok { bg::GOOD } else { bg::DIM },
                false,
            );
        }
        #[allow(clippy::needless_range_loop)]
        for i in 0..N * N {
            let (t, color) = match st[i] {
                1 => ("█", bg::ACCENT),
                2 => ("×", bg::EMPTY),
                _ => ("", bg::PLAIN),
            };
            v.set(i % N + 1, i / N + 1, t, color, false);
        }
        v.info = "{h_picture}".into();
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if (1..=N).contains(&x) && (1..=N).contains(&y) && self.status() == Status::Playing {
            let i = (y - 1) * N + x - 1;
            self.st[i] = (self.st[i] + 1) % 3;
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        // Prima celulă care contrazice desenul generat: plină pe nedrept sau încă goală.
        (0..N * N)
            .find(|&i| (self.st[i] == 1) != self.pic[i])
            .map(|i| (i % N + 1, i / N + 1))
    }
    fn status(&self) -> Status {
        let (pic, st) = (&self.pic, &self.st);
        let goal = |i: usize| pic[i];
        let mine = |i: usize| st[i] == 1;
        let done = (0..N).all(|k| {
            row_clues(&goal, k) == row_clues(&mine, k) && col_clues(&goal, k) == col_clues(&mine, k)
        });
        if done {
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
    fn clue_runs() {
        let l = |s: &str| clues(s.chars().map(|c| c == '#'));
        assert_eq!(l("##.#...#"), vec![2, 1, 1]);
        assert_eq!(l("........"), Vec::<u8>::new());
        assert_eq!(l("########"), vec![8]);
        assert_eq!(text(&[]), "0");
        assert_eq!(text(&[2, 1, 1]), "2 1 1");
    }

    #[test]
    fn drawing_the_picture_wins_and_then_locks() {
        for seed in 0..20 {
            let mut g = PictureGrid::new(seed);
            assert_eq!(g.status(), Status::Playing, "seed {seed}");
            let pic = g.picture();
            for i in (0..N * N).filter(|&i| pic[i]) {
                g.click(i % N + 1, i / N + 1);
            }
            assert_eq!(g.status(), Status::Won, "seed {seed}");
            let end = g.view();
            g.click(1, 1);
            assert_eq!(g.view(), end);
        }
    }

    #[test]
    fn fractal_pictures_are_varied_and_solvable() {
        let mut seen = Vec::new();
        for seed in 0..40 {
            let mut g = PictureGrid::fractal(seed);
            let pic = g.picture();
            let full = pic.iter().filter(|&&p| p).count();
            assert!(
                (10..=54).contains(&full),
                "seed {seed}: {full} celule pline"
            );
            for i in (0..N * N).filter(|&i| pic[i]) {
                g.click(i % N + 1, i / N + 1);
            }
            assert_eq!(g.status(), Status::Won, "seed {seed}");
            seen.push(pic);
        }
        seen.sort();
        seen.dedup();
        println!(
            "tablou fractal: {} tablouri distincte din 40 de semințe",
            seen.len()
        );
        assert!(seen.len() >= 10);
        // Triunghiul lui Sierpinski apare întreg printre ele.
        let tri: Vec<bool> = (0..N * N)
            .map(|i| fractal::sierpinski(i % N, i / N))
            .collect();
        assert!(seen.iter().any(|p| p.to_vec() == tri));
    }

    #[test]
    fn clicks_cycle_and_clue_cells_are_inert() {
        let mut g = PictureGrid::new(3);
        g.click(0, 0);
        g.click(0, 3);
        g.click(3, 0);
        assert!(g.st.iter().all(|&s| s == 0));
        g.click(2, 2);
        assert_eq!(g.st[N + 1], 1);
        g.click(2, 2);
        assert_eq!(g.st[N + 1], 2);
        g.click(2, 2);
        assert_eq!(g.st[N + 1], 0);
        assert_eq!(PictureGrid::new(3).view(), PictureGrid::new(3).view());
    }
}
