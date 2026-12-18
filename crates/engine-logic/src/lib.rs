//! F14 Logică: alunecare cu puteri de doi, sudoku, stingerea luminilor, arheologul.
use polyarcade_core::{bg, Game, Rng, Status, View};

// ---------------------------------------------------------------- Puteri de doi
pub struct PowersOfTwo {
    b: [u32; 16],
    rng: Rng,
    score: u32,
}

/// Strânge o linie spre indexul 0 și unește perechile egale o singură dată.
pub fn slide(line: [u32; 4]) -> ([u32; 4], u32) {
    let mut out = [0u32; 4];
    let (mut n, mut gained, mut last) = (0usize, 0u32, 0u32);
    for v in line {
        if v == 0 {
            continue;
        }
        if last == v {
            out[n - 1] = v * 2;
            gained += v * 2;
            last = 0;
        } else {
            out[n] = v;
            n += 1;
            last = v;
        }
    }
    (out, gained)
}

impl PowersOfTwo {
    pub fn new(seed: u64) -> Self {
        let mut g = PowersOfTwo {
            b: [0; 16],
            rng: Rng::new(seed),
            score: 0,
        };
        g.spawn();
        g.spawn();
        g
    }
    fn spawn(&mut self) {
        let empty: Vec<usize> = (0..16).filter(|&i| self.b[i] == 0).collect();
        if empty.is_empty() {
            return;
        }
        let i = empty[self.rng.below(empty.len())];
        self.b[i] = if self.rng.below(10) == 0 { 4 } else { 2 };
    }
    fn idx(dir: u8, line: usize, i: usize) -> usize {
        match dir {
            0 => line * 4 + i,       // stânga
            1 => line * 4 + 3 - i,   // dreapta
            2 => i * 4 + line,       // sus
            _ => (3 - i) * 4 + line, // jos
        }
    }
    fn shift(&mut self, dir: u8) {
        let mut moved = false;
        for line in 0..4 {
            let cur = [0, 1, 2, 3].map(|i| self.b[Self::idx(dir, line, i)]);
            let (out, gained) = slide(cur);
            if out != cur {
                moved = true;
            }
            self.score += gained;
            #[allow(clippy::needless_range_loop)]
            for i in 0..4 {
                self.b[Self::idx(dir, line, i)] = out[i];
            }
        }
        if moved {
            self.spawn();
        }
    }
    fn can_move(&self) -> bool {
        (0..16).any(|i| {
            self.b[i] == 0
                || (i % 4 < 3 && self.b[i] == self.b[i + 1])
                || (i < 12 && self.b[i] == self.b[i + 4])
        })
    }
}

impl Game for PowersOfTwo {
    fn view(&self) -> View {
        let mut v = View::new(4, 4);
        for i in 0..16 {
            let n = self.b[i];
            let (t, c) = if n == 0 {
                (String::new(), bg::EMPTY)
            } else {
                (
                    n.to_string(),
                    if n >= 128 {
                        bg::ACCENT
                    } else if n >= 16 {
                        bg::ALT
                    } else {
                        bg::PLAIN
                    },
                )
            };
            v.set(i % 4, i / 4, t, c, false);
        }
        v.info = format!("{{score}}: {}  ·  {{h_arrows}}", self.score);
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        // Marginile grilei țin loc de săgeți pe ecranele tactile.
        match (x, y) {
            (0, 1..=2) => self.shift(0),
            (3, 1..=2) => self.shift(1),
            (1..=2, 0) => self.shift(2),
            (1..=2, 3) => self.shift(3),
            _ => {}
        }
    }
    fn key(&mut self, k: &str) {
        match k {
            "left" | "a" => self.shift(0),
            "right" | "d" => self.shift(1),
            "up" | "w" => self.shift(2),
            "down" | "s" => self.shift(3),
            _ => {}
        }
    }
    fn status(&self) -> Status {
        if self.b.iter().any(|&n| n >= 2048) {
            Status::Won
        } else if self.can_move() {
            Status::Playing
        } else {
            Status::Lost
        }
    }
}

