//! Continentele: harta Mandelbrot ca o campanie. Locul punctului alege lumea (ce fel de joc), iar apropierea
//! de frontiera mulțimii alege cât de greu e nivelul.
//!
//! Dificultatea nu se declară, se măsoară: dintre câteva semințe vecine cu punctul (la distanțe prea mici ca
//! să se vadă pe hartă) se alege cea al cărei grad, măsurat de jucătorii automați, e cel mai aproape de țintă.
use crate::analysis;
use polyarcade_core::fractal;

/// Jocurile fiecărei lumi, în ordinea lumilor: logică, potriviri și mese, timp real, imagini și cuvinte.
pub const WORLDS: [&[&str]; 4] = [
    &[
        "stinge-luminile",
        "arheologul",
        "intrusul-din-fractal",
        "tablou-din-cifre",
        "puteri-de-doi",
        "sudoku",
    ],
    &[
        "schimb-de-pietre",
        "jocul-inventat",
        "bile-pe-coloane",
        "perechi-de-piese",
        "sapte-coloane",
        "reversi",
    ],
    &[
        "sarpele",
        "drumul-fractal",
        "paznicul-stelar",
        "turnuri-pe-traseu",
        "echipa-de-drum",
        "gradina",
    ],
    &[
        "diferente-in-fractal",
        "tablou-fractal",
        "vanatoare-de-cuvinte",
        "ghiceste-cuvantul",
        "lovituri-de-departajare",
    ],
];

/// Lumea unui punct: 2 = antena (stânga lui −1,25), 1 = bulbul de perioadă 2 și împrejurimile,
/// 3 = nordul și sudul cardioidei, 0 = cardioida și estul.
pub fn world(re: f64, im: f64) -> usize {
    if re < -1.25 {
        2
    } else if re < -0.75 {
        1
    } else if im.abs() > 0.66 {
        3
    } else {
        0
    }
}

/// Cât de aproape e punctul de frontieră, în trepte 0–3: 3 dacă la distanța 0,02 există deja puncte
/// de cealaltă parte (în mulțime / în afara ei), 2 la 0,06, 1 la 0,15, 0 dacă nici acolo.
pub fn nearness(re: f64, im: f64) -> u8 {
    const MAX: u32 = 200;
    let inside = |p: (f64, f64)| fractal::mandelbrot(p, MAX) >= MAX;
    let here = inside((re, im));
    for (step, radius) in [(3u8, 0.02), (2, 0.06), (1, 0.15)] {
        let crosses = (0..16).any(|k| {
            let a = k as f64 * std::f64::consts::TAU / 16.0;
            inside((re + radius * a.cos(), im + radius * a.sin())) != here
        });
        if crosses {
            return step;
        }
    }
    0
}

pub struct Level {
    pub world: usize,
    pub id: &'static str,
    pub seed: u64,
    /// Gradul țintă (1–10), după apropierea de frontieră.
    pub target: u8,
    /// Gradul măsurat al seminței alese; `None` la jocurile fără grad.
    pub grade: Option<u8>,
    /// Mutările soluției automate, când gradul nu variază și sămânța s-a ales după ele.
    pub effort: Option<usize>,
}

/// Câte semințe vecine se încearcă cel mult pentru un punct.
const NEIGHBOURS: u64 = 16;

/// Mutările din soluția găsită de automat: măsura de rezervă a dificultății la jocurile care nu se pierd
/// niciodată (gradul lor e mereu 1, oricât ar fi de lungi).
fn effort(id: &str, seed: u64, lang: &str) -> Option<usize> {
    analysis::bot_proof(id, seed, lang).map(|p| {
        p.log
            .iter()
            .filter(|i| matches!(i, polyarcade_core::replay::Input::Click(..)))
            .count()
    })
}

/// Alege dintre semințele vecine una care se apropie de gradul țintă. Întâi gradul măsurat; dacă toți vecinii au
/// același grad (jocul nu se pierde), se ordonează după lungimea soluției și se ia locul care corespunde țintei.
/// Întoarce sămânța, gradul ei și mutările soluției (când s-au măsurat).
pub fn pick(id: &str, base: u64, target: u8, lang: &str) -> (u64, Option<u8>, Option<usize>) {
    let seed_of = |k: u64| {
        if k == 0 {
            base
        } else {
            fractal::MAP_FLAG | ((base & (fractal::MAP_FLAG - 1)) ^ k)
        }
    };
    let far = |g: Option<u8>| g.map_or(u8::MAX, |g| g.abs_diff(target));
    let first = analysis::grade(id, base, lang);
    let mut best = (base, first);
    if first.is_some() {
        let mut grades = vec![first];
        for k in 1..NEIGHBOURS {
            if k >= 6 && far(best.1) <= 1 {
                break; // destul de aproape: nu mai căutăm
            }
            let seed = seed_of(k);
            let g = analysis::grade(id, seed, lang);
            grades.push(g);
            if far(g) < far(best.1) {
                best = (seed, g);
            }
        }
        let spread = grades
            .iter()
            .flatten()
            .max()
            .zip(grades.iter().flatten().min())
            .map_or(0, |(a, b)| a - b);
        if spread >= 2 {
            return (best.0, best.1, None);
        }
    }
    // Jocul nu variază după grad: ordonăm vecinii după lungimea soluției.
    let mut cand: Vec<(usize, u64)> = (0..NEIGHBOURS)
        .filter_map(|k| effort(id, seed_of(k), lang).map(|e| (e, seed_of(k))))
        .collect();
    if cand.len() < 3 {
        return (best.0, best.1, None);
    }
    cand.sort();
    let at = ((target.clamp(1, 10) as usize - 1) * (cand.len() - 1) + 4) / 9;
    let (e, seed) = cand[at];
    (seed, analysis::grade(id, seed, lang), Some(e))
}

