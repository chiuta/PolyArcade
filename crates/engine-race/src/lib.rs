//! F9 Curse: drumul fractal.
//!
//! Traseul este un profil fractal (deplasarea punctului de mijloc): cotituri
//! mari, cu cotituri mai mici peste ele. Drumul are trei benzi și derulează de
//! sus în jos; mașina trebuie ținută pe drum și ferită de bolovani.
use polyarcade_core::{bg, fractal, Game, Rng, Status, View};

const W: i32 = 9;
const H: i32 = 12;
const CAR_ROW: i32 = H - 2;
const LIVES: u32 = 3;
const GRACE: u32 = 4; // tacturi fără penalizare după o ieșire în decor

pub struct FractalRoad {
    center: Vec<i32>,       // centrul drumului la fiecare distanță
    rock: Vec<Option<i32>>, // bolovan pe una dintre benzi
    x: i32,
    target: i32,
    dist: usize,
    lives: u32,
    grace: u32,
    hill: Vec<f64>, // relieful de lângă drum, tot fractal
}

impl FractalRoad {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let profile = fractal::midpoint(&mut rng, 8, 0.75);
        let mut center: Vec<i32> = profile
            .iter()
            .map(|v| (4.0 + v * 3.5).round().clamp(1.0, 7.0) as i32)
            .collect();
        // Drumul rămâne dintr-o bucată: de la un rând la altul se mută cel mult o bandă.
        for d in 1..center.len() {
            center[d] = center[d].clamp(center[d - 1] - 1, center[d - 1] + 1);
        }
        let mut rock = vec![None; center.len()];
        let mut d = 14;
        while d + 2 < center.len() {
            rock[d] = Some(center[d] + rng.below(3) as i32 - 1);
            d += 4 + rng.below(4);
        }
        let hill = fractal::midpoint(&mut rng, 8, 0.7);
        let x = center[0];
        FractalRoad {
            center,
            rock,
            x,
            target: x,
            dist: 0,
            lives: LIVES,
            grace: 0,
            hill,
        }
    }

    /// Înălțimea reliefului (1–4 trepte) lângă drum: crește cu depărtarea și cu profilul fractal.
    pub fn terrain(&self, d: usize, x: i32) -> u8 {
        let away = ((x - self.center[d]).abs() - 1) as f64;
        (1.0 + self.hill[d].abs() * 2.0 + away * 0.45).clamp(1.0, 4.0) as u8
    }
    pub fn finish(&self) -> usize {
        self.center.len() - 1
    }
    pub fn distance(&self) -> usize {
        self.dist
    }
    pub fn car(&self) -> i32 {
        self.x
    }
    pub fn lives(&self) -> u32 {
        self.lives
    }
    pub fn on_road(&self, d: usize, x: i32) -> bool {
        (x - self.center[d]).abs() <= 1
    }
    /// Banda este liberă la distanța `d`: pe drum și fără bolovan.
    pub fn is_clear(&self, d: usize, x: i32) -> bool {
        self.on_road(d, x) && self.rock[d] != Some(x)
    }
    /// Câte cotituri are traseul (schimbări de bandă ale centrului).
    pub fn bends(&self) -> usize {
        self.center.windows(2).filter(|w| w[0] != w[1]).count()
    }
}

impl Game for FractalRoad {
    fn view(&self) -> View {
        let mut v = View::new(W as usize, H as usize);
        for row in 0..H {
            let d = self.dist as i32 + (CAR_ROW - row);
            if d < 0 || d as usize > self.finish() {
                continue;
            }
            let d = d as usize;
            for x in 0..W {
                if self.on_road(d, x) {
                    let (t, c) = if d == self.finish() {
                        ("▚", bg::GOOD)
                    } else if self.rock[d] == Some(x) {
                        ("●", bg::BAD)
                    } else {
                        ("", bg::PLAIN)
                    };
                    v.set(x as usize, row as usize, t, c, false);
                } else {
                    v.lift(x as usize, row as usize, self.terrain(d, x));
                }
            }
        }
        let shaken = self.grace > 0;
        v.set(
            self.x as usize,
            CAR_ROW as usize,
            "▲",
            if shaken { bg::BAD } else { bg::ACCENT },
            false,
        );
        v.lift(self.x as usize, CAR_ROW as usize, 2);
        v.info = format!(
            "{{distance}}: {}/{}  ·  {{lives}}: {}  ·  {{h_lane}}",
            self.dist,
            self.finish(),
            self.lives
        );
        v
    }

    fn click(&mut self, x: usize, _y: usize) {
        if x < W as usize {
            self.target = x as i32;
        }
    }

