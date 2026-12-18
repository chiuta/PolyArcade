//! F3 Gestiune: echipa de drum.
//!
//! Un drum blocat leagă tabăra de țintă. Muncitorii adună lemn și hrană din
//! grămezile de lângă drum și curăță pe rând obstacolele: drumul rupt cere
//! lemn, bolovanul cere hrană. O grămadă e accesibilă doar dacă drumul până la
//! ea e liber. Harta se generează din sămânță și are mereu o soluție; limita de
//! timp cere ca muncitorii să lucreze în paralel.
use polyarcade_core::{bg, Game, Rng, Status, View};

const W: usize = 10;
const H: usize = 8;
const WORKERS: usize = 2;
const COST: u32 = 2; // resurse pe obstacol
const PILE: u32 = 3; // resurse pe grămadă
const WORK: u32 = 3; // tacturi de lucru, pe lângă drum

struct Obstacle {
    at: usize, // indexul pe drum
    needs_wood: bool,
    done: bool,
    busy: bool,
}

struct Pile {
    cell: (usize, usize),
    anchor: usize, // pătratul de drum de lângă ea
    wood: bool,
    taken: bool,
    busy: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Obstacle(usize),
    Pile(usize),
}

struct Job {
    left: u32,
    target: Target,
}

pub struct RoadCrew {
    path: Vec<(usize, usize)>,
    obs: Vec<Obstacle>,
    piles: Vec<Pile>,
    jobs: Vec<Job>,
    food: u32,
    wood: u32,
    clock: u32,
    limit: u32,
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

impl RoadCrew {
    pub fn new(seed: u64) -> Self {
        let mut rng = Rng::new(seed);
        let path = make_path(&mut rng);
        let mut obs = Vec::new();
        let mut i = 2;
        while i + 1 < path.len() {
            obs.push(Obstacle {
                at: i,
                needs_wood: rng.below(2) == 0,
                done: false,
                busy: false,
            });
            i += 2 + rng.below(2);
        }
        // Parcurge obstacolele în ordine și pune, înaintea fiecăruia, grămezile de care e nevoie.
        let (mut food, mut wood) = (2u32, 0u32);
        let (mut have_food, mut have_wood) = (food, wood);
        let mut piles: Vec<Pile> = Vec::new();
        for o in &obs {
            loop {
                let have = if o.needs_wood {
                    &mut have_wood
                } else {
                    &mut have_food
                };
                if *have >= COST {
                    *have -= COST;
                    break;
                }
                let mut spots: Vec<((usize, usize), usize)> = Vec::new();
                for anchor in 0..o.at {
                    let (x, y) = path[anchor];
                    let around = [
                        (x.wrapping_sub(1), y),
                        (x + 1, y),
                        (x, y.wrapping_sub(1)),
                        (x, y + 1),
                    ];
                    for c in around {
                        let free = c.0 < W
                            && c.1 < H
                            && !path.contains(&c)
                            && !piles.iter().any(|p| p.cell == c);
                        if free && !spots.iter().any(|s| s.0 == c) {
                            spots.push((c, anchor));
                        }
                    }
                }
                if spots.is_empty() {
                    // Fără loc pentru o grămadă: resursa vine din tabără.
                    *have += COST;
                    if o.needs_wood {
                        wood += COST
                    } else {
                        food += COST
                    }
                } else {
                    let (cell, anchor) = spots[rng.below(spots.len())];
                    piles.push(Pile {
                        cell,
                        anchor,
                        wood: o.needs_wood,
                        taken: false,
                        busy: false,
                    });
                    *have += PILE;
                }
            }
        }
        let chain: u32 = obs.iter().map(|o| o.at as u32 + WORK).sum();
        let gather: u32 = piles.iter().map(|p| p.anchor as u32 + WORK).sum();
        let limit = chain + gather * 2 / 3 + 20;
        RoadCrew {
            path,
            obs,
            piles,
            jobs: Vec::new(),
            food,
            wood,
            clock: 0,
            limit,
        }
    }

    fn first_open(&self) -> Option<usize> {
        self.obs.iter().position(|o| !o.done)
    }
    /// Până la ce index e drumul liber (exclusiv).
    fn frontier(&self) -> usize {
        self.first_open()
            .map_or(self.path.len(), |k| self.obs[k].at)
    }

