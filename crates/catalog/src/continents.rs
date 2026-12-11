//! Continentele: harta Mandelbrot ca o campanie. Locul punctului alege lumea (ce fel de joc), iar apropierea
//! de frontiera mulțimii alege cât de greu e nivelul.
//!
//! Dificultatea nu se declară, se măsoară: dintre câteva semințe vecine cu punctul (la distanțe prea mici ca
//! să se vadă pe hartă) se alege cea al cărei grad, măsurat de jucătorii automați, e cel mai aproape de țintă.
use crate::analysis;
use polyarcade_core::fractal;

/// Jocurile fiecărei lumi, în ordinea lumilor: logică, potriviri și mese, timp real, imagini și cuvinte.
pub const WORLDS: [&[&str]; 4] = [
    &["stinge-luminile", "arheologul", "intrusul-din-fractal", "tablou-din-cifre", "puteri-de-doi", "sudoku"],
    &["schimb-de-pietre", "jocul-inventat", "bile-pe-coloane", "perechi-de-piese", "sapte-coloane", "reversi"],
    &["sarpele", "drumul-fractal", "paznicul-stelar", "turnuri-pe-traseu", "echipa-de-drum", "gradina"],
    &["diferente-in-fractal", "tablou-fractal", "vanatoare-de-cuvinte", "ghiceste-cuvantul", "lovituri-de-departajare"],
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
}

/// Nivelul unui punct al hărții.
pub fn level(re: f64, im: f64, lang: &str) -> Level {
    let w = world(re, im);
    let base = fractal::map_seed(re, im);
    let games = WORLDS[w];
    let id = games[(base.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 33) as usize % games.len()];
    let target = [2u8, 4, 6, 9][nearness(re, im) as usize];
    // Vecinii: aceeași coloană a rețelei de pe hartă, la câțiva pași de 4/2^20 distanță.
    let mut best = (base, analysis::grade(id, base, lang));
    if best.1.is_some() {
        for k in 1..6u64 {
            let seed = fractal::MAP_FLAG | ((base & (fractal::MAP_FLAG - 1)) ^ k);
            let g = analysis::grade(id, seed, lang);
            let far = |g: Option<u8>| g.map_or(u8::MAX, |g| g.abs_diff(target));
            if far(g) < far(best.1) {
                best = (seed, g);
            }
        }
    }
    Level { world: w, id, seed: best.0, target, grade: best.1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_world_lists_real_games_and_places_map_to_worlds() {
        for id in WORLDS.iter().flat_map(|w| w.iter()) {
            assert!(crate::create(id, 1, "ro").is_some(), "{id} nu e în catalog");
        }
        assert_eq!((world(0.0, 0.0), world(-1.0, 0.0), world(-1.6, 0.0), world(-0.12, 0.74)), (0, 1, 2, 3));
    }

    #[test]
    fn difficulty_follows_the_boundary() {
        assert_eq!(nearness(0.0, 0.0), 0, "mijlocul cardioidei e departe de frontieră");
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
        for (re, im) in [(0.1, 0.1), (-1.0, 0.2), (-0.5, 0.5), (0.3, -0.4), (-0.9, 0.26)] {
            let l = level(re, im, "ro");
            if let (Some(g), Some(g0)) = (l.grade, analysis::grade(l.id, fractal::map_seed(re, im), "ro")) {
                assert!(g.abs_diff(l.target) <= g0.abs_diff(l.target), "({re}, {im})");
            }
        }
    }
}
