//! F6 Bile: tun pe coloane.
//!
//! Bila urcă pe coloana aleasă până se lipește. Un grup de cel puțin trei bile
//! vecine de aceeași culoare dispare; bilele rămase fără legătură cu tavanul
//! cad. La fiecare câteva lovituri tavanul coboară cu un rând, cât mai are
//! rezerve. Câștigi când tabla e goală; pierzi când bilele ating linia de jos.
use polyarcade_core::{bg, Game, Rng, Status, View};

const W: usize = 8;
const H: usize = 11;
const COLORS: usize = 4;
const START_ROWS: usize = 4;
const SHOTS_PER_ROW: u32 = 4;
const RESERVE_ROWS: u32 = 8;
type Board = [u8; W * H]; // 0 = gol, 1..=COLORS

fn neighbours(i: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (i % W, i / W);
    [
        (x > 0).then(|| i - 1),
        (x + 1 < W).then(|| i + 1),
        (y > 0).then(|| i - W),
        (y + 1 < H).then(|| i + W),
    ]
    .into_iter()
    .flatten()
}

fn flood(b: &Board, starts: impl Iterator<Item = usize>, same: Option<u8>) -> Vec<usize> {
    let mut seen = [false; W * H];
    let mut stack: Vec<usize> = starts.filter(|&i| b[i] != 0).collect();
    let mut out = Vec::new();
    while let Some(i) = stack.pop() {
        if seen[i] {
            continue;
        }
        seen[i] = true;
        out.push(i);
        stack.extend(
            neighbours(i).filter(|&n| b[n] != 0 && !seen[n] && same.is_none_or(|c| b[n] == c)),
        );
    }
    out
}

/// Unde se lipește o bilă trasă pe coloana `x` (None = coloană plină).
fn landing(b: &Board, x: usize) -> Option<usize> {
    let row = (0..H)
        .rev()
        .find(|&r| b[r * W + x] != 0)
        .map_or(0, |r| r + 1);
    (row < H).then_some(row * W + x)
}

/// Aplică o lovitură și întoarce punctele câștigate.
fn shoot(b: &mut Board, x: usize, color: u8) -> Option<u32> {
    let i = landing(b, x)?;
    b[i] = color;
    let group = flood(b, std::iter::once(i), Some(color));
    let mut points = 0;
    if group.len() >= 3 {
        for &g in &group {
            b[g] = 0;
        }
        points += group.len() as u32 * 10;
        let held = flood(b, 0..W, None);
        #[allow(clippy::needless_range_loop)]
        for j in 0..W * H {
            if b[j] != 0 && !held.contains(&j) {
                b[j] = 0;
                points += 20;
            }
        }
    }
    Some(points)
}

pub struct ColumnBubbles {
    b: Board,
    rng: Rng,
    next: u8,
    shots: u32,
    reserve: u32,
    score: u32,
    crushed: bool,
}

impl ColumnBubbles {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut b = [0u8; W * H];
        for cell in b.iter_mut().take(START_ROWS * W) {
            *cell = 1 + rng.below(COLORS) as u8;
        }
        let mut g = ColumnBubbles {
            b,
            rng,
            next: 1,
            shots: 0,
            reserve: RESERVE_ROWS,
            score: 0,
            crushed: false,
        };
        g.pick_next();
        g
    }

    fn pick_next(&mut self) {
        // Doar culori care mai există pe tablă, ca finalul să fie posibil.
        let present: Vec<u8> = (1..=COLORS as u8).filter(|c| self.b.contains(c)).collect();
        self.next = if present.is_empty() {
            1
        } else {
            present[self.rng.below(present.len())]
        };
    }

    fn lower_ceiling(&mut self) {
        if self.b[(H - 1) * W..].iter().any(|&c| c != 0) {
            self.crushed = true;
            return;
        }
        self.b.copy_within(0..(H - 1) * W, W);
        for x in 0..W {
            self.b[x] = 1 + self.rng.below(COLORS) as u8;
        }
        self.reserve -= 1;
    }

    /// Coloana care scoate cele mai multe puncte acum (indiciu și teste).
    pub fn best_column(&self) -> usize {
        (0..W)
            .filter_map(|x| {
                let mut t = self.b;
                let pts = shoot(&mut t, x, self.next)?;
                // La egalitate, preferă coloana unde bila ajunge lângă aceeași culoare, cât mai sus.
                let i = landing(&self.b, x)?;
                let friends = neighbours(i).filter(|&n| self.b[n] == self.next).count() as u32;
                Some((pts * 100 + friends * 10 + (H - i / W) as u32, x))
            })
            .max()
            .map_or(0, |(_, x)| x)
    }

    pub fn score(&self) -> u32 {
        self.score
    }
    pub fn remaining(&self) -> usize {
        self.b.iter().filter(|&&c| c != 0).count()
    }
}

