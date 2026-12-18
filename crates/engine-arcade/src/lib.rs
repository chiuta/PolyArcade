//! F8 Arcade: șarpele. Primul joc în timp real: avansează la fiecare `tick`.
use polyarcade_core::{bg, Game, Rng, Status, View};
use std::collections::VecDeque;

const W: i32 = 12;
const H: i32 = 12;

pub struct Snake {
    body: VecDeque<(i32, i32)>, // capul e primul
    dir: (i32, i32),
    turn: Option<(i32, i32)>,
    food: (i32, i32),
    rng: Rng,
    dead: bool,
    /// Dificultatea din sămânță: la fiecare trei niveluri apare o piatră, iar pasul se scurtează.
    level: u8,
    stones: Vec<(i32, i32)>,
}

impl Snake {
    /// Lungimea la care partida e câștigată.
    pub const GOAL: usize = 30;

    pub fn new(seed: u64) -> Self {
        let body: VecDeque<(i32, i32)> = [(5, 6), (4, 6), (3, 6)].into_iter().collect();
        let level = polyarcade_core::level::of(seed);
        let mut g = Snake {
            body,
            dir: (1, 0),
            turn: None,
            food: (0, 0),
            rng: Rng::new(seed),
            dead: false,
            level,
            stones: Vec::new(),
        };
        // Pietrele nu stau pe rândul de start, ca primele mutări să fie mereu libere.
        for _ in 0..level / 3 {
            let free: Vec<(i32, i32)> = (0..W * H)
                .map(|i| (i % W, i / W))
                .filter(|p| p.1 != 6 && !g.stones.contains(p))
                .collect();
            let p = free[g.rng.below(free.len())];
            g.stones.push(p);
        }
        g.place_food();
        g
    }

    fn place_food(&mut self) {
        let free: Vec<(i32, i32)> = (0..W * H)
            .map(|i| (i % W, i / W))
            .filter(|p| !self.body.contains(p) && !self.stones.contains(p))
            .collect();
        if !free.is_empty() {
            self.food = free[self.rng.below(free.len())];
        }
    }

    fn steer(&mut self, d: (i32, i32)) {
        // Întoarcerea pe loc nu e permisă.
        if d != (-self.dir.0, -self.dir.1) {
            self.turn = Some(d);
        }
    }

    pub fn len(&self) -> usize {
        self.body.len()
    }
    pub fn is_empty(&self) -> bool {
        self.body.is_empty()
    }
    pub fn head(&self) -> (i32, i32) {
        self.body[0]
    }
    pub fn food(&self) -> (i32, i32) {
        self.food
    }
}

impl Game for Snake {
    fn view(&self) -> View {
        let mut v = View::new(W as usize, H as usize);
        for y in 0..H {
            for x in 0..W {
                v.set(x as usize, y as usize, "", bg::DIM, false);
            }
        }
        for &(x, y) in &self.stones {
            v.set(x as usize, y as usize, "▲", bg::BAD, false);
        }
        v.set(
            self.food.0 as usize,
            self.food.1 as usize,
            "◆",
            bg::ACCENT,
            false,
        );
        for (k, &(x, y)) in self.body.iter().enumerate() {
            let (t, c) = if k == 0 {
                ("●", if self.dead { bg::BAD } else { bg::GOOD })
            } else {
                ("", bg::ALT)
            };
            v.set(x as usize, y as usize, t, c, false);
        }
        v.info = format!(
            "{{length}}: {}/{}  ·  {{h_snake}}",
            self.body.len(),
            Self::GOAL
        );
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        let (hx, hy) = self.head();
        let (dx, dy) = (
            (x.min(1 << 20) as i32).saturating_sub(hx),
            (y.min(1 << 20) as i32).saturating_sub(hy),
        );
        if dx == 0 && dy == 0 {
            return;
        }
        // Pe axa mișcării nu poți decât continua, deci clicul alege axa cealaltă când se poate.
        let horizontal = if self.dir.0 != 0 { dy == 0 } else { dx != 0 };
        self.steer(if horizontal {
            (dx.signum(), 0)
        } else {
            (0, dy.signum())
        });
    }

    fn key(&mut self, k: &str) {
        match k {
            "left" | "a" => self.steer((-1, 0)),
            "right" | "d" => self.steer((1, 0)),
            "up" | "w" => self.steer((0, -1)),
            "down" | "s" => self.steer((0, 1)),
            _ => {}
        }
    }

    fn tick(&mut self) {
        if self.status() != Status::Playing {
            return;
        }
        if let Some(d) = self.turn.take() {
            self.dir = d;
        }
        let (hx, hy) = self.head();
        let next = (hx + self.dir.0, hy + self.dir.1);
        let grows = next == self.food;
        if !grows {
            self.body.pop_back(); // coada se mută înainte de verificare: capul îi poate lua locul
        }
        if !(0..W).contains(&next.0)
            || !(0..H).contains(&next.1)
            || self.body.contains(&next)
            || self.stones.contains(&next)
        {
            self.dead = true;
            return;
        }
        self.body.push_front(next);
        if grows {
            self.place_food();
        }
    }