    fn key(&mut self, k: &str) {
        match k {
            "left" | "a" => self.target = (self.x - 1).max(0),
            "right" | "d" => self.target = (self.x + 1).min(W - 1),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.status() != Status::Playing {
            return;
        }
        self.x += (self.target - self.x).signum();
        self.dist += 1;
        if self.grace > 0 {
            self.grace -= 1;
        }
        if !self.is_clear(self.dist, self.x) && self.grace == 0 {
            self.lives -= 1;
            self.grace = GRACE;
            // Mașina e repusă pe o bandă liberă a drumului.
            let c = self.center[self.dist];
            self.x = [c, c - 1, c + 1]
                .into_iter()
                .find(|&x| self.is_clear(self.dist, x))
                .unwrap_or(c);
            self.target = self.x;
        }
    }

    fn hint(&self) -> Option<(usize, usize)> {
        // Banda liberă de pe rândul următor din care drumul mai continuă: cea de acum, dacă se poate.
        let d = self.dist;
        if d >= self.finish() {
            return None;
        }
        let open = |d: usize, x: i32| {
            d >= self.finish() || (x - 1..=x + 1).any(|n| self.is_clear(d + 1, n))
        };
        [self.x, self.x - 1, self.x + 1]
            .into_iter()
            .filter(|&n| (0..W).contains(&n) && self.is_clear(d + 1, n))
            .find(|&n| open(d + 1, n))
            .map(|n| (n as usize, CAR_ROW as usize))
    }

    fn tick_ms(&self) -> u32 {
        170
    }

    fn status(&self) -> Status {
        if self.lives == 0 {
            Status::Lost
        } else if self.dist >= self.finish() {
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
    fn roads_are_connected_winding_and_always_passable() {
        let mut bends = Vec::new();
        for seed in 0..60 {
            let g = FractalRoad::new(seed);
            assert_eq!(g.finish(), 256);
            for d in 0..g.finish() {
                assert!((g.center[d] - g.center[d + 1]).abs() <= 1, "seed {seed}");
                assert!((1..=7).contains(&g.center[d]));
                // Există mereu o bandă liberă la care se ajunge de pe o bandă liberă a rândului dinainte.
                let free = |d: usize| (0..W).filter(|&x| g.is_clear(d, x)).collect::<Vec<_>>();
                let (here, next) = (free(d), free(d + 1));
                assert!(
                    next.iter()
                        .any(|&b| here.iter().any(|&a| (a - b).abs() <= 1)),
                    "seed {seed} d {d}"
                );
            }
            bends.push(g.bends());
        }
        bends.sort();
        println!(
            "drum fractal: cotituri pe traseu (min, median, max) = ({}, {}, {})",
            bends[0], bends[30], bends[59]
        );
        assert!(bends[0] >= 20, "traseu prea drept");
        assert_eq!(FractalRoad::new(2).view(), FractalRoad::new(2).view());
    }

    /// Pilot cu două rânduri de anticipare: alege banda liberă de pe rândul următor
    /// din care mai există o continuare liberă.
    fn drive(seed: u64, pilot: bool) -> (Status, u32) {
        let mut g = FractalRoad::new(seed);
        while g.status() == Status::Playing {
            if pilot {
                let (d, x) = (g.distance(), g.car());
                let ahead = |d: usize, x: i32| {
                    d >= g.finish() || (x - 1..=x + 1).any(|n| g.is_clear(d + 1, n))
                };
                let pick = [x, x - 1, x + 1]
                    .into_iter()
                    .filter(|&n| g.is_clear(d + 1, n))
                    .find(|&n| ahead(d + 1, n));
                if let Some(n) = pick {
                    g.click(n as usize, 0);
                }
            }
            g.tick();
        }
        (g.status(), g.lives())
    }

    #[test]
    fn careful_driving_wins_and_hands_off_loses() {
        let piloted: Vec<(Status, u32)> = (0..40).map(|s| drive(s, true)).collect();
        let won = piloted.iter().filter(|r| r.0 == Status::Won).count();
        let clean = piloted.iter().filter(|r| r.1 == LIVES).count();
        let idle = (0..20)
            .filter(|&s| drive(s, false).0 == Status::Won)
            .count();
        println!("drum fractal: pilot atent {won}/40 câștigate ({clean} fără nicio viață pierdută); fără volan {idle}/20");
        assert_eq!(won, 40);
        assert_eq!(idle, 0);
    }

    #[test]
    fn leaving_the_road_costs_one_life_then_a_grace_period() {
        let mut g = FractalRoad::new(7);
        g.x = 0;
        g.target = 0;
        g.center[1] = 5;
        g.center[2] = 5;
        g.tick();
        assert_eq!(g.lives(), LIVES - 1);
        assert!(g.on_road(1, g.car()));
        let end_lives = g.lives();
        g.rock[2] = Some(g.car());
        g.tick(); // perioada de grație: bolovanul nu mai costă
        assert_eq!(g.lives(), end_lives);
    }
}
