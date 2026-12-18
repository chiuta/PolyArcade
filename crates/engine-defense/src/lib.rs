//! F11 Apărare: turnuri pe traseu.
//!
//! Inamicii vin în valuri pe un traseu generat din sămânță. Turnurile se
//! construiesc cu aur pe orice pătrat liber din afara traseului și trag singure
//! în inamicul cel mai avansat din raza lor. Aurul vine din inamicii doborâți.
use polyarcade_core::{bg, Game, Rng, Status, View};

const W: usize = 10;
const H: usize = 8;
pub const TOWER_COST: u32 = 30;
const START_GOLD: u32 = 70;
const REWARD: u32 = 6;
const RANGE: i32 = 2;
const WAVES: u32 = 8;
const LIVES: u32 = 5;
const STEP_EVERY: u32 = 2; // inamicii înaintează o dată la două tacturi
const SPAWN_EVERY: u32 = 3;
const PAUSE: u32 = 6;

struct Enemy {
    at: usize, // indexul pe traseu
    hp: u32,
}

pub struct TowerTrail {
    path: Vec<(usize, usize)>,
    towers: Vec<(usize, usize)>,
    enemies: Vec<Enemy>,
    gold: u32,
    lives: u32,
    wave: u32,     // valul curent, de la 1
    to_spawn: u32, // inamici rămași de trimis în valul curent
    clock: u32,
    pause: u32,
}

fn make_path(rng: &mut Rng) -> Vec<(usize, usize)> {
    let mut path = Vec::new();
    let mut y = 1 + rng.below(H - 2);
    for x in 0..W {
        path.push((x, y));
        if x % 2 == 1 && x + 1 < W {
            let target = loop {
                let t = rng.below(H);
                if t != y {
                    break t;
                }
            };
            while y != target {
                y = if target > y { y + 1 } else { y - 1 };
                path.push((x, y));
            }
        }
    }
    path
}

impl TowerTrail {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let mut g = TowerTrail {
            path: make_path(&mut rng),
            towers: Vec::new(),
            enemies: Vec::new(),
            gold: START_GOLD,
            lives: LIVES,
            wave: 0,
            to_spawn: 0,
            clock: 0,
            pause: PAUSE,
        };
        g.next_wave();
        g
    }

    fn next_wave(&mut self) {
        self.wave += 1;
        self.to_spawn = 4 + self.wave;
        self.pause = PAUSE;
    }
    fn wave_hp(&self) -> u32 {
        6 + 6 * self.wave
    }

    pub fn path(&self) -> &[(usize, usize)] {
        &self.path
    }
    pub fn gold(&self) -> u32 {
        self.gold
    }
    pub fn lives(&self) -> u32 {
        self.lives
    }
    pub fn can_build(&self, x: usize, y: usize) -> bool {
        x < W && y < H && !self.path.contains(&(x, y)) && !self.towers.contains(&(x, y))
    }
    /// Câte pătrate de traseu vede un turn pus pe (x, y).
    pub fn coverage(&self, x: usize, y: usize) -> usize {
        self.path.iter().filter(|&&p| in_range((x, y), p)).count()
    }
}

fn in_range(t: (usize, usize), p: (usize, usize)) -> bool {
    (t.0 as i32 - p.0 as i32)
        .abs()
        .max((t.1 as i32 - p.1 as i32).abs())
        <= RANGE
}

impl Game for TowerTrail {
    fn view(&self) -> View {
        let mut v = View::new(W, H);
        for i in 0..W * H {
            v.set(i % W, i / W, "", bg::PLAIN, false); // teren de construit
        }
        for (k, &(x, y)) in self.path.iter().enumerate() {
            let mark = if k == 0 {
                "→"
            } else if k + 1 == self.path.len() {
                "⌂"
            } else {
                ""
            };
            v.set(x, y, mark, bg::DIM, false);
        }
        for &(x, y) in &self.towers {
            v.set(x, y, "▲", bg::ACCENT, false);
            v.lift(x, y, 3);
        }
        for e in &self.enemies {
            let (x, y) = self.path[e.at];
            v.set(x, y, e.hp.min(99).to_string(), bg::BAD, false);
            v.lift(x, y, 2);
        }
        v.info = format!(
            "{{gold}}: {}  ·  {{lives}}: {}  ·  {{wave}} {}/{}  ·  {{h_tower}} ({})",
            self.gold, self.lives, self.wave, WAVES, TOWER_COST
        );
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if self.status() == Status::Playing && self.can_build(x, y) && self.gold >= TOWER_COST {
            self.gold -= TOWER_COST;
            self.towers.push((x, y));
        }
    }

    fn key(&mut self, _k: &str) {}

    fn hint(&self) -> Option<(usize, usize)> {
        if self.gold < TOWER_COST {
            return None;
        }
        (0..W * H)
            .map(|i| (i % W, i / W))
            .filter(|&(x, y)| self.can_build(x, y))
            .max_by_key(|&(x, y)| self.coverage(x, y))
    }