    fn hint(&self) -> Option<(usize, usize)> {
        // Pătratul vecin liber cel mai apropiat de hrană, fără întoarcere pe loc.
        let (hx, hy) = self.head();
        let tail = *self.body.back()?;
        let mut options = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        options.sort_by_key(|d| (hx + d.0 - self.food.0).abs() + (hy + d.1 - self.food.1).abs());
        options
            .into_iter()
            .filter(|&d| d != (-self.dir.0, -self.dir.1))
            .map(|d| (hx + d.0, hy + d.1))
            .find(|&p| {
                (0..W).contains(&p.0)
                    && (0..H).contains(&p.1)
                    && (!self.body.contains(&p) || p == tail)
                    && !self.stones.contains(&p)
            })
            .map(|p| (p.0 as usize, p.1 as usize))
    }

    fn tick_ms(&self) -> u32 {
        170u32.saturating_sub(u32::from(self.level) * 6).max(80)
    }

    fn status(&self) -> Status {
        if self.dead {
            Status::Lost
        } else if self.body.len() >= Self::GOAL {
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
    fn runs_straight_into_the_wall() {
        let mut g = Snake::new(1);
        g.food = (0, 0); // în afara drumului
        for _ in 0..6 {
            g.tick();
            assert_eq!(g.status(), Status::Playing);
        }
        assert_eq!(g.head(), (11, 6));
        g.tick();
        assert_eq!(g.status(), Status::Lost);
        let end = g.view();
        g.tick();
        assert_eq!(g.view(), end);
    }

    #[test]
    fn eating_grows_and_food_never_lands_on_the_body() {
        let mut g = Snake::new(2);
        g.food = (6, 6);
        g.tick();
        assert_eq!((g.len(), g.head()), (4, (6, 6)));
        assert!(!g.body.contains(&g.food));
        g.tick();
        assert_eq!(g.len(), 4);
    }

    #[test]
    fn cannot_reverse_but_can_turn() {
        let mut g = Snake::new(3);
        g.food = (0, 0);
        g.key("left");
        g.tick();
        assert_eq!(g.head(), (6, 6));
        g.key("up");
        g.tick();
        assert_eq!(g.head(), (6, 5));
        g.click(0, 5); // clic la stânga capului, în timp ce urcă
        g.tick();
        assert_eq!(g.head(), (5, 5));
    }

    /// Un pilot simplu: merge spre hrană, evitând pătratele ocupate.
    fn autopilot(g: &mut Snake) {
        let (hx, hy) = g.head();
        let (fx, fy) = g.food();
        let mut options = [(1, 0), (-1, 0), (0, 1), (0, -1)];
        options.sort_by_key(|d| (hx + d.0 - fx).abs() + (hy + d.1 - fy).abs());
        for d in options {
            let p = (hx + d.0, hy + d.1);
            let tail = *g.body.back().unwrap();
            let blocked = !(0..W).contains(&p.0)
                || !(0..H).contains(&p.1)
                || (g.body.contains(&p) && p != tail);
            if !blocked && d != (-g.dir.0, -g.dir.1) {
                g.steer(d);
                return;
            }
        }
    }

    #[test]
    fn the_goal_is_reachable_and_runs_are_deterministic() {
        let mut won = 0;
        for seed in 0..20 {
            let mut g = Snake::new(seed);
            let mut ticks = 0;
            while g.status() == Status::Playing && ticks < 5000 {
                autopilot(&mut g);
                g.tick();
                ticks += 1;
            }
            assert_ne!(g.status(), Status::Playing, "seed {seed}");
            won += (g.status() == Status::Won) as u32;
        }
        println!("șarpe, pilot simplu: {won}/20 câștigate");
        assert!(won > 0);
        let (mut a, mut b) = (Snake::new(5), Snake::new(5));
        for _ in 0..4 {
            a.tick();
            b.tick();
        }
        assert_eq!(a.view(), b.view());
    }

    #[test]
    fn level_zero_is_the_old_game_and_higher_levels_add_stones_and_speed() {
        use polyarcade_core::level;
        let old = Snake::new(9);
        assert!(old.stones.is_empty());
        assert_eq!(old.tick_ms(), 170);
        assert_eq!(old.view(), Snake::new(level::with(9, 0)).view());
        for l in [3u8, 6, 9, 12, 15] {
            let g = Snake::new(level::with(9, l));
            assert_eq!(g.stones.len(), usize::from(l / 3));
            assert!(g.tick_ms() < 170 && g.tick_ms() >= 80);
            assert!(g
                .stones
                .iter()
                .all(|p| p.1 != 6 && *p != g.food && !g.body.contains(p)));
        }
        // o piatră ucide
        let mut g = Snake::new(level::with(9, 3));
        g.stones = vec![(6, 6)];
        g.food = (0, 0);
        g.tick();
        g.tick();
        g.tick();
        assert_eq!(g.status(), Status::Lost);
    }
}