impl Game for ColumnBubbles {
    fn view(&self) -> View {
        const COLOR: [u8; COLORS + 1] = [bg::EMPTY, bg::ALT, bg::ACCENT, bg::GOOD, bg::BAD];
        let mut v = View::new(W, H + 1);
        for i in 0..W * H {
            let c = self.b[i] as usize;
            if c != 0 {
                v.set(i % W, i / W, "●", COLOR[c], false);
            } else if i / W == H - 1 {
                v.set(i % W, i / W, "", bg::DIM, false);
            }
        }
        for x in 0..W {
            v.set(x, H, "▲", COLOR[self.next as usize], false);
        }
        let until = SHOTS_PER_ROW - self.shots % SHOTS_PER_ROW;
        let ceiling = if self.reserve > 0 {
            format!("{{ceiling_in}}: {until} ({{reserve}}: {})", self.reserve)
        } else {
            "{ceiling_stopped}".to_string()
        };
        v.info = format!("{{score}}: {}  ·  {ceiling}  ·  {{h_column}}", self.score);
        v
    }

    fn click(&mut self, x: usize, _y: usize) {
        if x >= W || self.status() != Status::Playing {
            return;
        }
        let Some(points) = shoot(&mut self.b, x, self.next) else {
            return;
        };
        self.score += points;
        self.shots += 1;
        if self.reserve > 0 && self.shots.is_multiple_of(SHOTS_PER_ROW) && self.remaining() > 0 {
            self.lower_ceiling();
        }
        self.pick_next();
    }

    fn key(&mut self, k: &str) {
        if let Ok(n) = k.parse::<usize>() {
            if (1..=W).contains(&n) {
                self.click(n - 1, 0);
            }
        }
    }

    fn hint(&self) -> Option<(usize, usize)> {
        Some((self.best_column(), H)) // rândul tunului, sub tablă
    }

    fn status(&self) -> Status {
        if self.crushed || self.b[(H - 1) * W..].iter().any(|&c| c != 0) {
            Status::Lost
        } else if self.remaining() == 0 {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(rows: &[&str]) -> Board {
        let mut b = [0u8; W * H];
        for (r, row) in rows.iter().enumerate() {
            for (c, ch) in row.chars().enumerate() {
                b[r * W + c] = ch.to_digit(10).unwrap() as u8;
            }
        }
        b
    }

    #[test]
    fn ball_sticks_under_the_lowest_bubble() {
        let b = board(&["10000000", "10000000"]);
        assert_eq!(landing(&b, 0), Some(2 * W));
        assert_eq!(landing(&b, 3), Some(3));
        let full: Vec<&str> = vec!["10000000"; H];
        assert_eq!(landing(&board(&full), 0), None);
    }

    #[test]
    fn three_in_a_group_pop_and_orphans_fall() {
        // Două bile 2 pe coloana 0 țin agățată o bilă 3; a treia bilă 2 le scoate pe toate.
        let mut b = board(&["20100000", "20000000", "30000000"]);
        b[2 * W] = 0;
        b[W + 1] = 3; // 3 atârnă doar de grupul de 2
        let pts = shoot(&mut b, 0, 2).unwrap();
        assert_eq!(pts, 3 * 10 + 20);
        assert_eq!(b.iter().filter(|&&c| c != 0).count(), 1);
        assert_eq!(b[2], 1);

        let mut two = board(&["20000000"]);
        assert_eq!(shoot(&mut two, 0, 2), Some(0)); // doar două: rămân pe loc
        assert_eq!(two.iter().filter(|&&c| c != 0).count(), 2);
    }

    #[test]
    fn games_are_deterministic_and_always_finish() {
        assert_eq!(ColumnBubbles::new(4).view(), ColumnBubbles::new(4).view());
        let (mut won, mut lost) = (0, 0);
        for seed in 0..40 {
            let mut g = ColumnBubbles::new(seed);
            let mut shots = 0;
            while g.status() == Status::Playing {
                g.click(g.best_column(), 0);
                shots += 1;
                assert!(shots < 2000, "seed {seed} nu se termină");
            }
            if g.status() == Status::Won {
                won += 1
            } else {
                lost += 1
            }
            let end = g.view();
            g.click(0, 0);
            assert_eq!(g.view(), end);
        }
        println!("bile, joc lacom: {won} câștigate, {lost} pierdute");
        assert!(won > 0, "jocul trebuie să poată fi câștigat");
    }

    #[test]
    fn ceiling_comes_down_on_schedule_and_then_stops() {
        let mut g = ColumnBubbles::new(9);
        g.b = [0; W * H];
        g.b[0] = 1;
        g.b[7] = 2;
        g.next = 3;
        for k in 0..SHOTS_PER_ROW as usize {
            g.next = 3;
            g.click([2, 4, 6][k % 3], 0); // cel mult două bile 3 pe coloane nevecine: niciun grup
        }
        assert_eq!(g.reserve, RESERVE_ROWS - 1);
        assert!(g.b[..W].iter().all(|&c| c != 0));
        assert_eq!((g.b[W], g.b[W + 7]), (1, 2));
    }
}