/// Jocurile care citesc dificultatea din sămânță (`polyarcade_core::level`).
pub const LEVELLED: [&str; 1] = ["sarpele"];

/// Nivelul de joc (0–15) pentru un grad țintă 1–10.
pub fn level_for(target: u8) -> u8 {
    ((target.clamp(1, 10) - 1) * 15 + 4) / 9
}

/// Nivelul unui punct al hărții.
pub fn level(re: f64, im: f64, lang: &str) -> Level {
    let w = world(re, im);
    let base = fractal::map_seed(re, im);
    let games = WORLDS[w];
    let id = games[(base.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 33) as usize % games.len()];
    let target = [2u8, 4, 6, 9][nearness(re, im) as usize];
    let (mut seed, mut grade, effort) = pick(id, base, target, lang);
    if LEVELLED.contains(&id) {
        seed = polyarcade_core::level::with(seed, level_for(target));
        grade = analysis::grade(id, seed, lang);
    }
    Level {
        world: w,
        id,
        seed,
        target,
        grade,
        effort,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_world_lists_real_games_and_places_map_to_worlds() {
        for id in WORLDS.iter().flat_map(|w| w.iter()) {
            assert!(crate::create(id, 1, "ro").is_some(), "{id} nu e în catalog");
        }
        assert_eq!(
            (
                world(0.0, 0.0),
                world(-1.0, 0.0),
                world(-1.6, 0.0),
                world(-0.12, 0.74)
            ),
            (0, 1, 2, 3)
        );
    }

    #[test]
    fn difficulty_follows_the_boundary() {
        assert_eq!(
            nearness(0.0, 0.0),
            0,
            "mijlocul cardioidei e departe de frontieră"
        );
        assert_eq!(nearness(1.5, 1.5), 0, "departe în afară");
        assert_eq!(nearness(-0.75, 0.03), 3, "în Valea căluților de mare");
        assert!(nearness(0.2, 0.0) >= 1 && nearness(0.2, 0.0) < 3);
        let (calm, wild) = (level(0.0, 0.0, "ro"), level(-0.75, 0.03, "ro"));
        assert!(calm.target < wild.target);
        // Sămânța aleasă rămâne lângă punct și dă același nivel de fiecare dată.
        let again = level(-0.75, 0.03, "ro");
        assert_eq!((wild.seed, wild.id), (again.seed, again.id));
        let (re, im) = fractal::map_point(wild.seed).unwrap();
        assert!((re + 0.75).abs() < 1e-4 && (im - 0.03).abs() < 1e-4);
        // Alegerea dintre vecini nu îndepărtează niciodată gradul de țintă.
        for (re, im) in [
            (0.1, 0.1),
            (-1.0, 0.2),
            (-0.5, 0.5),
            (0.3, -0.4),
            (-0.9, 0.26),
        ] {
            let l = level(re, im, "ro");
            if let (Some(g), Some(g0)) = (
                l.grade,
                analysis::grade(l.id, fractal::map_seed(re, im), "ro"),
            ) {
                assert!(
                    g.abs_diff(l.target) <= g0.abs_diff(l.target),
                    "({re}, {im})"
                );
            }
        }
    }

    #[test]
    fn games_that_cannot_be_lost_still_get_harder_levels() {
        // „stinge-luminile” are gradul 1 la orice sămânță; ținta mare trebuie totuși să dea o soluție mai lungă.
        let base = fractal::map_seed(-0.75, 0.03);
        let (_, g_easy, e_easy) = pick("stinge-luminile", base, 2, "ro");
        let (_, _, e_hard) = pick("stinge-luminile", base, 9, "ro");
        assert_eq!(g_easy, Some(1));
        assert!(
            e_easy.is_some() && e_hard.is_some() && e_easy <= e_hard,
            "{e_easy:?} {e_hard:?}"
        );
        // Un joc care variază după grad nu folosește măsura de rezervă.
        assert!(pick("jocul-inventat", base, 4, "ro").2.is_none());
    }

    #[test]
    fn levelled_games_get_a_harder_game_on_harder_places() {
        use polyarcade_core::level;
        assert_eq!((level_for(1), level_for(10)), (0, 15));
        assert!((1..10).all(|t| level_for(t) <= level_for(t + 1)));
        let far = level(0.0, 0.0, "ro");
        let near = level(-0.75, 0.1, "ro");
        for l in [far, near] {
            if LEVELLED.contains(&l.id) {
                assert_eq!(level::of(l.seed), level_for(l.target));
            }
        }
        assert!(LEVELLED
            .iter()
            .all(|id| crate::create(id, level::with(5, 9), "ro").is_some()));
    }
}
