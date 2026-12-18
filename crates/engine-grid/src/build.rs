//! Arhitectul și Tabla construită: proiectare de niveluri ca joc.
//!
//! Regulile nivelului sunt fixe: o tablă 5×5 în trei culori, un clic ia un grup de cel puțin două celule
//! la fel, celulele de deasupra cad, iar tabla trebuie golită de tot. Arhitectul nu rezolvă, ci colorează
//! tabla până când automatul lacom (ia mereu grupul cel mai mare) rămâne cu celule, deși o soluție există.
//! Nivelul întreg încape într-un număr (25 de cifre în baza 3), deci se trimite ca o sămânță obișnuită.
use polyarcade_core::{bg, Game, Status, View};
use std::collections::HashSet;

pub const N: usize = 5;
type Board = [u8; N * N];

/// Tabla din codul ei: cifra k în baza 3 este culoarea celulei k (1–3).
pub fn decode(code: u64) -> Board {
    let mut b = [0u8; N * N];
    let mut c = code % 3u64.pow((N * N) as u32);
    for cell in b.iter_mut() {
        *cell = 1 + (c % 3) as u8;
        c /= 3;
    }
    b
}

/// Codul unei table pline (fără celule goale).
pub fn encode(b: &Board) -> u64 {
    b.iter()
        .rev()
        .fold(0, |acc, &c| acc * 3 + (c.max(1) - 1) as u64)
}

fn group_at(b: &Board, i: usize) -> Vec<usize> {
    let color = b[i];
    if color == 0 {
        return Vec::new();
    }
    let (mut seen, mut stack, mut out) = ([false; N * N], vec![i], Vec::new());
    seen[i] = true;
    while let Some(c) = stack.pop() {
        out.push(c);
        let (x, y) = (c % N, c / N);
        let near = [
            (x > 0, c.wrapping_sub(1)),
            (x + 1 < N, c + 1),
            (y > 0, c.wrapping_sub(N)),
            (y + 1 < N, c + N),
        ];
        for (ok, j) in near {
            if ok && !seen[j] && b[j] == color {
                seen[j] = true;
                stack.push(j);
            }
        }
    }
    out
}

/// Grupurile de cel puțin două celule, fiecare o dată, cu celula cea mai mică în față.
fn groups(b: &Board) -> Vec<Vec<usize>> {
    let mut seen = [false; N * N];
    let mut out = Vec::new();
    for i in 0..N * N {
        if !seen[i] && b[i] != 0 {
            let mut g = group_at(b, i);
            g.iter().for_each(|&c| seen[c] = true);
            if g.len() >= 2 {
                g.sort_unstable();
                out.push(g);
            }
        }
    }
    out
}

/// Tabla după ce grupul celulei `i` e luat și coloanele cad. `None` dacă acolo nu e un grup.
fn taken(b: &Board, i: usize) -> Option<Board> {
    let g = group_at(b, i);
    if g.len() < 2 {
        return None;
    }
    let mut next = *b;
    g.iter().for_each(|&c| next[c] = 0);
    for x in 0..N {
        let kept: Vec<u8> = (0..N)
            .rev()
            .map(|y| next[y * N + x])
            .filter(|&c| c != 0)
            .collect();
        for k in 0..N {
            next[(N - 1 - k) * N + x] = kept.get(k).copied().unwrap_or(0);
        }
    }
    Some(next)
}

fn largest(gs: &[Vec<usize>]) -> usize {
    (0..gs.len())
        .max_by_key(|&k| (gs[k].len(), std::cmp::Reverse(k)))
        .unwrap_or(0)
}

/// Câte celule îi rămân automatului lacom.
pub fn greedy_left(mut b: Board) -> usize {
    loop {
        let gs = groups(&b);
        if gs.is_empty() {
            return b.iter().filter(|&&c| c != 0).count();
        }
        b = taken(&b, gs[largest(&gs)][0]).expect("e un grup");
    }
}

/// Caută, în adâncime și cu memorie, un șir de clicuri care golește tabla. Căutarea are un buget de stări;
/// `None` înseamnă „nu am găsit”, ceea ce pentru tablele de 5×5 coincide aproape mereu cu „nu există”.
pub fn solve(b: &Board) -> Option<Vec<usize>> {
    fn go(b: &Board, seen: &mut HashSet<u64>, budget: &mut u32, path: &mut Vec<usize>) -> bool {
        if b.iter().all(|&c| c == 0) {
            return true;
        }
        let key = b.iter().fold(0u64, |a, &c| a * 4 + c as u64);
        if *budget == 0 || !seen.insert(key) {
            return false;
        }
        *budget -= 1;
        // O culoare cu o singură celulă rămasă nu mai poate fi luată niciodată.
        if (1..=3).any(|col| b.iter().filter(|&&c| c == col).count() == 1) {
            return false;
        }
        for g in groups(b) {
            path.push(g[0]);
            if go(&taken(b, g[0]).expect("e un grup"), seen, budget, path) {
                return true;
            }
            path.pop();
        }
        false
    }
    let (mut seen, mut budget, mut path) = (HashSet::new(), 60_000u32, Vec::new());
    go(b, &mut seen, &mut budget, &mut path).then_some(path)
}

const LOOK: [(&str, u8); 4] = [
    ("", bg::EMPTY),
    ("●", bg::PLAIN),
    ("■", bg::ALT),
    ("▲", bg::ACCENT),
];

