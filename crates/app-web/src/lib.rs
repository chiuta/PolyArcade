//! Puntea WebAssembly. Protocol text, fără wasm-bindgen:
//!
//! * JS scrie un șir în tamponul de intrare (`pa_in(len)` întoarce adresa);
//! * `pa_catalog()`, `pa_view()` scriu în tamponul de ieșire și întorc adresa,
//!   iar `pa_len()` îi dă lungimea;
//! * vederea: prima linie `w \t h \t stare`, a doua informațiile, apoi câte o
//!   linie `fundal \t evidențiat \t înălțime \t text` pentru fiecare celulă.
use polyarcade_catalog::{create, GAMES};
use polyarcade_core::{i18n, Game, Status};
use std::cell::RefCell;

thread_local! {
    static GAME: RefCell<Option<Box<dyn Game>>> = RefCell::new(None);
    static IN: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static OUT: RefCell<Vec<u8>> = RefCell::new(Vec::new());
    static LANG: RefCell<String> = RefCell::new(String::from("ro"));
}

fn input() -> String {
    IN.with(|b| String::from_utf8_lossy(&b.borrow()).into_owned())
}

fn output(s: String) -> *const u8 {
    OUT.with(|b| {
        *b.borrow_mut() = s.into_bytes();
        b.borrow().as_ptr()
    })
}

pub fn catalog_text(lang: &str) -> String {
    GAMES.iter().map(|e| format!("{}\t{}\t{}\n", e.id, e.family, e.name(lang))).collect()
}

pub fn view_text(g: &dyn Game, lang: &str) -> String {
    let v = g.view();
    let status = match g.status() {
        Status::Playing => "playing",
        Status::Won => "won",
        Status::Lost => "lost",
    };
    let mut s = format!("{}\t{}\t{}\n{}\n", v.w, v.h, status, i18n::render(lang, &v.info).replace('\n', " "));
    for c in &v.cells {
        s.push_str(&format!("{}\t{}\t{}\t{}\n", c.bg, c.hi as u8, c.height, c.text));
    }
    s
}

#[no_mangle]
pub extern "C" fn pa_in(len: usize) -> *mut u8 {
    IN.with(|b| {
        let mut b = b.borrow_mut();
        b.clear();
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}

#[no_mangle]
pub extern "C" fn pa_len() -> usize {
    OUT.with(|b| b.borrow().len())
}

#[no_mangle]
pub extern "C" fn pa_catalog() -> *const u8 {
    let lang = input();
    output(catalog_text(if lang.is_empty() { "ro" } else { &lang }))
}

/// Intrare: `cheie \t limbă`. Ieșire: textul de interfață.
#[no_mangle]
pub extern "C" fn pa_text() -> *const u8 {
    let text = input();
    let mut parts = text.split('\t');
    let (key, lang) = (parts.next().unwrap_or(""), parts.next().unwrap_or("ro"));
    output(i18n::tr(lang, key).unwrap_or("").to_string())
}

/// Intrare: `id \t limbă`. Întoarce 1 dacă jocul există.
#[no_mangle]
pub extern "C" fn pa_new(seed: u32) -> u32 {
    let text = input();
    let mut parts = text.split('\t');
    let (id, lang) = (parts.next().unwrap_or(""), parts.next().unwrap_or("ro"));
    let game = create(id, seed as u64, lang);
    LANG.with(|l| *l.borrow_mut() = lang.to_string());
    let ok = game.is_some() as u32;
    GAME.with(|g| *g.borrow_mut() = game);
    ok
}

#[no_mangle]
pub extern "C" fn pa_click(x: u32, y: u32) {
    GAME.with(|g| {
        if let Some(g) = g.borrow_mut().as_mut() {
            g.click(x as usize, y as usize);
        }
    });
}

/// Intrare: tasta sau comanda.
#[no_mangle]
pub extern "C" fn pa_key() {
    let k = input();
    GAME.with(|g| {
        if let Some(g) = g.borrow_mut().as_mut() {
            g.key(&k);
        }
    });
}

#[no_mangle]
pub extern "C" fn pa_tick() {
    GAME.with(|g| {
        if let Some(g) = g.borrow_mut().as_mut() {
            g.tick();
        }
    });
}

#[no_mangle]
pub extern "C" fn pa_tick_ms() -> u32 {
    GAME.with(|g| g.borrow().as_ref().map_or(0, |g| g.tick_ms()))
}

#[no_mangle]
pub extern "C" fn pa_view() -> *const u8 {
    let lang = LANG.with(|l| l.borrow().clone());
    let s = GAME.with(|g| g.borrow().as_ref().map(|g| view_text(g.as_ref(), &lang)).unwrap_or_default());
    output(s)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_protocol_has_one_line_per_cell() {
        for e in GAMES {
            let g = create(e.id, 1, "ro").unwrap();
            let text = view_text(g.as_ref(), "fr");
            assert!(!text.contains('{'), "{}", e.id);
            let mut lines = text.lines();
            let head: Vec<&str> = lines.next().unwrap().split('\t').collect();
            let (w, h): (usize, usize) = (head[0].parse().unwrap(), head[1].parse().unwrap());
            assert_eq!(head[2], "playing");
            lines.next().unwrap();
            assert_eq!(lines.count(), w * h, "{}", e.id);
        }
        assert_eq!(catalog_text("de").lines().count(), GAMES.len());
        assert!(catalog_text("de").contains("Sternenwächter"));
    }
}
