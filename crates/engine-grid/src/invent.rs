//! Jocul care se inventează singur: regulile nu sunt scrise de nimeni, ci alese dintr-o mână de piese
//! (mărimea grilei, numărul de culori, cât de mare trebuie să fie un grup, gravitația, reumplerea, ținta)
//! și păstrate doar dacă jocul rezultat se poate câștiga, dar nu la întâmplare.
//!
//! Sita: un automat lacom (ia mereu grupul cel mai mare) și șase automate care apasă la întâmplare joacă
//! fiecare variantă până la capăt. Varianta rămâne doar dacă lacomul face vizibil mai bine decât toate
//! cele șase, iar ținta se pune la mijloc între ei. Deci cine urmează indiciul câștigă, iar cine apasă
//! fără să se gândească, de regulă, pierde.
use polyarcade_core::{bg, Game, Rng, Status, View};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Gravity {
    Down,
    Up,
    Left,
    None,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Goal {
    /// Cel puțin atâtea puncte.
    Score(u32),
    /// Cel mult atâtea celule rămase pe tablă.
    Clear(usize),
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Rules {
    pub n: usize,
    pub colors: usize,
    /// Un grup se poate lua doar dacă are cel puțin atâtea celule.
    pub group: usize,
    pub gravity: Gravity,
    pub refill: bool,
    pub moves: u32,
    pub goal: Goal,
}

#[derive(Clone)]
pub struct Invented {
    rules: Rules,
    cells: Vec<u8>,
    rng: Rng,
    score: u32,
    left: u32,
    /// A câta încercare a generatorului a trecut de sită (0 = prima).
    pub attempt: u32,
}

impl Invented {
    pub fn new(seed: u64) -> Self {
        let mut fallback = None;
        for attempt in 0..40u32 {
            let mut rng = Rng::new(seed ^ 0x696e_7665_6e74 ^ ((attempt as u64) << 44));
            let gravity = [Gravity::Down, Gravity::Up, Gravity::Left, Gravity::None][rng.below(4)];
            let n = 5 + rng.below(3);
            let refill = gravity != Gravity::None && rng.below(2) == 0;
            let mut rules = Rules {
                n,
                colors: 3 + rng.below(2),
                group: 2 + rng.below(2),
                gravity,
                refill,
                moves: if refill {
                    8 + rng.below(8) as u32
                } else {
                    (n * n / 3) as u32
                },
                goal: Goal::Score(u32::MAX), // deocamdată fără țintă: automatele joacă până la capăt
            };
            let cells = (0..n * n)
                .map(|_| 1 + rng.below(rules.colors) as u8)
                .collect();
            let wants_score = refill || rng.below(2) == 0;
            let mut game = Invented {
                rules,
                cells,
                rng,
                score: 0,
                left: rules.moves,
                attempt,
            };
            let greedy = game.clone().play_out(None);
            let random: Vec<(u32, usize)> = (0..6)
                .map(|k| {
                    game.clone()
                        .play_out(Some(Rng::new(seed ^ ((k + 1) * 0x9e37_79b9))))
                })
                .collect();
            let goal = if wants_score {
                let best = random.iter().map(|r| r.0).max().unwrap_or(0);
                (greedy.0 * 4 > best * 5).then(|| Goal::Score((greedy.0 + best).div_ceil(2)))
            } else {
                let best = random.iter().map(|r| r.1).min().unwrap_or(0);
                (greedy.1 + 2 <= best).then(|| Goal::Clear((greedy.1 + best) / 2))
            };
            match goal {
                Some(goal) => {
                    rules.goal = goal;
                    game.rules = rules;
                    return game;
                }
                None => {
                    // De rezervă: măcar câștigabil, cu ținta exact cât face automatul lacom.
                    game.rules.goal = Goal::Score(greedy.0.max(1));
                    fallback.get_or_insert(game);
                }
            }
        }
        fallback.expect("au existat încercări")
    }

    pub fn rules(&self) -> Rules {
        self.rules
    }

    fn group_at(&self, i: usize) -> Vec<usize> {
        let (n, color) = (self.rules.n, self.cells[i]);
        if color == 0 {
            return Vec::new();
        }
        let (mut seen, mut stack, mut out) = (vec![false; n * n], vec![i], Vec::new());
        seen[i] = true;
        while let Some(c) = stack.pop() {
            out.push(c);
            let (x, y) = (c % n, c / n);
            let mut visit = |j: usize| {
                if !seen[j] && self.cells[j] == color {
                    seen[j] = true;
                    stack.push(j);
                }
            };
            if x > 0 {
                visit(c - 1)
            }
            if x + 1 < n {
                visit(c + 1)
            }
            if y > 0 {
                visit(c - n)
            }
            if y + 1 < n {
                visit(c + n)
            }
        }
        out
    }

    /// Grupurile care se pot lua acum, fiecare o singură dată, cu celula cea mai mică în față.
    fn groups(&self) -> Vec<Vec<usize>> {
        let n = self.rules.n;
        let mut seen = vec![false; n * n];
        let mut out = Vec::new();
        for i in 0..n * n {
            if !seen[i] && self.cells[i] != 0 {
                let mut g = self.group_at(i);
                g.iter().for_each(|&c| seen[c] = true);
                if g.len() >= self.rules.group {
                    g.sort_unstable();
                    out.push(g);
                }
            }
        }
        out
    }

    fn take(&mut self, i: usize) -> bool {
        let g = self.group_at(i);
        if g.len() < self.rules.group || self.left == 0 {
            return false;
        }
        g.iter().for_each(|&c| self.cells[c] = 0);
        self.score += (g.len() * g.len()) as u32;
        self.left -= 1;
        let n = self.rules.n;
        // Gravitația strânge fiecare coloană (sau rând) spre o margine, păstrând ordinea.
        for line in 0..n {
            let at = |k: usize| match self.rules.gravity {
                Gravity::Down => (n - 1 - k) * n + line,
                Gravity::Up => k * n + line,
                Gravity::Left => line * n + k,
                Gravity::None => usize::MAX,
            };
            if self.rules.gravity == Gravity::None {
                break;
            }
            let kept: Vec<u8> = (0..n)
                .map(|k| self.cells[at(k)])
                .filter(|&c| c != 0)
                .collect();
            for k in 0..n {
                self.cells[at(k)] = kept.get(k).copied().unwrap_or(0);
            }
        }
        if self.rules.refill {
            for c in self.cells.iter_mut().filter(|c| **c == 0) {
                *c = 1 + self.rng.below(self.rules.colors) as u8;
            }
        }
        true
    }

    fn remaining(&self) -> usize {
        self.cells.iter().filter(|&&c| c != 0).count()
    }

    /// Joacă până la capăt: lacom (fără generator) sau la întâmplare. Întoarce (puncte, celule rămase).
    fn play_out(mut self, mut random: Option<Rng>) -> (u32, usize) {
        loop {
            let groups = self.groups();
            if groups.is_empty() || self.left == 0 {
                return (self.score, self.remaining());
            }
            let pick = match random.as_mut() {
                Some(r) => r.below(groups.len()),
                None => Self::largest(&groups),
            };
            self.take(groups[pick][0]);
        }
    }

    fn largest(groups: &[Vec<usize>]) -> usize {
        (0..groups.len())
            .max_by_key(|&k| (groups[k].len(), std::cmp::Reverse(k)))
            .unwrap_or(0)
    }
}

impl Game for Invented {
    fn view(&self) -> View {
        let n = self.rules.n;
        let mut v = View::new(n, n);
        const LOOK: [(&str, u8); 5] = [
            ("", bg::EMPTY),
            ("●", bg::PLAIN),
            ("■", bg::ALT),
            ("▲", bg::ACCENT),
            ("◆", bg::GOOD),
        ];
        for i in 0..n * n {
            let (t, c) = LOOK[self.cells[i] as usize];
            v.set(i % n, i / n, t, c, false);
        }
        let goal = match self.rules.goal {
            Goal::Score(t) => format!("{{score}}: {}/{t}", self.score),
            Goal::Clear(l) => format!("{{inv_left}}: {} → {l}", self.remaining()),
        };
        let arrow = match self.rules.gravity {
            Gravity::Down => "↓",
            Gravity::Up => "↑",
            Gravity::Left => "←",
            Gravity::None => "·",
        };
        v.info = format!(
            "{{moves_left}}: {}  ·  {goal}  ·  {{h_inv}} {} {arrow}{}",
            self.left,
            self.rules.group,
            if self.rules.refill { " ↻" } else { "" }
        );
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if self.status() == Status::Playing && x < self.rules.n && y < self.rules.n {
            self.take(y * self.rules.n + x);
        }
    }
    fn key(&mut self, _k: &str) {}
    fn hint(&self) -> Option<(usize, usize)> {
        let groups = self.groups();
        (self.status() == Status::Playing && !groups.is_empty()).then(|| {
            let c = groups[Self::largest(&groups)][0];
            (c % self.rules.n, c / self.rules.n)
        })
    }
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        let groups = self.groups();
        let cells = if groups.is_empty() {
            Vec::new()
        } else {
            groups[Self::largest(&groups)]
                .iter()
                .map(|&c| (c % self.rules.n, c / self.rules.n))
                .collect()
        };
        Some((format!("{{w_inv}} {}", self.attempt + 1), cells))
    }
    fn status(&self) -> Status {
        let met = match self.rules.goal {
            Goal::Score(t) => self.score >= t,
            Goal::Clear(l) => self.remaining() <= l,
        };
        if met {
            Status::Won
        } else if self.left == 0 || self.groups().is_empty() {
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
    fn invented_games_are_winnable_by_the_hint_and_not_by_chance() {
        let (mut random_wins, mut random_games, mut sieved) = (0, 0, 0);
        let mut shapes = std::collections::HashSet::new();
        for seed in 0..60u64 {
            let fresh = Invented::new(seed);
            let r = fresh.rules();
            shapes.insert((
                r.n,
                r.colors,
                r.group,
                r.gravity as u8,
                r.refill,
                matches!(r.goal, Goal::Score(_)),
            ));
            let mut g = fresh.clone();
            let mut steps = 0;
            while g.status() == Status::Playing {
                let (x, y) = g.hint().expect("în joc există mereu un grup de luat");
                g.click(x, y);
                steps += 1;
            }
            assert_eq!(g.status(), Status::Won, "sămânța {seed}: {r:?}");
            assert!(steps <= r.moves);
            // Jucători la întâmplare, alții decât cei folosiți la sită.
            let passed = !matches!(r.goal, Goal::Score(t) if t == u32::MAX) && fresh.attempt < 40;
            sieved += passed as u32;
            for k in 0..5u64 {
                let (mut g, mut rng) = (fresh.clone(), Rng::new(seed * 131 + k + 7_000));
                while g.status() == Status::Playing {
                    let groups = g.groups();
                    let c = groups[rng.below(groups.len())][0];
                    g.click(c % r.n, c / r.n);
                }
                random_games += 1;
                random_wins += (g.status() == Status::Won) as u32;
            }
        }
        assert!(sieved == 60);
        assert!(
            random_wins * 4 <= random_games,
            "la întâmplare se câștigă prea des: {random_wins}/{random_games}"
        );
        assert!(
            shapes.len() >= 20,
            "generatorul trebuie să dea jocuri diferite: {}",
            shapes.len()
        );
    }

    #[test]
    fn gravity_moves_cells_the_way_the_rules_say() {
        let mut g = Invented::new(3);
        g.rules = Rules {
            n: 5,
            colors: 3,
            group: 2,
            gravity: Gravity::Down,
            refill: false,
            moves: 9,
            goal: Goal::Score(999),
        };
        g.left = 9;
        #[rustfmt::skip]
        let board = vec![
            1, 2, 3, 1, 2,
            2, 2, 1, 3, 1,
            3, 1, 2, 2, 3,
            1, 3, 3, 1, 2,
            2, 1, 2, 3, 1,
        ];
        g.cells = board;
        g.click(0, 1); // grupul de trei „2” din stânga sus
        assert_eq!(g.score, 9);
        assert_eq!(
            (g.cells[0], g.cells[1], g.cells[5], g.cells[6]),
            (0, 0, 1, 0),
            "coloanele cad"
        );
        assert_eq!(g.cells[11], 1);
        let before = g.cells.clone();
        g.click(4, 4); // o celulă singură nu e grup
        assert_eq!(g.cells, before);
    }
}
