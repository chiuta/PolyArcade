//! F13 Cuvinte: vânătoare de cuvinte în grilă și ghicitul pe litere.
use polyarcade_core::{bg, Game, Rng, Status, View};

/// Liste proprii, scurte; se înlocuiesc cu dicționare libere pe limbă.
pub fn words(lang: &str) -> &'static [&'static str] {
    match lang {
        "ro" => &[
            "CASA", "MUNTE", "SOARE", "LUNA", "CARTE", "PADURE", "DRUM", "FLOARE", "STEA", "VANT",
            "PIATRA", "CAMP", "LAC", "POD", "FRUNZA", "IZVOR", "CETATE", "PRIETEN", "LUMINA",
            "TIMP",
        ],
        _ => &[
            "HOUSE", "RIVER", "STONE", "LIGHT", "BRIDGE", "FOREST", "CLOUD", "GARDEN", "ROAD",
            "STAR", "WIND", "FIELD", "LAKE", "LEAF", "SPRING", "CASTLE", "FRIEND", "TIME", "MOON",
            "BOOK",
        ],
    }
}

// ------------------------------------------------------- Vânătoare de cuvinte
const N: usize = 10;
const DIRS: [(i32, i32); 6] = [(1, 0), (0, 1), (1, 1), (-1, 0), (0, -1), (1, -1)];

pub struct WordHunt {
    grid: [u8; N * N],
    found_cell: [bool; N * N],
    list: Vec<(String, bool)>,
    placed: Vec<((usize, usize), (usize, usize))>,
    sel: Option<(usize, usize)>,
}

fn line(a: (usize, usize), b: (usize, usize)) -> Option<Vec<usize>> {
    let (dx, dy) = (b.0 as i32 - a.0 as i32, b.1 as i32 - a.1 as i32);
    if !(dx == 0 || dy == 0 || dx.abs() == dy.abs()) {
        return None;
    }
    let len = dx.abs().max(dy.abs());
    let (sx, sy) = (dx.signum(), dy.signum());
    Some(
        (0..=len)
            .map(|k| ((a.1 as i32 + sy * k) * N as i32 + a.0 as i32 + sx * k) as usize)
            .collect(),
    )
}

impl WordHunt {
    pub fn new(seed: u64, lang: &str) -> Self {
        let mut rng = Rng::new(seed);
        let mut pool: Vec<&str> = words(lang).to_vec();
        rng.shuffle(&mut pool);
        let mut grid = [0u8; N * N];
        let mut list = Vec::new();
        let mut placed = Vec::new();
        for w in pool {
            if list.len() == 8 {
                break;
            }
            let letters = w.as_bytes();
            for _ in 0..300 {
                let (dx, dy) = DIRS[rng.below(DIRS.len())];
                let (x, y) = (rng.below(N) as i32, rng.below(N) as i32);
                let (ex, ey) = (
                    x + dx * (letters.len() as i32 - 1),
                    y + dy * (letters.len() as i32 - 1),
                );
                if !(0..N as i32).contains(&ex) || !(0..N as i32).contains(&ey) {
                    continue;
                }
                let cells = line((x as usize, y as usize), (ex as usize, ey as usize)).unwrap();
                if cells
                    .iter()
                    .zip(letters)
                    .all(|(&c, &l)| grid[c] == 0 || grid[c] == l)
                {
                    for (&c, &l) in cells.iter().zip(letters) {
                        grid[c] = l;
                    }
                    list.push((w.to_string(), false));
                    placed.push(((x as usize, y as usize), (ex as usize, ey as usize)));
                    break;
                }
            }
        }
        for c in grid.iter_mut() {
            if *c == 0 {
                *c = b'A' + rng.below(26) as u8;
            }
        }
        WordHunt {
            grid,
            found_cell: [false; N * N],
            list,
            placed,
            sel: None,
        }
    }

    #[allow(clippy::type_complexity)]
    /// Capetele fiecărui cuvânt ascuns (pentru teste și indicii).
    pub fn placements(&self) -> &[((usize, usize), (usize, usize))] {
        &self.placed
    }
}