fn draw(b: &Board) -> View {
    let mut v = View::new(N, N);
    for i in 0..N * N {
        let (t, c) = LOOK[b[i] as usize];
        v.set(i % N, i / N, t, c, false);
    }
    v
}

// ---------------------------------------------------------------- Arhitectul
pub struct Architect {
    b: Board,
    greedy: usize,
    solvable: bool,
}

impl Architect {
    pub fn new(seed: u64) -> Self {
        // Pornește de la dungi: lacomul le golește ușor, deci tabla de început nu e niciodată gata.
        let turn = (seed % 3) as u8;
        let mut b = [0u8; N * N];
        for (i, c) in b.iter_mut().enumerate() {
            *c = 1 + ((i / N) as u8 / 2 + turn) % 3;
        }
        let mut g = Architect {
            b,
            greedy: 0,
            solvable: false,
        };
        g.judge();
        g
    }
    fn judge(&mut self) {
        self.greedy = greedy_left(self.b);
        self.solvable = solve(&self.b).is_some();
    }
    pub fn code(&self) -> u64 {
        encode(&self.b)
    }
}

impl Game for Architect {
    fn view(&self) -> View {
        let mut v = draw(&self.b);
        v.info = format!(
            "{{h_build}}  ·  {{arch_greedy}}: {}  ·  {{arch_solution}}: {}  ·  {{arch_code}}: {}",
            self.greedy,
            if self.solvable { "✓" } else { "✗" },
            self.code()
        );
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if self.status() == Status::Playing && x < N && y < N {
            self.b[y * N + x] = self.b[y * N + x] % 3 + 1;
            self.judge();
        }
    }
    fn key(&mut self, _k: &str) {}
    fn status(&self) -> Status {
        if self.greedy > 0 && self.solvable {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

// ---------------------------------------------------------------- Tabla construită
/// Un nivel făcut de un arhitect: sămânța este chiar codul tablei.
pub struct Built {
    b: Board,
}

impl Built {
    pub fn new(code: u64) -> Self {
        Built { b: decode(code) }
    }
}

impl Game for Built {
    fn view(&self) -> View {
        let mut v = draw(&self.b);
        v.info = format!(
            "{{inv_left}}: {}  ·  {{h_built}}",
            self.b.iter().filter(|&&c| c != 0).count()
        );
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if x < N && y < N {
            if let Some(next) = taken(&self.b, y * N + x) {
                self.b = next;
            }
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        if self.status() != Status::Playing {
            return None;
        }
        // Întâi drumul care golește tabla; dacă nu mai există, măcar grupul cel mai mare.
        let cell = solve(&self.b)
            .and_then(|p| p.first().copied())
            .unwrap_or_else(|| {
                let gs = groups(&self.b);
                gs[largest(&gs)][0]
            });
        Some((cell % N, cell / N))
    }
    fn status(&self) -> Status {
        if self.b.iter().all(|&c| c == 0) {
            Status::Won
        } else if groups(&self.b).is_empty() {
            Status::Lost
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use polyarcade_core::Rng;

    #[test]
    fn codes_round_trip_and_start_boards_are_not_finished() {
        for code in [0u64, 1, 12_345_678_901, 3u64.pow(25) - 1] {
            assert_eq!(encode(&decode(code)), code);
        }
        for seed in 0..6 {
            let a = Architect::new(seed);
            assert_eq!(
                (a.status(), a.greedy),
                (Status::Playing, 0),
                "dungile se golesc lacom"
            );
        }
    }

    #[test]
    fn a_trap_for_the_greedy_exists_is_found_and_plays_as_a_level() {
        // Căutăm la întâmplare o tablă pe care lacomul o pierde, dar care are soluție.
        let mut rng = Rng::new(2026);
        let trap = (0..4000).find_map(|_| {
            let code = rng.next_u64() % 3u64.pow(25);
            let b = decode(code);
            (greedy_left(b) > 0 && solve(&b).is_some()).then_some(code)
        });
        let code = trap.expect("printre 4000 de table există o capcană");
        // Lacomul pierde nivelul; cine urmează indiciul îl câștigă.
        let mut g = Built::new(code);
        while g.status() == Status::Playing {
            let gs = groups(&g.b);
            let c = gs[largest(&gs)][0];
            g.click(c % N, c / N);
        }
        assert_eq!(g.status(), Status::Lost);
        let mut g = Built::new(code);
        while let Some((x, y)) = g.hint() {
            g.click(x, y);
        }
        assert_eq!(g.status(), Status::Won);
        // Arhitectul recunoaște aceeași tablă drept construcție reușită.
        let mut a = Architect::new(0);
        a.b = decode(code);
        a.judge();
        assert_eq!((a.status(), a.code()), (Status::Won, code));
    }

    #[test]
    fn clicks_recolor_and_gravity_drops() {
        let mut a = Architect::new(0);
        let before = a.b[7];
        a.click(2, 1);
        assert_eq!(a.b[7], before % 3 + 1);
        let mut b = decode(0); // totul de culoarea 1
        b[20] = 2;
        b[21] = 2;
        let next = taken(&b, 20).unwrap();
        assert_eq!(
            (next[0], next[1], next[20], next[21]),
            (0, 0, 1, 1),
            "coloanele cad peste golul de jos"
        );
        assert!(taken(&next, 0).is_none());
    }
}