    pub fn can_start(&self, t: Target) -> bool {
        if self.jobs.len() >= WORKERS {
            return false;
        }
        match t {
            Target::Obstacle(k) => {
                let o = &self.obs[k];
                let stock = if o.needs_wood { self.wood } else { self.food };
                self.first_open() == Some(k) && !o.busy && stock >= COST
            }
            Target::Pile(k) => {
                let p = &self.piles[k];
                !p.taken && !p.busy && p.anchor < self.frontier()
            }
        }
    }

    pub fn start(&mut self, t: Target) -> bool {
        if self.status() != Status::Playing || !self.can_start(t) {
            return false;
        }
        let left = match t {
            Target::Obstacle(k) => {
                let o = &mut self.obs[k];
                o.busy = true;
                if o.needs_wood {
                    self.wood -= COST
                } else {
                    self.food -= COST
                }
                o.at as u32 + WORK
            }
            Target::Pile(k) => {
                self.piles[k].busy = true;
                self.piles[k].anchor as u32 + WORK
            }
        };
        self.jobs.push(Job { left, target: t });
        true
    }

    /// Toate sarcinile care pot porni acum (indicii și teste).
    pub fn available(&self) -> Vec<Target> {
        let obs = (0..self.obs.len()).map(Target::Obstacle);
        let piles = (0..self.piles.len()).map(Target::Pile);
        obs.chain(piles).filter(|&t| self.can_start(t)).collect()
    }

    fn target_at(&self, x: usize, y: usize) -> Option<Target> {
        if let Some(k) = self.piles.iter().position(|p| p.cell == (x, y)) {
            return Some(Target::Pile(k));
        }
        self.obs
            .iter()
            .position(|o| self.path[o.at] == (x, y))
            .map(Target::Obstacle)
    }

    fn stuck(&self) -> bool {
        self.jobs.is_empty() && self.available().is_empty() && self.first_open().is_some()
    }
    pub fn time_left(&self) -> u32 {
        self.limit.saturating_sub(self.clock)
    }
    pub fn stock(&self) -> (u32, u32) {
        (self.food, self.wood)
    }
    pub fn pile_is_wood(&self, k: usize) -> bool {
        self.piles[k].wood
    }
    pub fn next_needs_wood(&self) -> Option<bool> {
        self.first_open().map(|k| self.obs[k].needs_wood)
    }
}

impl Game for RoadCrew {
    fn view(&self) -> View {
        let mut v = View::new(W, H);
        let frontier = self.frontier();
        for (k, &(x, y)) in self.path.iter().enumerate() {
            let mark = if k == 0 {
                "⌂"
            } else if k + 1 == self.path.len() {
                "★"
            } else {
                ""
            };
            v.set(
                x,
                y,
                mark,
                if k < frontier { bg::PLAIN } else { bg::DIM },
                false,
            );
        }
        for o in self.obs.iter().filter(|o| !o.done) {
            let (x, y) = self.path[o.at];
            v.set(x, y, if o.needs_wood { "≈" } else { "■" }, bg::BAD, o.busy);
        }
        for p in self.piles.iter().filter(|p| !p.taken) {
            let reachable = p.anchor < frontier;
            let color = if !reachable {
                bg::DIM
            } else if p.wood {
                bg::GOOD
            } else {
                bg::ACCENT
            };
            v.set(
                p.cell.0,
                p.cell.1,
                if p.wood { "♣" } else { "♦" },
                color,
                p.busy,
            );
        }
        v.info = format!(
            "♦ {{food}}: {}  ·  ♣ {{wood}}: {}  ·  {{workers}}: {}/{}  ·  {{time}}: {}  ·  ≈ {COST}♣  ■ {COST}♦  ·  {{h_crew}}",
            self.food,
            self.wood,
            WORKERS - self.jobs.len(),
            WORKERS,
            self.time_left()
        );
        v
    }

    fn click(&mut self, x: usize, y: usize) {
        if let Some(t) = self.target_at(x, y) {
            self.start(t);
        }
    }

    fn key(&mut self, _k: &str) {}

    fn hint(&self) -> Option<(usize, usize)> {
        self.available().first().map(|t| match *t {
            Target::Obstacle(k) => self.path[self.obs[k].at],
            Target::Pile(k) => self.piles[k].cell,
        })
    }