// ---------------------------------------------------------------------- Sudoku
fn fits(b: &[u8; 81], i: usize, v: u8) -> bool {
    let (r, c) = (i / 9, i % 9);
    for k in 0..9 {
        if b[r * 9 + k] == v || b[k * 9 + c] == v {
            return false;
        }
        let (br, bc) = (r / 3 * 3 + k / 3, c / 3 * 3 + k % 3);
        if b[br * 9 + bc] == v {
            return false;
        }
    }
    true
}

fn fill(b: &mut [u8; 81], rng: &mut Rng) -> bool {
    let Some(i) = b.iter().position(|&v| v == 0) else {
        return true;
    };
    let mut digits = [1u8, 2, 3, 4, 5, 6, 7, 8, 9];
    rng.shuffle(&mut digits);
    for v in digits {
        if fits(b, i, v) {
            b[i] = v;
            if fill(b, rng) {
                return true;
            }
            b[i] = 0;
        }
    }
    false
}

/// Numără soluțiile, oprindu-se la `limit`.
pub fn count_solutions(b: &mut [u8; 81], limit: usize) -> usize {
    // Alege celula goală cu cei mai puțini candidați.
    let mut best: Option<(usize, usize)> = None;
    for i in 0..81 {
        if b[i] == 0 {
            let n = (1..=9).filter(|&v| fits(b, i, v)).count();
            if best.is_none_or(|(_, bn)| n < bn) {
                best = Some((i, n));
            }
        }
    }
    let Some((i, _)) = best else { return 1 };
    let mut total = 0;
    for v in 1..=9 {
        if fits(b, i, v) {
            b[i] = v;
            total += count_solutions(b, limit - total);
            b[i] = 0;
            if total >= limit {
                break;
            }
        }
    }
    total
}

pub struct Sudoku {
    given: [bool; 81],
    b: [u8; 81],
    sol: [u8; 81],
    sel: Option<usize>,
}

impl Sudoku {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut sol = [0u8; 81];
        fill(&mut sol, &mut rng);
        let mut b = sol;
        let mut order: Vec<usize> = (0..81).collect();
        rng.shuffle(&mut order);
        let mut clues = 81;
        for i in order {
            if clues <= 30 {
                break;
            }
            let keep = b[i];
            b[i] = 0;
            if count_solutions(&mut b.clone(), 2) == 1 {
                clues -= 1;
            } else {
                b[i] = keep;
            }
        }
        let mut given = [false; 81];
        for i in 0..81 {
            given[i] = b[i] != 0;
        }
        Sudoku {
            given,
            b,
            sol,
            sel: None,
        }
    }
    pub fn puzzle(&self) -> [u8; 81] {
        let mut p = [0u8; 81];
        #[allow(clippy::needless_range_loop)]
        for i in 0..81 {
            if self.given[i] {
                p[i] = self.b[i];
            }
        }
        p
    }
    pub fn solution(&self) -> [u8; 81] {
        self.sol
    }
}

