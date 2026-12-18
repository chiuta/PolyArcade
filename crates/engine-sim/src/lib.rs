//! F16 Simulare: grădina.
//!
//! Semeni, aștepți, culegi. Două culturi: una ieftină și rapidă, una scumpă și
//! lentă, dar mai rentabilă. Recolta lăsată prea mult se ofilește. Ținta este o
//! sumă de monede până la sfârșitul sezonului.
use polyarcade_core::{bg, Game, Rng, Status, View};

const W: usize = 5;
const H: usize = 5;
const WITHER_AFTER: u32 = 10;

#[derive(Clone, Copy)]
struct Crop {
    cost: u32,
    grow_min: u32,
    grow_spread: u32,
    pays: u32,
    ripe: &'static str,
}

const CROPS: [Crop; 2] = [
    Crop {
        cost: 2,
        grow_min: 6,
        grow_spread: 3,
        pays: 5,
        ripe: "✿",
    },
    Crop {
        cost: 6,
        grow_min: 13,
        grow_spread: 4,
        pays: 16,
        ripe: "★",
    },
];

#[derive(Clone, Copy, Default)]
struct Plot {
    crop: Option<usize>,
    age: u32,
    grow: u32,
}

pub struct Garden {
    plots: [Plot; W * H],
    coins: u32,
    clock: u32,
    sel: usize,
    rng: Rng,
}

impl Garden {
    pub const GOAL: u32 = 300;
    pub const SEASON: u32 = 105;
    const START: u32 = 6;

    pub fn new(seed: u64) -> Self {
        Garden {
            plots: [Plot::default(); W * H],
            coins: Self::START,
            clock: 0,
            sel: 0,
            rng: Rng::new(seed),
        }
    }

    pub fn coins(&self) -> u32 {
        self.coins
    }
    pub fn is_empty(&self, i: usize) -> bool {
        self.plots[i].crop.is_none()
    }
    pub fn is_ripe(&self, i: usize) -> bool {
        self.plots[i].crop.is_some() && self.plots[i].age >= self.plots[i].grow
    }
    pub fn can_afford(&self, crop: usize) -> bool {
        self.coins >= CROPS[crop].cost
    }
    fn broke(&self) -> bool {
        self.coins < CROPS[0].cost && self.plots.iter().all(|p| p.crop.is_none())
    }
}

impl Game for Garden {
    fn view(&self) -> View {
        let mut v = View::new(W, H + 1);
        for (i, p) in self.plots.iter().enumerate() {
            let (t, c) = match p.crop {
                None => ("", bg::PLAIN),
                Some(k) if p.age >= p.grow => {
                    let late = p.age + 3 >= p.grow + WITHER_AFTER;
                    (
                        CROPS[k].ripe,
                        if late {
                            bg::BAD
                        } else if k == 0 {
                            bg::GOOD
                        } else {
                            bg::ACCENT
                        },
                    )
                }
                Some(_) if p.age * 2 >= p.grow => ("♣", bg::ALT),
                Some(_) => ("·", bg::ALT),
            };
            v.set(i % W, i / W, t, c, false);
        }
        for (k, crop) in CROPS.iter().enumerate() {
            v.set(
                k,
                H,
                format!("{}{}", crop.ripe, crop.cost),
                bg::DIM,
                self.sel == k,
            );
        }
        v.info = format!(
            "{{coins}}: {}/{}  ·  {{days_left}}: {}  ·  ✿ {}→{}  ★ {}→{}  ·  {{h_garden}}",
            self.coins,
            Self::GOAL,
            Self::SEASON.saturating_sub(self.clock),
            CROPS[0].cost,
            CROPS[0].pays,
            CROPS[1].cost,
            CROPS[1].pays
        );
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if x >= W || y > H {
            return;
        }
        if y == H {
            if x < CROPS.len() {
                self.sel = x;
            }
            return;
        }
        if self.status() != Status::Playing {
            return;
        }
        let i = y * W + x;
        match self.plots[i].crop {
            None if self.can_afford(self.sel) => {
                let c = CROPS[self.sel];
                self.coins -= c.cost;
                let grow = c.grow_min + self.rng.below(c.grow_spread as usize) as u32;
                self.plots[i] = Plot {
                    crop: Some(self.sel),
                    age: 0,
                    grow,
                };
            }
            Some(k) if self.is_ripe(i) => {
                self.coins += CROPS[k].pays;
                self.plots[i] = Plot::default();
            }
            _ => {}
        }
    }

