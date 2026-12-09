//! Nucleul PolyArcade.
//!
//! Fiecare joc este o mașină de stări deterministă: aceeași sămânță și aceleași
//! intrări dau aceeași partidă. Jocul nu desenează nimic; el descrie o `View`
//! (o grilă de celule), iar platforma (terminal, browser) o afișează.

pub mod fractal;

/// Generator determinist (SplitMix64), fără dependențe externe.
#[derive(Clone, Debug)]
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed ^ 0x9E37_79B9_7F4A_7C15)
    }
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    /// Număr uniform în `0..n` (n > 0).
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.below(i + 1);
            v.swap(i, j);
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

/// Culori logice; platforma le traduce în paleta ei.
pub mod bg {
    pub const EMPTY: u8 = 0;
    pub const PLAIN: u8 = 1;
    pub const ALT: u8 = 2;
    pub const ACCENT: u8 = 3;
    pub const GOOD: u8 = 4;
    pub const BAD: u8 = 5;
    pub const RED_CARD: u8 = 6;
    pub const BLACK_CARD: u8 = 7;
    pub const DIM: u8 = 8;
    pub const BACK: u8 = 9;
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub text: String,
    pub bg: u8,
    /// Celulă selectată / evidențiată.
    pub hi: bool,
    /// Înălțime în 3D, în trepte; 0 = cea implicită a platformei. Vederea 2D o ignoră.
    pub height: u8,
}

/// Ce vede jucătorul: o grilă `w`×`h` și o linie de informații.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct View {
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
    pub info: String,
}

impl View {
    pub fn new(w: usize, h: usize) -> Self {
        let empty = Cell { text: String::new(), bg: bg::EMPTY, hi: false, height: 0 };
        View { w, h, cells: vec![empty; w * h], info: String::new() }
    }
    pub fn set(&mut self, x: usize, y: usize, text: impl Into<String>, bg: u8, hi: bool) {
        if x < self.w && y < self.h {
            self.cells[y * self.w + x] = Cell { text: text.into(), bg, hi, height: 0 };
        }
    }
    /// Ridică celula (x, y) la `height` trepte în vederea 3D.
    pub fn lift(&mut self, x: usize, y: usize, height: u8) {
        if x < self.w && y < self.h {
            self.cells[y * self.w + x].height = height;
        }
    }
    /// Redare text pentru terminal și pentru teste.
    pub fn to_text(&self) -> String {
        let mut s = String::from("    ");
        for x in 0..self.w {
            s.push_str(&format!("{:^5}", x));
        }
        s.push('\n');
        for y in 0..self.h {
            s.push_str(&format!("{:>3} ", y));
            for x in 0..self.w {
                let c = &self.cells[y * self.w + x];
                let t = if c.text.is_empty() { "·" } else { c.text.as_str() };
                let pad = 3usize.saturating_sub(t.chars().count());
                let (l, r) = if c.hi { ('[', ']') } else { (' ', ' ') };
                s.push(l);
                s.push_str(t);
                s.push_str(&" ".repeat(pad));
                s.push(r);
            }
            s.push('\n');
        }
        s.push_str(&self.info);
        s.push('\n');
        s
    }
}

/// Contractul comun al tuturor jocurilor pe ture.
pub trait Game {
    fn view(&self) -> View;
    /// Clic / atingere pe celula (x, y) a grilei.
    fn click(&mut self, x: usize, y: usize);
    /// Tastă sau comandă: "left", "right", "up", "down", o literă, o cifră.
    fn key(&mut self, k: &str);
    fn status(&self) -> Status;
    /// Un pas de timp, pentru jocurile în timp real. Implicit nu face nimic.
    fn tick(&mut self) {}
    /// Intervalul dintre pași, în milisecunde; 0 = joc pe ture.
    fn tick_ms(&self) -> u32 {
        0
    }
}

/// Limbile interfeței. Româna este implicită; textele lipsă cad pe engleză.
pub const LANGS: [&str; 27] = [
    "ro", "en", "fr", "it", "es", "pt", "de", "hu", "nl", "pl", "cs", "sk", "bg", "el", "sv",
    "da", "fi", "et", "lv", "lt", "sl", "hr", "mt", "ga", "uk", "tr", "ru",
];

/// Texte de interfață comune. `ro` și `en` sunt completate în această tranșă.
pub fn t(lang: &str, key: &str) -> &'static str {
    let ro = lang == "ro";
    match key {
        "won" => if ro { "Ai câștigat!" } else { "You won!" },
        "lost" => if ro { "Partidă pierdută." } else { "Game over." },
        "playing" => if ro { "În joc" } else { "Playing" },
        "choose" => if ro { "Alege un joc" } else { "Choose a game" },
        "seed" => if ro { "Sămânță" } else { "Seed" },
        "new" => if ro { "Partidă nouă" } else { "New game" },
        "help_term" => {
            if ro {
                "Comenzi: «x y» = clic pe celulă · o tastă/cuvânt = comandă · q = ieșire"
            } else {
                "Commands: \"x y\" = click a cell · a key/word = command · q = quit"
            }
        }
        _ => "",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rng_is_deterministic() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        for _ in 0..100 {
            assert_eq!(a.next(), b.next());
        }
        let mut v: Vec<u32> = (0..52).collect();
        Rng::new(1).shuffle(&mut v);
        let mut s = v.clone();
        s.sort();
        assert_eq!(s, (0..52).collect::<Vec<_>>());
        assert_ne!(v, s);
    }
}
