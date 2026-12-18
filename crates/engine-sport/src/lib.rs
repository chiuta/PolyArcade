//! F15 Sport: lovituri de departajare.
//!
//! Poarta are 5×3 zone. Tragi alegând o zonă, apoi aperi alegând unde plonjezi.
//! Portarul acoperă zona aleasă și vecinele ei pe orizontală și pe verticală.
//! Colțurile de sus sunt cel mai greu de apărat, dar mingea poate trece peste
//! bară. Adversarul are obiceiuri: portarul lui tinde să plonjeze unde ai tras
//! ultima dată, iar trăgătorul lui ocolește partea unde ai plonjat.
use polyarcade_core::{bg, Game, Rng, Status, View};

const GW: usize = 5;
const GH: usize = 3;
const ROUNDS: u32 = 5;
type Zone = (usize, usize);

/// Portarul din `keeper` oprește mingea trasă în `shot`.
pub fn covers(keeper: Zone, shot: Zone) -> bool {
    (keeper.1 == shot.1 && keeper.0.abs_diff(shot.0) <= 1)
        || (keeper.0 == shot.0 && keeper.1.abs_diff(shot.1) <= 1)
}

fn top_corner(z: Zone) -> bool {
    z.1 == 0 && (z.0 == 0 || z.0 == GW - 1)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Outcome {
    Goal,
    Saved,
    Over,
}

#[derive(Clone, Copy)]
struct Kick {
    shot: Zone,
    keeper: Zone,
    outcome: Outcome,
    mine: bool,
}

pub struct Shootout {
    rng: Rng,
    goals: [u32; 2], // [eu, adversarul]
    kicks: [u32; 2],
    last: Option<Kick>,
    my_last_shot: Option<Zone>,
    my_last_dive: Option<Zone>,
}

impl Shootout {
    pub fn new(seed: u64) -> Self {
        Shootout {
            rng: Rng::new(seed),
            goals: [0; 2],
            kicks: [0; 2],
            last: None,
            my_last_shot: None,
            my_last_dive: None,
        }
    }

    /// Eu trag când am executat tot atâtea lovituri cât adversarul.
    pub fn my_turn_to_shoot(&self) -> bool {
        self.kicks[0] == self.kicks[1]
    }
    pub fn score(&self) -> (u32, u32) {
        (self.goals[0], self.goals[1])
    }
    pub fn last_outcome(&self) -> Option<Outcome> {
        self.last.map(|k| k.outcome)
    }

    /// Portarul advers preferă lateralele joase, unde se trage cel mai des.
    fn keeper_zone(&mut self) -> Zone {
        const X: [usize; 7] = [0, 1, 1, 2, 3, 3, 4];
        const Y: [usize; 3] = [1, 2, 2];
        (X[self.rng.below(X.len())], Y[self.rng.below(Y.len())])
    }

    /// Trăgătorul advers caută colțurile.
    fn shooter_zone(&mut self) -> Zone {
        const X: [usize; 7] = [0, 0, 1, 2, 3, 4, 4];
        const Y: [usize; 4] = [0, 1, 2, 2];
        (X[self.rng.below(X.len())], Y[self.rng.below(Y.len())])
    }

    fn resolve(&mut self, shot: Zone, keeper: Zone, mine: bool) {
        let outcome = if top_corner(shot) && self.rng.below(4) == 0 {
            Outcome::Over
        } else if covers(keeper, shot) {
            Outcome::Saved
        } else {
            Outcome::Goal
        };
        let side = if mine { 0 } else { 1 };
        self.kicks[side] += 1;
        self.goals[side] += (outcome == Outcome::Goal) as u32;
        self.last = Some(Kick {
            shot,
            keeper,
            outcome,
            mine,
        });
    }

    fn over(&self) -> bool {
        let level = self.kicks[0] == self.kicks[1];
        if level && self.kicks[0] >= ROUNDS {
            return self.goals[0] != self.goals[1];
        }
        // Înainte de cele cinci serii: s-a terminat dacă cel din urmă nu mai poate egala.
        if self.kicks[0] <= ROUNDS && self.kicks[1] <= ROUNDS {
            let left = [ROUNDS - self.kicks[0], ROUNDS - self.kicks[1]];
            return self.goals[0] > self.goals[1] + left[1]
                || self.goals[1] > self.goals[0] + left[0];
        }
        false
    }
}

impl Game for Shootout {
    fn view(&self) -> View {
        let mut v = View::new(GW, GH);
        for i in 0..GW * GH {
            v.set(i % GW, i / GW, "", bg::PLAIN, false);
        }
        let mut told = String::new();
        if let Some(k) = self.last {
            for i in 0..GW * GH {
                let z = (i % GW, i / GW);
                if covers(k.keeper, z) {
                    v.set(
                        z.0,
                        z.1,
                        if z == k.keeper { "✋" } else { "" },
                        bg::DIM,
                        false,
                    );
                }
            }
            let good_for_me = (k.outcome == Outcome::Goal) == k.mine;
            if k.outcome != Outcome::Over {
                v.set(
                    k.shot.0,
                    k.shot.1,
                    "●",
                    if good_for_me { bg::GOOD } else { bg::BAD },
                    true,
                );
            }
            told = match (k.mine, k.outcome) {
                (true, Outcome::Goal) => "{t_goal}",
                (true, Outcome::Saved) => "{t_saved}",
                (true, Outcome::Over) => "{t_over}",
                (false, Outcome::Goal) => "{t_conceded}",
                (false, Outcome::Saved) => "{t_you_saved}",
                (false, Outcome::Over) => "{t_they_over}",
            }
            .to_string();
        }
        let next = if self.over() {
            "{finished}"
        } else if self.my_turn_to_shoot() {
            "{n_shoot}"
        } else {
            "{n_keep}"
        };
        v.info = format!(
            "{{you}} {} – {} {{opponent}}  ·  {{kicks}}: {}/{}  ·  {told} {next}",
            self.goals[0], self.goals[1], self.kicks[0], self.kicks[1]
        );
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if x >= GW || y >= GH || self.over() {
            return;
        }
        let me = (x, y);
        if self.my_turn_to_shoot() {
            // Portarul advers: de două ori din cinci plonjează unde am tras ultima dată.
            let keeper = match self.my_last_shot {
                Some(z) if self.rng.below(5) < 2 => z,
                _ => self.keeper_zone(),
            };
            self.my_last_shot = Some(me);
            self.resolve(me, keeper, true);
        } else {
            // Trăgătorul advers: de două ori din cinci trage pe partea opusă ultimului meu plonjon.
            let mut shot = self.shooter_zone();
            if let Some(d) = self.my_last_dive {
                if self.rng.below(5) < 2 {
                    let far = if d.0 < GW / 2 {
                        GW - 1 - self.rng.below(2)
                    } else {
                        self.rng.below(2)
                    };
                    shot = (far, shot.1);
                }
            }
            self.my_last_dive = Some(me);
            self.resolve(shot, me, false);
        }
    }

    fn key(&mut self, _k: &str) {}

    fn status(&self) -> Status {
        if !self.over() {
            Status::Playing
        } else if self.goals[0] > self.goals[1] {
            Status::Won
        } else {
            Status::Lost
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeper_reach_is_a_plus_shape() {
        assert!(covers((2, 1), (2, 1)) && covers((2, 1), (1, 1)) && covers((2, 1), (3, 1)));
        assert!(covers((2, 1), (2, 0)) && covers((2, 1), (2, 2)));
        assert!(!covers((2, 1), (1, 0)) && !covers((2, 1), (4, 1)) && !covers((2, 0), (2, 2)));
        // Din centru se apără 5 zone din 15; dintr-un colț, doar 3.
        let reach = |k: Zone| {
            (0..GW * GH)
                .filter(|&i| covers(k, (i % GW, i / GW)))
                .count()
        };
        assert_eq!((reach((2, 1)), reach((0, 0))), (5, 3));
    }

    /// `style` alege zona: primește starea jocului și numărul loviturii.
    fn play(seed: u64, style: fn(&Shootout, u32) -> Zone) -> (Status, u32) {
        let mut g = Shootout::new(seed);
        let mut n = 0;
        while g.status() == Status::Playing {
            let turn = g.my_turn_to_shoot();
            let (x, y) = style(&g, n);
            g.click(x, y);
            assert_ne!(g.my_turn_to_shoot(), turn, "rolurile alternează");
            n += 1;
            assert!(n < 400, "seed {seed}");
        }
        let (me, ai) = g.score();
        assert_ne!(me, ai);
        assert_eq!(g.status() == Status::Won, me > ai);
        let end = g.view();
        g.click(0, 0);
        assert_eq!(g.view(), end);
        (g.status(), n)
    }

    #[test]
    fn habits_can_be_read_and_matches_always_end() {
        // Încăpățânat: trage mereu în același loc și plonjează mereu în centru.
        let stubborn: fn(&Shootout, u32) -> Zone =
            |g, _| if g.my_turn_to_shoot() { (1, 2) } else { (2, 1) };
        // Atent: schimbă partea la fiecare lovitură și plonjează alternativ stânga–dreapta,
        // așteptând mingea pe partea opusă plonjonului dinainte.
        let reader: fn(&Shootout, u32) -> Zone = |g, n| {
            let flip = (n / 2) % 2 == 0;
            if g.my_turn_to_shoot() {
                if flip {
                    (0, 2)
                } else {
                    (4, 2)
                }
            } else if flip {
                (1, 1)
            } else {
                (3, 1)
            }
        };
        let wins = |style| {
            (0..200)
                .filter(|&s| play(s, style).0 == Status::Won)
                .count()
        };
        let (a, b) = (wins(stubborn), wins(reader));
        println!("departajare: încăpățânat {a}/200 câștigate, atent {b}/200");
        assert!(
            b > a,
            "cine citește obiceiurile adversarului trebuie să câștige mai des"
        );
    }

    #[test]
    fn shootout_stops_as_soon_as_it_is_decided() {
        let mut g = Shootout::new(1);
        g.goals = [3, 0];
        g.kicks = [3, 3];
        assert!(g.over()); // adversarul mai are două lovituri și trei goluri de recuperat
        g.goals = [2, 0];
        assert!(!g.over());
        g.goals = [4, 4];
        g.kicks = [5, 5];
        assert!(!g.over()); // egal după cinci serii: moarte subită
        g.kicks = [6, 5];
        g.goals = [5, 4];
        assert!(!g.over()); // adversarul are dreptul la replică
        g.kicks = [6, 6];
        assert!(g.over());
        assert_eq!(Shootout::new(3).view(), Shootout::new(3).view());
    }
}
