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
            let z = (
                center.0 - half + (q as f64 + 0.5) * step,
                center.1 - half + (r as f64 + 0.5) * step,
            );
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

/// Locurile cu nume ale mulțimii Mandelbrot, ca (re, im): centrul cardioidei, centrul bulbului de perioadă 2,
/// gâtul dintre ele, punctul Misiurewicz i, vârful antenei și centrul bulbului de perioadă 3.
pub const RELICS: [(f64, f64); 6] = [
    (0.0, 0.0),
    (-1.0, 0.0),
    (-0.75, 0.0),
    (0.0, 1.0),
    (-2.0, 0.0),
    (-0.122_561_166_876_654, 0.744_861_766_619_744),
];

/// Orbita lui 0 sub z → z² + c, primii `n` termeni după 0.
pub fn orbit(c: (f64, f64), n: usize) -> Vec<(f64, f64)> {
    let (mut x, mut y) = (0.0f64, 0.0f64);
    (0..n)
        .map(|_| {
            (x, y) = (x * x - y * y + c.0, 2.0 * x * y + c.1);
            (x, y)
        })
        .collect()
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

/// Semințele „de pe hartă” poartă în ele un punct al planului complex: bitul 40 e steagul,
/// iar partea reală și cea imaginară ocupă câte 20 de biți, pe intervalul [-2, 2].
pub const MAP_FLAG: u64 = 1 << 40;
const MAP_STEPS: f64 = 1_048_575.0; // 2^20 - 1

pub fn map_seed(re: f64, im: f64) -> u64 {
    let pack = |v: f64| ((v.clamp(-2.0, 2.0) + 2.0) / 4.0 * MAP_STEPS).round() as u64;
    MAP_FLAG | pack(re) << 20 | pack(im)
}

/// Punctul purtat de o sămânță de pe hartă; `None` pentru o sămânță obișnuită.
pub fn map_point(seed: u64) -> Option<(f64, f64)> {
    let seed = crate::level::base(seed);
    if seed & MAP_FLAG == 0 || seed >> 41 != 0 {
        return None;
    }
    let unpack = |v: u64| (v & 0xF_FFFF) as f64 / MAP_STEPS * 4.0 - 2.0;
    Some((unpack(seed >> 20), unpack(seed)))
}

/// Timpul de evadare al lui c în mulțimea Mandelbrot (z pornește din 0).
pub fn mandelbrot(c: (f64, f64), max: u32) -> u32 {
    julia(c, (0.0, 0.0), max)
}

/// Harta: mulțimea Mandelbrot pe fereastra dată, `size`×`size` pixeli RGBA.
pub fn mandelbrot_image(center: (f64, f64), half: f64, size: usize) -> Vec<u8> {
    const MAX: u32 = 120;
    let step = 2.0 * half / size as f64;
    let mut out = Vec::with_capacity(size * size * 4);
    for py in 0..size {
        for px in 0..size {
            let c = (
                center.0 - half + (px as f64 + 0.5) * step,
                center.1 - half + (py as f64 + 0.5) * step,
            );
            let n = mandelbrot(c, MAX);
            let rgb = if n == MAX {
                [10, 12, 20]
            } else {
                let t = (n as f64 / MAX as f64).sqrt();
                [
                    (30.0 + 225.0 * t) as u8,
                    (40.0 + 150.0 * t * t) as u8,
                    (90.0 + 120.0 * (1.0 - t)) as u8,
                ]
            };
            out.extend(rgb);
            out.push(255);
        }
    }
    out
}

/// Portretul unei partide: o imagine Julia aleasă în întregime de octeții dovezii.
/// Aceeași dovadă dă mereu aceeași imagine; o singură mutare schimbată dă alta.
/// Întoarce `size`×`size` pixeli RGBA.
pub fn portrait(data: &[u8], size: usize) -> Vec<u8> {
    const HUES: [[f64; 3]; 12] = [
        [0.95, 0.30, 0.25],
        [0.98, 0.55, 0.20],
        [0.98, 0.80, 0.25],
        [0.60, 0.85, 0.30],
        [0.25, 0.80, 0.45],
        [0.20, 0.80, 0.75],
        [0.25, 0.65, 0.95],
        [0.35, 0.45, 0.95],
        [0.60, 0.40, 0.95],
        [0.85, 0.40, 0.90],
        [0.95, 0.40, 0.65],
        [0.90, 0.85, 0.80],
    ];
    const MAX: u32 = 96;
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for &b in data {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    let mut rng = Rng::new(h);
    let unit = |rng: &mut Rng| rng.below(2001) as f64 / 1000.0 - 1.0;
    // Caută o fereastră cu destul contur: nici toată în mulțime, nici toată în afara ei.
    let (mut c, mut center, mut half) = (JULIA[0], (0.0, 0.0), 1.0);
    for _ in 0..12 {
        let base = JULIA[rng.below(JULIA.len())];
        c = (
            base.0 + unit(&mut rng) * 0.02,
            base.1 + unit(&mut rng) * 0.02,
        );
        center = (unit(&mut rng) * 0.45, unit(&mut rng) * 0.45);
        half = 0.4 + rng.below(1000) as f64 / 1000.0 * 0.8;
        let coarse = julia_grid(c, center, half, 16, MAX);
        let inside = coarse.iter().filter(|&&n| n == MAX).count();
        let mut kinds = coarse.clone();
        kinds.sort();
        kinds.dedup();
        if kinds.len() >= 8 && inside * 10 < coarse.len() * 6 {
            break;
        }
    }
    let first = rng.below(HUES.len());
    let (a, b) = (HUES[first], HUES[(first + 3 + rng.below(5)) % HUES.len()]);
    let shade = |n: u32| -> [f64; 3] {
        if n == MAX {
            return [0.03, 0.04, 0.07];
        }
        let t = (n as f64 / MAX as f64).sqrt(); // rădăcina pătrată e exactă în IEEE 754
        let mix = |p: [f64; 3], q: [f64; 3], k: f64| {
            [
                p[0] + (q[0] - p[0]) * k,
                p[1] + (q[1] - p[1]) * k,
                p[2] + (q[2] - p[2]) * k,
            ]
        };
        if t < 0.35 {
            mix([0.02, 0.03, 0.06], a, t / 0.35)
        } else if t < 0.7 {
            mix(a, b, (t - 0.35) / 0.35)
        } else {
            mix(b, [1.0, 1.0, 1.0], (t - 0.7) / 0.3)
        }
    };
    let step = 2.0 * half / size as f64;
    let mut out = Vec::with_capacity(size * size * 4);
    for py in 0..size {
        for px in 0..size {
            let mut sum = [0.0f64; 3];
            for (ox, oy) in [(0.25, 0.25), (0.75, 0.25), (0.25, 0.75), (0.75, 0.75)] {
                let z = (
                    center.0 - half + (px as f64 + ox) * step,
                    center.1 - half + (py as f64 + oy) * step,
                );
                let s = shade(julia(c, z, MAX));
                (0..3).for_each(|k| sum[k] += s[k]);
            }
            out.extend(
                sum.iter()
                    .map(|v| (v / 4.0 * 255.0).round().clamp(0.0, 255.0) as u8),
            );
            out.push(255);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relics_are_what_their_texts_say() {
        let near =
            |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).abs() < 1e-9 && (a.1 - b.1).abs() < 1e-9;
        assert!(near(orbit(RELICS[0], 5)[4], (0.0, 0.0))); // punct fix
        let o = orbit(RELICS[1], 4);
        assert!(near(o[0], (-1.0, 0.0)) && near(o[1], (0.0, 0.0)) && near(o[3], (0.0, 0.0))); // perioadă 2
        let o = orbit(RELICS[3], 6); // i → −1+i → −i → −1+i → −i: ciclu de lungime 2 după doi pași
        assert!(
            near(o[1], (-1.0, 1.0))
                && near(o[2], (0.0, -1.0))
                && near(o[3], o[1])
                && near(o[4], o[2])
        );
        let o = orbit(RELICS[4], 5);
        assert!(near(o[0], (-2.0, 0.0)) && near(o[1], (2.0, 0.0)) && near(o[4], (2.0, 0.0)));
        let o = orbit(RELICS[5], 3);
        assert!(
            o[2].0.abs() < 1e-9 && o[2].1.abs() < 1e-9,
            "perioadă 3: {:?}",
            o[2]
        );
        // Gâtul: deasupra lui c = −0,75, pașii până la evadare × ε se apropie de π.
        let eps = 0.001;
        let steps = orbit((-0.75, eps), 10_000)
            .iter()
            .position(|z| z.0 * z.0 + z.1 * z.1 > 4.0)
            .unwrap()
            + 1;
        assert!(
            (steps as f64 * eps - std::f64::consts::PI).abs() < 0.01,
            "{}",
            steps as f64 * eps
        );
    }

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
        let row = |y: usize| {
            (0..8)
                .map(|x| if sierpinski(x, y) { '#' } else { '.' })
                .collect::<String>()
        };
        assert_eq!(row(0), "########");
        assert_eq!(row(1), "#.#.#.#.");
        assert_eq!(row(7), "#.......");
        // 3^k × 3^k din covor are 8^k celule pline.
        let full = |n: usize| (0..n * n).filter(|i| carpet(i % n, i / n)).count();
        assert_eq!((full(3), full(9), full(27)), (8, 64, 512));
    }

    #[test]
    fn portraits_are_stable_distinct_and_never_blank() {
        let a = portrait(b"PA1~stinge-luminile~9~ro~c11c32c04", 48);
        assert_eq!(a.len(), 48 * 48 * 4);
        assert_eq!(a, portrait(b"PA1~stinge-luminile~9~ro~c11c32c04", 48));
        // O singură mutare schimbată: altă imagine.
        assert_ne!(a, portrait(b"PA1~stinge-luminile~9~ro~c11c32c14", 48));
        assert!(a.chunks(4).all(|p| p[3] == 255));
        let mut poorest = usize::MAX;
        for k in 0..60 {
            let img = portrait(format!("PA1~sudoku~{k}~ro~c{k}").as_bytes(), 32);
            let mut colors: Vec<&[u8]> = img.chunks(4).collect();
            colors.sort();
            colors.dedup();
            poorest = poorest.min(colors.len());
        }
        println!("portrete: cel mai sărac din 60 are {poorest} culori distincte la 32×32");
        assert!(poorest >= 40, "portret aproape gol");
    }

    #[test]
    fn map_seeds_carry_their_point() {
        for (re, im) in [
            (-0.8, 0.156),
            (0.285, 0.01),
            (-2.0, 2.0),
            (0.0, 0.0),
            (1.999, -1.5),
        ] {
            let seed = map_seed(re, im);
            let (r, i) = map_point(seed).unwrap();
            assert!(
                (r - re).abs() < 4e-6 && (i - im).abs() < 4e-6,
                "{re} {im} → {r} {i}"
            );
            assert_eq!(map_seed(r, i), seed);
        }
        assert_eq!(map_point(123_456), None);
        assert_eq!(map_point(u64::MAX), None);
        // Originea e în mulțime, 1+i nu; imaginea are ambele feluri de pixeli.
        assert_eq!(mandelbrot((0.0, 0.0), 50), 50);
        assert!(mandelbrot((1.0, 1.0), 50) < 5);
        let img = mandelbrot_image((-0.6, 0.0), 1.4, 24);
        assert_eq!(img.len(), 24 * 24 * 4);
        let inside = img.chunks(4).filter(|p| p[..3] == [10, 12, 20]).count();
        assert!(inside > 40 && inside < 24 * 24 - 40);
    }

    #[test]
    fn midpoint_profile_is_seeded_and_rough() {
        let a = midpoint(&mut Rng::new(3), 8, 0.6);
        assert_eq!(a.len(), 257);
        assert_eq!(a, midpoint(&mut Rng::new(3), 8, 0.6));
        assert_ne!(a, midpoint(&mut Rng::new(4), 8, 0.6));
        let (lo, hi) = a
            .iter()
            .fold((f64::MAX, f64::MIN), |(l, h), &v| (l.min(v), h.max(v)));
        assert!(hi - lo > 0.5 && hi < 4.0 && lo > -4.0);
    }
}
