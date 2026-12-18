//! F10 Tir: paznicul stelar, un shooter vertical pe grilă.
//!
//! Nava stă pe rândul de jos și trage singură. Intrușii coboară din ce în ce
//! mai des; fiecare intrus ajuns jos costă o viață.
use polyarcade_core::{bg, Game, Rng, Status, View};

const W: i32 = 9;
const H: i32 = 12;
const LIVES: u32 = 3;
const FIRE_EVERY: u32 = 3;
const DESCEND_EVERY: u32 = 3;

pub struct StarWarden {
    x: i32,
    target: i32,
    shots: Vec<(i32, i32)>,
    foes: Vec<(i32, i32)>,
    clock: u32,
    kills: u32,
    lives: u32,
    rng: Rng,
}

impl StarWarden {
    /// Intruși de doborât pentru victorie.
    pub const GOAL: u32 = 40;

    pub fn new(seed: u64) -> Self {
        StarWarden {
            x: W / 2,
            target: W / 2,
            shots: Vec::new(),
            foes: Vec::new(),
            clock: 0,
            kills: 0,
            lives: LIVES,
            rng: Rng::new(seed),
        }
    }

    fn spawn_every(&self) -> u32 {
        (5 - self.kills / 8).max(3)
    }

    fn collide(&mut self) {
        let mut hit = Vec::new();
        self.foes
            .retain(|f| match self.shots.iter().position(|s| s == f) {
                Some(k) if !hit.contains(&k) => {
                    hit.push(k);
                    false
                }
                _ => true,
            });
        self.kills += hit.len() as u32;
        let mut k = 0;
        self.shots.retain(|_| {
            k += 1;
            !hit.contains(&(k - 1))
        });
    }

    pub fn ship(&self) -> i32 {
        self.x
    }
    pub fn kills(&self) -> u32 {
        self.kills
    }
    pub fn lives(&self) -> u32 {
        self.lives
    }
    /// Intrusul cel mai aproape de bază (cel mai de jos).
    pub fn lowest_foe(&self) -> Option<(i32, i32)> {
        self.foes.iter().copied().max_by_key(|f| f.1)
    }
}

impl Game for StarWarden {
    fn view(&self) -> View {
        let mut v = View::new(W as usize, H as usize);
        for x in 0..W {
            v.set(x as usize, (H - 1) as usize, "", bg::DIM, false);
        }
        for &(x, y) in &self.shots {
            v.set(x as usize, y as usize, "│", bg::EMPTY, false);
        }
        for &(x, y) in &self.foes {
            v.set(x as usize, y as usize, "▼", bg::BAD, false);
        }
        v.set(self.x as usize, (H - 1) as usize, "▲", bg::GOOD, false);
        v.lift(self.x as usize, (H - 1) as usize, 2);
        v.info = format!(
            "{{downed}}: {}/{}  ·  {{lives}}: {}  ·  {{h_lane}}",
            self.kills,
            Self::GOAL,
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
        self.clock += 1;
        self.x += (self.target - self.x).signum();
        // Proiectilele urcă; apoi intrușii coboară. Ciocnirile se verifică după fiecare mișcare,
        // ca un proiectil și un intrus să nu treacă unul prin altul.
        for s in &mut self.shots {
            s.1 -= 1;
        }
        self.shots.retain(|s| s.1 >= 0);
        self.collide();
        if self.clock.is_multiple_of(DESCEND_EVERY) {
            for f in &mut self.foes {
                f.1 += 1;
            }
            self.collide();
            let landed = self.foes.iter().filter(|f| f.1 >= H - 1).count() as u32;
            self.foes.retain(|f| f.1 < H - 1);
            self.lives = self.lives.saturating_sub(landed);
        }
        if self.clock.is_multiple_of(FIRE_EVERY) {
            self.shots.push((self.x, H - 2));
            self.collide();
        }
        if self.clock.is_multiple_of(self.spawn_every()) {
            let x = self.rng.below(W as usize) as i32;
            if !self.foes.contains(&(x, 0)) {
                self.foes.push((x, 0));
            }
        }
    }

    fn hint(&self) -> Option<(usize, usize)> {
        self.lowest_foe()
            .map(|(x, _)| (x as usize, (H - 1) as usize)) // sub intrusul cel mai de jos
    }

    fn tick_ms(&self) -> u32 {
        130
    }

    fn status(&self) -> Status {
        if self.lives == 0 {
            Status::Lost
        } else if self.kills >= Self::GOAL {
            Status::Won
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quiet(seed: u64) -> StarWarden {
        StarWarden::new(seed)
    }

    #[test]
    fn a_shot_meets_a_foe_even_when_both_move() {
        // Proiectil la y=6, intrus la y=4, pe un tact în care coboară și intrusul.
        let mut g = quiet(1);
        g.clock = DESCEND_EVERY - 1;
        g.shots = vec![(2, 6)];
        g.foes = vec![(2, 4)];
        g.tick();
        assert_eq!(g.kills(), 1);
        assert!(g.foes.is_empty());
        // Proiectil chiar sub intrus.
        let mut g = quiet(1);
        g.clock = 100 * DESCEND_EVERY; // tactul următor nu e de coborâre
        g.shots = vec![(5, 5)];
        g.foes = vec![(5, 4)];
        g.tick();
        assert_eq!(g.kills(), 1);
    }

    #[test]
    fn one_shot_takes_one_foe() {
        let mut g = quiet(1);
        g.shots = vec![(3, 3), (3, 3)];
        g.foes = vec![(3, 3)];
        g.collide();
        assert_eq!((g.kills(), g.shots.len(), g.foes.len()), (1, 1, 0));
    }

    #[test]
    fn ship_moves_one_column_per_tick_and_stays_on_the_board() {
        let mut g = quiet(2);
        g.click(0, 0);
        for _ in 0..3 {
            g.tick();
        }
        assert_eq!(g.ship(), W / 2 - 3);
        for _ in 0..20 {
            g.key("left");
            g.tick();
        }
        assert_eq!(g.ship(), 0);
        g.click(99, 0);
        assert_eq!(g.target, 0);
    }

    fn run(seed: u64, pilot: bool) -> Status {
        let mut g = StarWarden::new(seed);
        let mut ticks = 0;
        while g.status() == Status::Playing {
            if pilot {
                if let Some((x, _)) = g.lowest_foe() {
                    g.click(x as usize, 0);
                }
            }
            g.tick();
            ticks += 1;
            assert!(ticks < 20000, "seed {seed}");
        }
        let (end, k) = (g.view(), g.kills());
        g.tick();
        assert_eq!((g.view(), g.kills()), (end, k));
        g.status()
    }

    #[test]
    fn standing_still_loses_and_chasing_can_win() {
        let idle = (0..20).filter(|&s| run(s, false) == Status::Won).count();
        let chase = (0..40).filter(|&s| run(s, true) == Status::Won).count();
        println!("paznic: nemișcat {idle}/20 câștigate, urmărind intrusul de jos {chase}/40");
        assert_eq!(idle, 0);
        assert!(chase > 0);
        assert_eq!(StarWarden::new(6).view(), StarWarden::new(6).view());
    }
}