    fn tick(&mut self) {
        if self.status() != Status::Playing {
            return;
        }
        self.clock += 1;
        if self.pause > 0 {
            self.pause -= 1;
            return;
        }
        // 1. Turnurile trag în inamicul cel mai avansat din rază.
        for &t in &self.towers {
            let path = &self.path;
            if let Some(e) = self
                .enemies
                .iter_mut()
                .filter(|e| e.hp > 0 && in_range(t, path[e.at]))
                .max_by_key(|e| e.at)
            {
                e.hp -= 1;
            }
        }
        let before = self.enemies.len();
        self.enemies.retain(|e| e.hp > 0);
        self.gold += REWARD * (before - self.enemies.len()) as u32;
        // 2. Inamicii înaintează; cei ajunși la capăt costă o viață.
        if self.clock.is_multiple_of(STEP_EVERY) {
            let end = self.path.len() - 1;
            for e in &mut self.enemies {
                e.at += 1;
            }
            let leaked = self.enemies.iter().filter(|e| e.at > end).count() as u32;
            self.enemies.retain(|e| e.at <= end);
            self.lives = self.lives.saturating_sub(leaked);
        }
        // 3. Intră următorul inamic al valului.
        if self.to_spawn > 0 && self.clock.is_multiple_of(SPAWN_EVERY) {
            self.enemies.push(Enemy {
                at: 0,
                hp: self.wave_hp(),
            });
            self.to_spawn -= 1;
        }
        if self.to_spawn == 0 && self.enemies.is_empty() && self.wave < WAVES && self.lives > 0 {
            self.next_wave();
        }
    }

    fn tick_ms(&self) -> u32 {
        350
    }

    fn status(&self) -> Status {
        if self.lives == 0 {
            Status::Lost
        } else if self.wave == WAVES && self.to_spawn == 0 && self.enemies.is_empty() {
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
    fn path_runs_edge_to_edge_in_single_steps() {
        for seed in 0..50 {
            let g = TowerTrail::new(seed);
            let p = g.path();
            assert_eq!(p[0].0, 0);
            assert_eq!(p[p.len() - 1].0, W - 1);
            for w in p.windows(2) {
                let d = w[0].0.abs_diff(w[1].0) + w[0].1.abs_diff(w[1].1);
                assert_eq!(d, 1, "seed {seed}");
            }
            let mut uniq = p.to_vec();
            uniq.sort();
            uniq.dedup();
            assert_eq!(
                uniq.len(),
                p.len(),
                "seed {seed}: traseul se calcă pe el însuși"
            );
        }
        assert_eq!(TowerTrail::new(3).view(), TowerTrail::new(3).view());
    }

    #[test]
    fn building_rules() {
        let mut g = TowerTrail::new(1);
        let (px, py) = g.path()[3];
        g.click(px, py);
        assert_eq!(g.gold(), START_GOLD); // nu pe traseu
        let free = (0..W * H)
            .map(|i| (i % W, i / W))
            .find(|&(x, y)| g.can_build(x, y))
            .unwrap();
        g.click(free.0, free.1);
        g.click(free.0, free.1); // nu de două ori pe același loc
        assert_eq!(g.gold(), START_GOLD - TOWER_COST);
        let mut built = 1;
        for i in 0..W * H {
            let before = g.gold();
            g.click(i % W, i / W);
            built += (g.gold() < before) as u32;
        }
        assert_eq!(built, START_GOLD / TOWER_COST); // nu pe datorie
    }

    #[test]
    fn without_towers_the_base_falls() {
        let mut g = TowerTrail::new(2);
        let mut ticks = 0;
        while g.status() == Status::Playing {
            g.tick();
            ticks += 1;
            assert!(ticks < 2000);
        }
        assert_eq!(g.status(), Status::Lost);
        let end = g.view();
        g.tick();
        g.click(0, 0);
        assert_eq!(g.view(), end);
    }

    /// Constructor lacom: cumpără, cât are aur, locul liber care vede cel mai mult traseu.
    fn build_greedy(g: &mut TowerTrail) {
        while g.gold() >= TOWER_COST {
            let best = (0..W * H)
                .map(|i| (i % W, i / W))
                .filter(|&(x, y)| g.can_build(x, y))
                .max_by_key(|&(x, y)| g.coverage(x, y));
            match best {
                Some((x, y)) => g.click(x, y),
                None => break,
            }
        }
    }

    #[test]
    fn a_sensible_builder_can_win() {
        let (mut won, mut lost) = (0, 0);
        for seed in 0..40 {
            let mut g = TowerTrail::new(seed);
            let mut ticks = 0;
            while g.status() == Status::Playing {
                build_greedy(&mut g);
                g.tick();
                ticks += 1;
                assert!(ticks < 5000, "seed {seed}");
            }
            if g.status() == Status::Won {
                won += 1
            } else {
                lost += 1
            }
        }
        println!("turnuri, constructor lacom: {won} câștigate, {lost} pierdute");
        assert!(won > 0);
    }
}
