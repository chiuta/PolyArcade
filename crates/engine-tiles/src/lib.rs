//! F5 Piese: perechi de piese libere pe o așezare în straturi.
//!
//! O piesă este liberă dacă nu are nimic deasupra și are cel puțin o latură
//! (stânga sau dreapta) liberă. Așezarea se generează „de la coadă la cap”:
//! se scot pe rând perechi de poziții libere și li se dă aceeași față, deci
//! ordinea inversă este mereu o soluție.
use polyarcade_core::{bg, Game, Rng, Status, View};

const W: usize = 8;
const H: usize = 5;
const FACES: usize = 18;

fn layout() -> Vec<(usize, usize, usize)> {
    let mut p = Vec::new();
    for y in 0..H {
        for x in 0..W {
            p.push((x, y, 0));
        }
    }
    for y in 1..4 {
        for x in 1..7 {
            p.push((x, y, 1));
        }
    }
    for x in 2..6 {
        p.push((x, 2, 2));
    }
    p // 40 + 18 + 4 = 62 de piese
}

fn face_label(f: u8) -> String {
    let kind = ['▲', '●', '■'][(f as usize / 6) % 3];
    format!("{}{}", kind, f % 6 + 1)
}

pub struct TilePairs {
    pos: Vec<(usize, usize, usize)>,
    face: Vec<u8>,
    present: Vec<bool>,
    sel: Option<usize>,
    solution: Vec<(usize, usize)>,
}

fn find(pos: &[(usize, usize, usize)], present: &[bool], x: i32, y: usize, z: usize) -> bool {
    x >= 0
        && pos
            .iter()
            .zip(present)
            .any(|(&p, &on)| on && p == (x as usize, y, z))
}

fn is_free(pos: &[(usize, usize, usize)], present: &[bool], i: usize) -> bool {
    let (x, y, z) = pos[i];
    present[i]
        && !find(pos, present, x as i32, y, z + 1)
        && !(find(pos, present, x as i32 - 1, y, z) && find(pos, present, x as i32 + 1, y, z))
}

impl TilePairs {
    pub fn new(seed: u64) -> Self {
        let pos = layout();
        let mut rng = Rng::new(seed);
        loop {
            let mut present = vec![true; pos.len()];
            let mut face = vec![0u8; pos.len()];
            let mut solution = Vec::new();
            let mut next_face = 0usize;
            let ok = loop {
                let free: Vec<usize> = (0..pos.len())
                    .filter(|&i| is_free(&pos, &present, i))
                    .collect();
                if free.is_empty() {
                    break present.iter().all(|&p| !p);
                }
                if free.len() < 2 {
                    break false;
                }
                let a = free[rng.below(free.len())];
                let b = loop {
                    let b = free[rng.below(free.len())];
                    if b != a {
                        break b;
                    }
                };
                face[a] = (next_face % FACES) as u8;
                face[b] = face[a];
                next_face += 1;
                present[a] = false;
                present[b] = false;
                solution.push((a, b));
            };
            if ok {
                return TilePairs {
                    present: vec![true; pos.len()],
                    pos,
                    face,
                    sel: None,
                    solution,
                };
            }
        }
    }

    fn top_at(&self, x: usize, y: usize) -> Option<usize> {
        (0..self.pos.len())
            .filter(|&i| self.present[i] && self.pos[i].0 == x && self.pos[i].1 == y)
            .max_by_key(|&i| self.pos[i].2)
    }

    /// Ordinea de scoatere garantată de generator (pentru teste și indicii).
    pub fn solution(&self) -> Vec<((usize, usize), (usize, usize))> {
        self.solution
            .iter()
            .map(|&(a, b)| {
                (
                    (self.pos[a].0, self.pos[a].1),
                    (self.pos[b].0, self.pos[b].1),
                )
            })
            .collect()
    }

    fn has_move(&self) -> bool {
        let free: Vec<usize> = (0..self.pos.len())
            .filter(|&i| is_free(&self.pos, &self.present, i))
            .collect();
        free.iter()
            .enumerate()
            .any(|(k, &a)| free[k + 1..].iter().any(|&b| self.face[a] == self.face[b]))
    }
}

impl Game for TilePairs {
    fn view(&self) -> View {
        let mut v = View::new(W, H);
        for y in 0..H {
            for x in 0..W {
                if let Some(i) = self.top_at(x, y) {
                    let color = if !is_free(&self.pos, &self.present, i) {
                        bg::DIM
                    } else {
                        [bg::PLAIN, bg::ALT, bg::ACCENT][self.pos[i].2]
                    };
                    v.set(x, y, face_label(self.face[i]), color, self.sel == Some(i));
                    v.lift(x, y, self.pos[i].2 as u8 + 1); // straturile sunt reale în 3D
                }
            }
        }
        let left = self.present.iter().filter(|&&p| p).count();
        v.info = format!("{{tiles_left}}: {left}  ·  {{h_tiles}}");
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        let Some(i) = self.top_at(x, y) else { return };
        if !is_free(&self.pos, &self.present, i) {
            return;
        }
        match self.sel {
            Some(j) if j != i && self.present[j] && self.face[j] == self.face[i] => {
                self.present[i] = false;
                self.present[j] = false;
                self.sel = None;
            }
            Some(j) if j == i => self.sel = None,
            _ => self.sel = Some(i),
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        let free: Vec<usize> = (0..self.pos.len())
            .filter(|&i| is_free(&self.pos, &self.present, i))
            .collect();
        // Întâi perechea următoare din soluția generatorului, care duce sigur la capăt;
        // dacă jucătorul a ieșit de pe acel drum, orice pereche liberă.
        let planned = self
            .solution
            .iter()
            .copied()
            .find(|&(a, b)| self.present[a] && self.present[b])
            .filter(|(a, b)| free.contains(a) && free.contains(b));
        let any = || {
            free.iter().enumerate().find_map(|(k, &a)| {
                free[k + 1..]
                    .iter()
                    .find(|&&b| self.face[a] == self.face[b])
                    .map(|&b| (a, b))
            })
        };
        let (a, b) = planned.or_else(any)?;
        let pick = if self.sel == Some(a) { b } else { a };
        Some((self.pos[pick].0, self.pos[pick].1))
    }
    fn status(&self) -> Status {
        if self.present.iter().all(|&p| !p) {
            Status::Won
        } else if self.has_move() {
            Status::Playing
        } else {
            Status::Lost
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_face_comes_in_pairs() {
        let g = TilePairs::new(1);
        assert_eq!(g.pos.len(), 62);
        for f in 0..FACES as u8 {
            assert_eq!(g.face.iter().filter(|&&x| x == f).count() % 2, 0);
        }
    }

    #[test]
    fn generated_boards_are_solvable() {
        for seed in 0..25 {
            let mut g = TilePairs::new(seed);
            for (a, b) in g.solution() {
                assert_eq!(g.status(), Status::Playing, "seed {seed}");
                g.click(a.0, a.1);
                g.click(b.0, b.1);
            }
            assert_eq!(g.status(), Status::Won, "seed {seed}");
        }
    }

    #[test]
    fn covered_tiles_cannot_be_taken() {
        let mut g = TilePairs::new(2);
        let before = g.view();
        g.click(3, 2); // sub stratul 2, în mijlocul unui rând plin
        assert!(g.sel.is_none() || is_free(&g.pos, &g.present, g.sel.unwrap()));
        g.sel = None;
        assert_eq!(g.view(), before);
    }
}