    fn tick(&mut self) {
        if self.status() != Status::Playing {
            return;
        }
        self.clock += 1;
        for j in &mut self.jobs {
            j.left -= 1;
        }
        let finished: Vec<Target> = self
            .jobs
            .iter()
            .filter(|j| j.left == 0)
            .map(|j| j.target)
            .collect();
        self.jobs.retain(|j| j.left > 0);
        for t in finished {
            match t {
                Target::Obstacle(k) => {
                    self.obs[k].done = true;
                    self.obs[k].busy = false;
                }
                Target::Pile(k) => {
                    self.piles[k].taken = true;
                    self.piles[k].busy = false;
                    if self.piles[k].wood {
                        self.wood += PILE
                    } else {
                        self.food += PILE
                    }
                }
            }
        }
    }

    fn tick_ms(&self) -> u32 {
        300
    }

    fn status(&self) -> Status {
        if self.first_open().is_none() {
            Status::Won
        } else if self.clock >= self.limit || self.stuck() {
            Status::Lost
        } else {
            Status::Playing
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Șef de echipă simplu: curăță obstacolul dacă poate, altfel aduce întâi resursa care lipsește.
    fn foreman(g: &mut RoadCrew) {
        loop {
            let options = g.available();
            let needed = g.next_needs_wood();
            let pick = options
                .iter()
                .find(|t| matches!(t, Target::Obstacle(_)))
                .or_else(|| {
                    options.iter().find(
                        |t| matches!(t, Target::Pile(k) if Some(g.pile_is_wood(*k)) == needed),
                    )
                })
                .or_else(|| options.first())
                .copied();
            match pick {
                Some(t) => assert!(g.start(t)),
                None => break,
            }
        }
    }

    fn run(seed: u64, workers_used: bool) -> (Status, u32) {
        let mut g = RoadCrew::new(seed);
        let mut ticks = 0;
        while g.status() == Status::Playing {
            if workers_used {
                foreman(&mut g);
            }
            g.tick();
            ticks += 1;
            assert!(ticks < 5000, "seed {seed}");
        }
        (g.status(), g.time_left())
    }

    #[test]
    fn every_map_is_solvable_by_a_simple_foreman() {
        let mut won = 0;
        let mut spare = Vec::new();
        for seed in 0..60 {
            let (status, left) = run(seed, true);
            won += (status == Status::Won) as u32;
            spare.push(left);
        }
        spare.sort();
        println!(
            "echipă, șef simplu: {won}/60 câștigate; timp rămas (min, median) = ({}, {})",
            spare[0], spare[30]
        );
        assert_eq!(won, 60, "harta trebuie să aibă mereu soluție în timpul dat");
    }

    #[test]
    fn idle_crews_run_out_of_time() {
        for seed in 0..10 {
            assert_eq!(run(seed, false).0, Status::Lost);
        }
    }

    #[test]
    fn rules_of_dispatch() {
        let mut g = RoadCrew::new(3);
        assert_eq!(g.view(), RoadCrew::new(3).view());
        // Al doilea obstacol nu poate fi atacat înaintea primului.
        if g.obs.len() > 1 {
            assert!(!g.can_start(Target::Obstacle(1)));
        }
        // Grămezile de dincolo de primul obstacol nu sunt accesibile.
        let first = g.obs[0].at;
        for k in 0..g.piles.len() {
            assert_eq!(g.can_start(Target::Pile(k)), g.piles[k].anchor < first);
        }
        // Resursele se plătesc la pornire, iar muncitorii sunt cel mult doi.
        g.food = 10;
        g.wood = 10;
        let before = g.stock();
        assert!(g.start(Target::Obstacle(0)));
        let after = g.stock();
        assert_eq!(before.0 + before.1 - after.0 - after.1, COST);
        assert!(!g.start(Target::Obstacle(0)));
        let free_pile = (0..g.piles.len()).find(|&k| g.can_start(Target::Pile(k)));
        if let Some(k) = free_pile {
            assert!(g.start(Target::Pile(k)));
            assert!(g.available().is_empty()); // ambii muncitori sunt ocupați
        }
        // Obstacolul dispare abia când se termină lucrul.
        for _ in 0..(first as u32 + WORK - 1) {
            g.tick();
        }
        assert!(!g.obs[0].done);
        g.tick();
        assert!(g.obs[0].done);
    }
}
