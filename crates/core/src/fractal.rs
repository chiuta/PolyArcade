//! Fractali ca sursă de conținut generat: scene, tablouri, trasee.
//!
//! Se folosesc doar adunări și înmulțiri în virgulă mobilă, fără funcții
//! transcendente, ca rezultatele să fie identice pe desktop și în WebAssembly.
use crate::Rng;

/// Constante pentru mulțimi Julia cu contur bogat.
pub const JULIA: [(f64, f64); 8] = [
    (-0.8, 0.156),
    (-0.4, 0.6),
    (0.285, 0.01),
    (-0.70176, -0.3842),
    (-0.835, -0.2321),
    (0.355, 0.355),
    (-0.54, 0.54),
    (0.37, 0.1),
];

/// Timpul de evadare al punctului `z` sub z → z² + c, cel mult `max`.
pub fn julia(c: (f64, f64), z: (f64, f64), max: u32) -> u32 {
    let (mut x, mut y) = z;
    for i in 0..max {
        let (xx, yy) = (x * x, y * y);
        if xx + yy > 4.0 {
            return i;
        }
        y = 2.0 * x * y + c.1;
        x = xx - yy + c.0;
    }
    max
}

/// O grilă n×n de timpi de evadare, pe fereastra de centru `center` și jumătate de latură `half`.
pub fn julia_grid(c: (f64, f64), center: (f64, f64), half: f64, n: usize, max: u32) -> Vec<u32> {
    let step = 2.0 * half / n as f64;
    let mut out = Vec::with_capacity(n * n);
    for r in 0..n {
        for q in 0..n {
            let z = (center.0 - half + (q as f64 + 0.5) * step, center.1 - half + (r as f64 + 0.5) * step);
            out.push(julia(c, z, max));
        }
    }
    out
}

/// Triunghiul lui Sierpinski pe grilă: celula e plină dacă x și y nu au biți comuni.
pub fn sierpinski(x: usize, y: usize) -> bool {
    x & y == 0
}

/// Covorul lui Sierpinski: celula e goală dacă x și y au cifra 1 pe aceeași poziție în baza 3.
pub fn carpet(mut x: usize, mut y: usize) -> bool {
    while x > 0 || y > 0 {
        if x % 3 == 1 && y % 3 == 1 {
            return false;
        }
        x /= 3;
        y /= 3;
    }
    true
}

/// Profil fractal 1D prin deplasarea punctului de mijloc: 2^levels + 1 valori în jurul lui 0.
/// `rough` în (0, 1): cu cât e mai mare, cu atât profilul e mai zbuciumat.
pub fn midpoint(rng: &mut Rng, levels: u32, rough: f64) -> Vec<f64> {
    let n = 1usize << levels;
    let mut v = vec![0.0f64; n + 1];
    let unit = |rng: &mut Rng| rng.below(2001) as f64 / 1000.0 - 1.0; // [-1, 1]
    v[0] = unit(rng) * 0.5;
    v[n] = unit(rng) * 0.5;
    let (mut span, mut amp) = (n, 1.0f64);
    while span > 1 {
        let half = span / 2;
        let mut i = half;
        while i < n {
            v[i] = (v[i - half] + v[i + half]) / 2.0 + unit(rng) * amp;
            i += span;
        }
        span = half;
        amp *= rough;
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn julia_escape_times() {
        assert_eq!(julia((0.0, 0.0), (0.0, 0.0), 50), 50); // originea nu evadează
        assert_eq!(julia((0.0, 0.0), (3.0, 0.0), 50), 0); // deja în afară
        assert_eq!(julia((0.0, 0.0), (1.5, 0.0), 50), 1);
        let g = julia_grid(JULIA[0], (0.0, 0.0), 1.5, 8, 40);
        assert_eq!(g.len(), 64);
        // Mulțimile Julia sunt simetrice față de origine.
        assert!((0..64).all(|i| g[i] == g[63 - i]));
    }

    #[test]
    fn sierpinski_shapes() {
        let row = |y: usize| (0..8).map(|x| if sierpinski(x, y) { '#' } else { '.' }).collect::<String>();
        assert_eq!(row(0), "########");
        assert_eq!(row(1), "#.#.#.#.");
        assert_eq!(row(7), "#.......");
        // 3^k × 3^k din covor are 8^k celule pline.
        let full = |n: usize| (0..n * n).filter(|i| carpet(i % n, i / n)).count();
        assert_eq!((full(3), full(9), full(27)), (8, 64, 512));
    }

    #[test]
    fn midpoint_profile_is_seeded_and_rough() {
        let a = midpoint(&mut Rng::new(3), 8, 0.6);
        assert_eq!(a.len(), 257);
        assert_eq!(a, midpoint(&mut Rng::new(3), 8, 0.6));
        assert_ne!(a, midpoint(&mut Rng::new(4), 8, 0.6));
        let (lo, hi) = a.iter().fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(hi - lo > 0.5 && hi < 4.0 && lo > -4.0);
    }
}