impl Game for Sudoku {
    fn view(&self) -> View {
        let mut v = View::new(9, 9);
        for i in 0..81 {
            let (r, c) = (i / 9, i % 9);
            let checker = (r / 3 + c / 3) % 2 == 0;
            let n = self.b[i];
            let color = if n != 0 && !self.given[i] && n != self.sol[i] {
                bg::BAD
            } else if self.given[i] {
                if checker {
                    bg::ALT
                } else {
                    bg::DIM
                }
            } else {
                bg::PLAIN
            };
            let t = if n == 0 { String::new() } else { n.to_string() };
            v.set(c, r, t, color, self.sel == Some(i));
        }
        v.info = "{h_sudoku}".into();
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if x < 9 && y < 9 {
            self.sel = Some(y * 9 + x);
        }
    }
    fn key(&mut self, k: &str) {
        if let (Some(i), Ok(n)) = (self.sel, k.parse::<u8>()) {
            if n <= 9 && !self.given[i] {
                self.b[i] = n;
            }
        }
    }
    fn secret(&self) -> Option<String> {
        (self.status() == Status::Won)
            .then(|| self.sol.iter().map(|d| char::from(b'0' + d)).collect())
    }
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        // Un indiciu e de neînlocuit dacă, fără el, grila capătă a doua soluție.
        let puzzle = self.puzzle();
        let given: Vec<usize> = (0..81).filter(|&i| self.given[i]).collect();
        let cells: Vec<(usize, usize)> = given
            .iter()
            .filter(|&&i| {
                let mut b = puzzle;
                b[i] = 0;
                count_solutions(&mut b, 2) > 1
            })
            .map(|&i| (i % 9, i / 9))
            .collect();
        Some((
            format!("{{w_sudoku}} {}/{}", cells.len(), given.len()),
            cells,
        ))
    }
    fn hint(&self) -> Option<(usize, usize)> {
        // Prima celulă goală sau greșită; cifrele greșite se văd deja colorate.
        (0..81)
            .find(|&i| self.b[i] != self.sol[i])
            .map(|i| (i % 9, i / 9))
    }
    fn status(&self) -> Status {
        if self.b == self.sol {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

// ------------------------------------------------------------ Stinge luminile
pub struct LightsOut {
    on: [bool; 25],
    moves: u32,
    recipe: Vec<usize>,
    /// Celulele care mai trebuie apăsate o dată ca tabla să se stingă.
    need: [bool; 25],
}

impl LightsOut {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut g = LightsOut {
            on: [false; 25],
            moves: 0,
            recipe: Vec::new(),
            need: [false; 25],
        };
        // Pornind de la tabla stinsă, orice șir de apăsări dă o tablă rezolvabilă.
        while g.recipe.len() < 10 || g.on.iter().all(|&l| !l) {
            let i = rng.below(25);
            g.toggle(i % 5, i / 5);
            g.recipe.push(i);
        }
        g
    }
    fn toggle(&mut self, x: usize, y: usize) {
        self.need[y * 5 + x] ^= true; // două apăsări pe aceeași celulă se anulează
        let mut flip = |x: i32, y: i32| {
            if (0..5).contains(&x) && (0..5).contains(&y) {
                let i = (y * 5 + x) as usize;
                self.on[i] = !self.on[i];
            }
        };
        let (x, y) = (x as i32, y as i32);
        flip(x, y);
        flip(x - 1, y);
        flip(x + 1, y);
        flip(x, y - 1);
        flip(x, y + 1);
    }
    /// Apăsările care au construit tabla; repetate, o sting.
    pub fn recipe(&self) -> &[usize] {
        &self.recipe
    }
}

impl Game for LightsOut {
    fn view(&self) -> View {
        let mut v = View::new(5, 5);
        for i in 0..25 {
            let (t, c) = if self.on[i] {
                ("●", bg::ACCENT)
            } else {
                ("", bg::DIM)
            };
            v.set(i % 5, i / 5, t, c, false);
        }
        v.info = format!("{{moves}}: {}  ·  {{h_lights}}", self.moves);
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if x < 5 && y < 5 {
            self.toggle(x, y);
            self.moves += 1;
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        self.need.iter().position(|&n| n).map(|i| (i % 5, i / 5))
    }
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        let cells: Vec<(usize, usize)> = (0..25)
            .filter(|&i| self.need[i])
            .map(|i| (i % 5, i / 5))
            .collect();
        Some((format!("{{w_lights}} {}", cells.len()), cells))
    }
    fn status(&self) -> Status {
        if self.on.iter().all(|&l| !l) {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

// ---------------------------------------------------------------- Arheologul
/// Jocul de alunecare, jucat invers: se dau tabla de la început și cea găsită la sfârșit,
/// iar jucătorul reconstituie mutările dintre ele. Fără piese noi, deci totul se poate deduce.
pub struct Archaeologist {
    target: [u32; 16],
    b: [u32; 16],
    left: u32,
}

/// Tabla după o alunecare în direcția `dir` (0 stânga, 1 dreapta, 2 sus, 3 jos), fără piese noi.
pub fn shifted(b: [u32; 16], dir: u8) -> [u32; 16] {
    let mut out = b;
    for line in 0..4 {
        let cur = [0, 1, 2, 3].map(|i| b[PowersOfTwo::idx(dir, line, i)]);
        let (res, _) = slide(cur);
        for i in 0..4 {
            out[PowersOfTwo::idx(dir, line, i)] = res[i];
        }
    }
    out
}

/// Prima mutare a unui drum de cel mult `left` mutări de la `b` la `target`, dacă există vreunul.
fn path(b: [u32; 16], target: &[u32; 16], left: u32) -> Option<u8> {
    if left == 0 {
        return None;
    }
    for dir in 0..4u8 {
        let next = shifted(b, dir);
        if next == b {
            continue;
        }
        if next == *target || path(next, target, left - 1).is_some() {
            return Some(dir);
        }
    }
    None
}

impl Archaeologist {
    pub const MOVES: u32 = 4;
    /// Săgețile de sub tabla de lucru, în ordinea direcțiilor: stânga, dreapta, sus, jos.
    const ARROWS: [(usize, &'static str); 4] = [(5, "←"), (8, "→"), (6, "↑"), (7, "↓")];

    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed ^ 0x6172_6865);
        loop {
            let mut b = [0u32; 16];
            let mut order: Vec<usize> = (0..16).collect();
            rng.shuffle(&mut order);
            for &i in &order[..7] {
                b[i] = [2, 2, 2, 4, 4, 8][rng.below(6)];
            }
            let (mut t, mut made) = (b, 0);
            for _ in 0..40 {
                let next = shifted(t, rng.below(4) as u8);
                if next != t {
                    t = next;
                    made += 1;
                    if made == Self::MOVES {
                        break;
                    }
                }
            }
            // Săpătura trebuie să ceară chiar toate mutările: fără drum mai scurt până la tabla găsită.
            if made == Self::MOVES && path(b, &t, Self::MOVES - 1).is_none() {
                return Archaeologist {
                    target: t,
                    b,
                    left: Self::MOVES,
                };
            }
        }
    }
    fn shift(&mut self, dir: u8) {
        if self.status() != Status::Playing {
            return;
        }
        let next = shifted(self.b, dir);
        if next != self.b {
            self.b = next;
            self.left -= 1;
        }
    }
}

impl Game for Archaeologist {
    fn split(&self) -> Option<Vec<bool>> {
        // Ghidul vede tabla găsită (stânga), pilotul vede tabla de lucru și săgețile.
        Some((0..54).map(|i| i % 9 < 4 && i / 9 < 4).collect())
    }
    fn view(&self) -> View {
        let mut v = View::new(9, 6);
        let tile = |n: u32| {
            if n >= 16 {
                bg::ACCENT
            } else if n >= 8 {
                bg::ALT
            } else {
                bg::PLAIN
            }
        };
        for i in 0..16 {
            let (t, n) = (self.target[i], self.b[i]);
            v.set(
                i % 4,
                i / 4,
                if t == 0 { String::new() } else { t.to_string() },
                if t == 0 { bg::DIM } else { tile(t) },
                false,
            );
            // O piesă aflată deja la locul ei din tabla găsită e marcată.
            let c = if n == 0 {
                bg::EMPTY
            } else if n == t {
                bg::GOOD
            } else {
                tile(n)
            };
            v.set(
                5 + i % 4,
                i / 4,
                if n == 0 { String::new() } else { n.to_string() },
                c,
                false,
            );
        }
        for (x, a) in Self::ARROWS {
            v.set(x, 5, a, bg::BACK, false);
        }
        v.info = format!("{{moves_left}}: {}  ·  {{h_arch}}", self.left);
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if y == 5 {
            if let Some(dir) = Self::ARROWS.iter().position(|&(ax, _)| ax == x) {
                self.shift(dir as u8);
            }
        }
    }
    fn key(&mut self, k: &str) {
        match k {
            "left" | "a" => self.shift(0),
            "right" | "d" => self.shift(1),
            "up" | "w" => self.shift(2),
            "down" | "s" => self.shift(3),
            _ => {}
        }
    }
    fn hint(&self) -> Option<(usize, usize)> {
        path(self.b, &self.target, self.left).map(|dir| (Self::ARROWS[dir as usize].0, 5))
    }
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        let cells = (0..16)
            .filter(|&i| self.b[i] != 0 && self.b[i] == self.target[i])
            .map(|i| (5 + i % 4, i / 4))
            .collect();
        Some(("{w_arch}".to_string(), cells))
    }
    fn status(&self) -> Status {
        if self.b == self.target {
            Status::Won
        } else if self.left == 0 {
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
    fn archaeologist_needs_all_moves_and_hints_dig_it_up() {
        for seed in 0..40 {
            let mut g = Archaeologist::new(seed);
            assert!(
                path(g.b, &g.target, Archaeologist::MOVES - 1).is_none(),
                "sămânța {seed} are un drum mai scurt"
            );
            let mut steps = 0;
            while g.status() == Status::Playing {
                let (x, y) = g.hint().expect("cât timp se mai poate, există indiciu");
                g.click(x, y);
                steps += 1;
            }
            assert_eq!(
                (g.status(), steps),
                (Status::Won, Archaeologist::MOVES),
                "sămânța {seed}"
            );
        }
    }

    #[test]
    fn archaeologist_wrong_moves_lose() {
        let mut lost = 0;
        for seed in 0..20 {
            let mut g = Archaeologist::new(seed);
            for k in ["left", "up", "right", "down", "left", "up", "right", "down"] {
                g.key(k);
            }
            assert_ne!(
                g.status(),
                Status::Playing,
                "patru mutări încheie mereu partida"
            );
            lost += (g.status() == Status::Lost) as u32;
        }
        assert!(
            lost >= 15,
            "un drum fix nu dezgroapă aproape nimic: {lost}/20 pierdute"
        );
    }

    #[test]
    fn why_marks_real_mathematics() {
        // Stinge luminile: apăsând toate celulele marcate, în orice ordine, tabla se stinge.
        let mut g = LightsOut::new(3);
        let (_, mut cells) = g.why().unwrap();
        cells.reverse();
        for (x, y) in cells {
            g.click(x, y);
        }
        assert_eq!(g.status(), Status::Won);
        // Sudoku: fiecare indiciu marcat e de neînlocuit (fără el apare a doua soluție).
        let s = Sudoku::new(3);
        let (text, cells) = s.why().unwrap();
        assert!(!cells.is_empty() && text.starts_with("{w_sudoku}"));
        let (x, y) = cells[0];
        let mut b = s.puzzle();
        b[y * 9 + x] = 0;
        assert!(count_solutions(&mut b, 2) > 1);
    }

    #[test]
    fn slide_merges_each_pair_once() {
        assert_eq!(slide([2, 2, 2, 2]), ([4, 4, 0, 0], 8));
        assert_eq!(slide([2, 0, 2, 4]), ([4, 4, 0, 0], 4));
        assert_eq!(slide([4, 2, 0, 2]), ([4, 4, 0, 0], 4));
        assert_eq!(slide([0, 0, 0, 2]), ([2, 0, 0, 0], 0));
    }

    #[test]
    fn powers_same_seed_same_game() {
        let (mut a, mut b) = (PowersOfTwo::new(5), PowersOfTwo::new(5));
        for k in ["left", "up", "right", "down", "left", "left", "up"] {
            a.key(k);
            b.key(k);
        }
        assert_eq!(a.view(), b.view());
        assert_ne!(PowersOfTwo::new(5).view(), PowersOfTwo::new(6).view());
    }

    #[test]
    fn sudoku_has_exactly_one_solution() {
        for seed in 0..5 {
            let g = Sudoku::new(seed);
            let mut p = g.puzzle();
            assert_eq!(count_solutions(&mut p, 2), 1, "seed {seed}");
            assert!(g.puzzle().iter().filter(|&&v| v != 0).count() <= 40);
        }
    }

    #[test]
    fn sudoku_filling_the_solution_wins() {
        let mut g = Sudoku::new(11);
        let sol = g.solution();
        assert_eq!(g.status(), Status::Playing);
        #[allow(clippy::needless_range_loop)]
        for i in 0..81 {
            g.click(i % 9, i / 9);
            g.key(&sol[i].to_string());
        }
        assert_eq!(g.status(), Status::Won);
    }

    #[test]
    fn lights_out_is_solvable_by_its_recipe() {
        for seed in 0..20 {
            let mut g = LightsOut::new(seed);
            assert_eq!(g.status(), Status::Playing);
            for i in g.recipe().to_vec() {
                g.click(i % 5, i / 5);
            }
            assert_eq!(g.status(), Status::Won, "seed {seed}");
        }
    }
}

// ---------------------------------------------------------------- Ceasul binar
/// Ceas cu cifre codificate binar: patru coloane (cifrele HH:MM), patru rânduri (8, 4, 2, 1 de sus în jos).
/// Sămânța este minutul zilei: aceeași sămânță dă aceeași oră. Jucătorul aprinde punctele care arată ora;
/// jucat de automat, tabla ajunge să afișeze ora, deci o pagină care îl pornește în fiecare minut e un ceas.
pub struct BinaryClock {
    target: [bool; 16],
    lit: [bool; 16],
    digits: [u8; 4],
    moves: u32,
}

impl BinaryClock {
    /// Câte biți are fiecare coloană: ora (0–2)(0–9), minutul (0–5)(0–9).
    const BITS: [u8; 4] = [2, 4, 3, 4];

    pub fn new(seed: u64) -> Self {
        let t = (seed % 1440) as u32;
        let (h, m) = (t / 60, t % 60);
        let digits = [
            (h / 10) as u8,
            (h % 10) as u8,
            (m / 10) as u8,
            (m % 10) as u8,
        ];
        let mut target = [false; 16];
        for (c, d) in digits.iter().enumerate() {
            for bit in 0..4 {
                target[(3 - bit) * 4 + c] = d >> bit & 1 == 1; // rândul 3 = bitul 1, rândul 0 = bitul 8
            }
        }
        let mut lit = [false; 16];
        if target == lit {
            lit[3 * 4] = true; // 00:00: pornește cu un punct în plus, ca să rămână de făcut ceva
        }
        BinaryClock {
            target,
            lit,
            digits,
            moves: 0,
        }
    }

    fn usable(x: usize, y: usize) -> bool {
        (3 - y) < Self::BITS[x] as usize
    }
}

impl Game for BinaryClock {
    fn view(&self) -> View {
        let mut v = View::new(4, 4);
        for i in 0..16 {
            let (x, y) = (i % 4, i / 4);
            let (t, c) = if !Self::usable(x, y) {
                ("", bg::EMPTY)
            } else if self.lit[i] {
                ("●", bg::ACCENT)
            } else {
                ("", bg::DIM)
            };
            v.set(x, y, t, c, false);
        }
        let d = self.digits;
        v.info = format!(
            "{}{}:{}{}  ·  {{moves}}: {}",
            d[0], d[1], d[2], d[3], self.moves
        );
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if x < 4 && y < 4 && Self::usable(x, y) {
            self.lit[y * 4 + x] ^= true;
            self.moves += 1;
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        (0..16)
            .find(|&i| self.lit[i] != self.target[i])
            .map(|i| (i % 4, i / 4))
    }
    fn status(&self) -> Status {
        if self.lit == self.target {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod clock_tests {
    use super::*;

    #[test]
    fn every_minute_of_the_day_is_solvable_by_the_hint_and_shows_the_right_time() {
        for t in 0..1440u64 {
            let mut g = BinaryClock::new(t);
            let mut n = 0;
            while let Some((x, y)) = g.hint() {
                g.click(x, y);
                n += 1;
                assert!(n <= 17, "{t}");
            }
            assert_eq!(g.status(), Status::Won, "{t}");
            let v = g.view();
            assert!(
                v.info.starts_with(&format!("{:02}:{:02}", t / 60, t % 60)),
                "{t}: {}",
                v.info
            );
        }
    }

    #[test]
    fn same_minute_same_board_and_unusable_cells_ignore_clicks() {
        assert_eq!(
            BinaryClock::new(754).view(),
            BinaryClock::new(754 + 1440).view()
        );
        let mut g = BinaryClock::new(754);
        g.click(0, 0); // coloana zecilor de oră nu are bitul 8
        assert_eq!(g.view().cells[0].text, "");
        assert_eq!(g.moves, 0);
    }
}