    fn key(&mut self, k: &str) {
        match k {
            "1" => self.sel = 0,
            "2" => self.sel = 1,
            _ => {}
        }
    }

    fn hint(&self) -> Option<(usize, usize)> {
        let ripe = (0..W * H).find(|&i| self.is_ripe(i));
        let empty = (0..W * H)
            .find(|&i| self.is_empty(i))
            .filter(|_| self.can_afford(self.sel));
        ripe.or(empty).map(|i| (i % W, i / W))
    }

    fn tick(&mut self) {
        if self.status() != Status::Playing {
            return;
        }
        self.clock += 1;
        for p in &mut self.plots {
            if p.crop.is_some() {
                p.age += 1;
                if p.age >= p.grow + WITHER_AFTER {
                    *p = Plot::default(); // ofilit: sămânța e pierdută
                }
            }
        }
    }

    fn tick_ms(&self) -> u32 {
        400
    }

    fn status(&self) -> Status {
        if self.coins >= Self::GOAL {
            Status::Won
        } else if self.clock >= Self::SEASON || self.broke() {
            Status::Lost
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Grădinar automat: culege tot ce e copt și seamănă cultura dată cât are bani.
    /// `per_tick` limitează câte straturi poate lucra într-un tact, ca un om.
    fn season(seed: u64, prefer_rich: bool, per_tick: usize) -> (Status, u32, u32) {
        let mut g = Garden::new(seed);
        while g.status() == Status::Playing {
            let mut actions = 0;
            for i in 0..W * H {
                if actions == per_tick {
                    break;
                }
                if g.is_ripe(i) {
                    g.click(i % W, i / W);
                    actions += 1;
                } else if g.is_empty(i) {
                    let want = if prefer_rich && g.can_afford(1) { 1 } else { 0 };
                    if g.can_afford(want) {
                        g.key(if want == 1 { "2" } else { "1" });
                        g.click(i % W, i / W);
                        actions += 1;
                    }
                }
            }
            g.tick();
        }
        (g.status(), g.coins(), g.clock)
    }

    #[test]
    fn planting_and_harvesting() {
        let mut g = Garden::new(1);
        g.click(0, 0);
        assert_eq!(g.coins(), Garden::START - CROPS[0].cost);
        g.click(0, 0); // încă necopt: nimic
        assert_eq!(g.coins(), Garden::START - CROPS[0].cost);
        while !g.is_ripe(0) {
            g.tick();
        }
        g.click(0, 0);
        assert_eq!(g.coins(), Garden::START - CROPS[0].cost + CROPS[0].pays);
        assert!(g.is_empty(0));
        g.click(1, H); // selectorul de jos
        g.click(1, 1);
        assert_eq!(g.plots[W + 1].crop, Some(1));
        g.coins = 0;
        g.click(2, 2); // fără bani nu se seamănă
        assert!(g.is_empty(2 * W + 2));
    }

    #[test]
    fn neglected_crops_wither_and_an_empty_purse_ends_the_season() {
        let mut g = Garden::new(2);
        for i in 0..3 {
            g.click(i, 0);
        }
        assert_eq!(g.coins(), 0);
        for _ in 0..40 {
            g.tick();
        }
        assert!((0..3).all(|i| g.is_empty(i)));
        assert_eq!(g.status(), Status::Lost);
        let end = g.view();
        g.tick();
        g.click(0, 0);
        assert_eq!(g.view(), end);
    }

    #[test]
    fn the_goal_rewards_choosing_the_better_crop() {
        let mut lines = Vec::new();
        for (name, rich, speed) in [
            ("doar ✿, 2 pe tact", false, 2),
            ("cu ★, 2 pe tact", true, 2),
            ("cu ★, 1 pe tact", true, 1),
        ] {
            let runs: Vec<(Status, u32, u32)> = (0..20).map(|s| season(s, rich, speed)).collect();
            let won = runs.iter().filter(|r| r.0 == Status::Won).count();
            let days: u32 = runs.iter().map(|r| r.2).sum::<u32>() / 20;
            lines.push(format!("{name}: {won}/20, zile în medie {days}"));
            if rich && speed == 2 {
                assert!(won > 0, "ținta trebuie să poată fi atinsă");
            }
        }
        println!("grădină — {}", lines.join(" | "));
        assert_eq!(Garden::new(5).view(), Garden::new(5).view());
    }
}