impl Game for WordHunt {
    fn view(&self) -> View {
        let mut v = View::new(N, N);
        for i in 0..N * N {
            let color = if self.found_cell[i] {
                bg::GOOD
            } else {
                bg::PLAIN
            };
            let hi = self.sel == Some((i % N, i / N));
            v.set(i % N, i / N, (self.grid[i] as char).to_string(), color, hi);
        }
        let todo: Vec<&str> = self
            .list
            .iter()
            .filter(|w| !w.1)
            .map(|w| w.0.as_str())
            .collect();
        v.info = format!("{{to_find}}: {}  ·  {{h_words}}", todo.join(", "));
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if x >= N || y >= N {
            return;
        }
        let Some(start) = self.sel.take() else {
            self.sel = Some((x, y));
            return;
        };
        let Some(cells) = line(start, (x, y)) else {
            return;
        };
        let fwd: String = cells.iter().map(|&c| self.grid[c] as char).collect();
        let back: String = fwd.chars().rev().collect();
        if let Some(w) = self
            .list
            .iter_mut()
            .find(|w| !w.1 && (w.0 == fwd || w.0 == back))
        {
            w.1 = true;
            for c in cells {
                self.found_cell[c] = true;
            }
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        let k = self.list.iter().position(|w| !w.1)?;
        let (start, end) = self.placed[k];
        Some(if self.sel == Some(start) { end } else { start })
    }
    fn status(&self) -> Status {
        if self.list.iter().all(|w| w.1) {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

// ------------------------------------------------------- Ghicește cuvântul
pub struct GuessWord {
    word: Vec<char>,
    tried: Vec<char>,
}

impl GuessWord {
    pub const MAX_MISSES: usize = 6;
    pub fn new(seed: u64, lang: &str) -> Self {
        let pool = words(lang);
        let w = pool[Rng::new(seed).below(pool.len())];
        GuessWord {
            word: w.chars().collect(),
            tried: Vec::new(),
        }
    }
    fn misses(&self) -> usize {
        self.tried.iter().filter(|c| !self.word.contains(c)).count()
    }
    pub fn answer(&self) -> String {
        self.word.iter().collect()
    }
}

impl Game for GuessWord {
    fn view(&self) -> View {
        let mut v = View::new(self.word.len(), 1);
        let over = self.status() != Status::Playing;
        for (i, c) in self.word.iter().enumerate() {
            let known = self.tried.contains(c);
            let (t, color) = match (known, over) {
                (true, _) => (c.to_string(), bg::GOOD),
                (false, true) => (c.to_string(), bg::BAD),
                (false, false) => ("_".to_string(), bg::PLAIN),
            };
            v.set(i, 0, t, color, false);
        }
        let wrong: String = self
            .tried
            .iter()
            .filter(|c| !self.word.contains(c))
            .collect();
        v.info = format!(
            "{{mistakes}}: {}/{}  {}  ·  {{h_letter}}",
            self.misses(),
            Self::MAX_MISSES,
            wrong
        );
        v
    }
    fn click(&mut self, _x: usize, _y: usize) {}
    fn key(&mut self, k: &str) {
        if self.status() != Status::Playing {
            return;
        }
        let mut it = k.chars();
        if let (Some(c), None) = (it.next(), it.next()) {
            let c = c.to_ascii_uppercase();
            if c.is_ascii_alphabetic() && !self.tried.contains(&c) {
                self.tried.push(c);
            }
        }
    }
    fn status(&self) -> Status {
        if self.word.iter().all(|c| self.tried.contains(c)) {
            Status::Won
        } else if self.misses() >= Self::MAX_MISSES {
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
    fn every_hidden_word_can_be_found() {
        for lang in ["ro", "en"] {
            for seed in 0..20 {
                let mut g = WordHunt::new(seed, lang);
                assert_eq!(g.list.len(), 8, "{lang} {seed}");
                for (a, b) in g.placements().to_vec() {
                    g.click(a.0, a.1);
                    g.click(b.0, b.1);
                }
                assert_eq!(g.status(), Status::Won, "{lang} {seed}");
            }
        }
    }

    #[test]
    fn word_can_be_selected_backwards_but_not_bent() {
        let mut g = WordHunt::new(3, "ro");
        let (a, b) = g.placements()[0];
        g.click(b.0, b.1);
        g.click(a.0, a.1);
        assert!(g.list[0].1);
        assert!(line((0, 0), (2, 1)).is_none());
    }

    #[test]
    fn guess_word_win_and_loss() {
        let mut g = GuessWord::new(4, "ro");
        for c in g.answer().chars() {
            g.key(&c.to_string());
        }
        assert_eq!(g.status(), Status::Won);

        let mut g = GuessWord::new(4, "ro");
        let answer = g.answer();
        let mut wrong = ('A'..='Z').filter(|c| !answer.contains(*c));
        for _ in 0..GuessWord::MAX_MISSES {
            assert_eq!(g.status(), Status::Playing);
            g.key(&wrong.next().unwrap().to_string());
        }
        assert_eq!(g.status(), Status::Lost);
        g.key("left"); // comenzile care nu sunt litere se ignoră
        assert_eq!(g.misses(), GuessWord::MAX_MISSES);
    }
}
