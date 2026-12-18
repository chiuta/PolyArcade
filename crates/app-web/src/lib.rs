//! Puntea WebAssembly. Protocol text, fără wasm-bindgen:
//!
//! * JS scrie un șir în tamponul de intrare (`pa_in(len)` întoarce adresa);
//! * funcțiile care întorc text scriu în tamponul de ieșire și întorc adresa,
//!   iar `pa_len()` îi dă lungimea;
//! * vederea: prima linie `w \t h \t stare`, a doua informațiile, apoi câte o
//!   linie `fundal \t evidențiat \t înălțime \t text` pentru fiecare celulă.
//!
//! Sesiunea își înregistrează toate intrările, deci poate da oricând dovada
//! partidei, poate anula o mutare și poate rula alături o fantomă.
use polyarcade_catalog::{analysis, daily_seed, Proof, GAMES};
use polyarcade_core::{
    fractal, i18n,
    replay::{self, Input},
    Game, Status,
};
use std::cell::RefCell;

struct Session {
    proof: Proof,
    game: Box<dyn Game>,
}

thread_local! {
    /// Rolul din cooperare: 0 = fără, 1 = ghid (vede doar celulele lui, nu apasă), 2 = pilot.
    static ROLE: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
}

struct Ghost {
    game: Box<dyn Game>,
    log: Vec<Input>,
    next: usize,
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    static GHOST: RefCell<Option<Ghost>> = const { RefCell::new(None) };
    static IN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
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
    GAMES
        .iter()
        .map(|e| format!("{}\t{}\t{}\n", e.id, e.family, e.name(lang)))
        .collect()
}

pub fn view_text(g: &dyn Game, lang: &str) -> String {
    let v = g.view();
    let status = polyarcade_core::status_key(g.status());
    let mut s = format!(
        "{}\t{}\t{}\n{}\n",
        v.w,
        v.h,
        status,
        i18n::render(lang, &v.info).replace('\n', " ")
    );
    for c in &v.cells {
        s.push_str(&format!(
            "{}\t{}\t{}\t{}\n",
            c.bg, c.hi as u8, c.height, c.text
        ));
    }
    s
}

fn status_code(s: Status) -> u32 {
    match s {
        Status::Playing => 1,
        Status::Won => 2,
        Status::Lost => 3,
        Status::Over => 4,
    }
}

fn act(input: Input) {
    SESSION.with(|s| {
        if let Some(s) = s.borrow_mut().as_mut() {
            // După sfârșit nu se mai joacă și nu se mai înregistrează nimic: dovada se oprește la ultima mutare.
            if s.game.status() != polyarcade_core::Status::Playing || ROLE.get() == 1 {
                return;
            }
            if let Input::Click(x, _) = input {
                if !in_half(ROLE.get(), s.game.view().w, x) {
                    return; // Tăcerea: nu poți apăsa ce nu vezi
                }
            }
            replay::apply(s.game.as_mut(), &input);
            if s.proof.log.len() < replay::MAX_STEPS {
                s.proof.log.push(input);
            }
        }
    });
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

/// Intrare: limba. Ieșire: catalogul, o linie pe joc.
#[no_mangle]
pub extern "C" fn pa_catalog() -> *const u8 {
    let lang = input();
    output(catalog_text(if lang.is_empty() { "ro" } else { &lang }))
}

/// Limbile traduse complet, despărțite prin virgulă, în ordinea în care le arată pagina.
#[no_mangle]
pub extern "C" fn pa_langs() -> *const u8 {
    output(i18n::complete_langs().join(","))
}

/// Intrare: `cheie \t limbă`. Ieșire: textul de interfață.
#[no_mangle]
pub extern "C" fn pa_text() -> *const u8 {
    let text = input();
    let mut parts = text.split('\t');
    let (key, lang) = (parts.next().unwrap_or(""), parts.next().unwrap_or("ro"));
    output(i18n::tr(lang, key).unwrap_or("").to_string())
}

/// Intrare: `id \t limbă [\t sămânță]`. Sămânța din text are întâietate: poate depăși 32 de biți
/// (semințele de pe hartă). Întoarce 1 dacă jocul există.
#[no_mangle]
pub extern "C" fn pa_new(seed: u32) -> u32 {
    let text = input();
    let mut parts = text.split('\t');
    let proof = Proof {
        id: parts.next().unwrap_or("").to_string(),
        seed: seed as u64,
        lang: parts.next().unwrap_or("ro").to_string(),
        log: Vec::new(),
    };
    let proof = Proof {
        seed: parts
            .next()
            .and_then(|t| t.parse().ok())
            .unwrap_or(proof.seed),
        ..proof
    };
    let session = proof.replay().map(|game| Session { proof, game });
    let ok = session.is_some() as u32;
    ROLE.set(0);
    SESSION.with(|s| *s.borrow_mut() = session);
    GHOST.with(|g| *g.borrow_mut() = None);
    ok
}

#[no_mangle]
pub extern "C" fn pa_click(x: u32, y: u32) {
    act(Input::Click(x as usize, y as usize));
}

/// Intrare: tasta sau comanda.
#[no_mangle]
pub extern "C" fn pa_key() {
    act(Input::Key(input()));
}

/// Un pas de timp pentru partidă și, dacă există, pentru fantomă.
#[no_mangle]
pub extern "C" fn pa_tick() {
    act(Input::Tick);
    GHOST.with(|g| {
        if let Some(g) = g.borrow_mut().as_mut() {
            // Fantoma își consumă intrările până la următorul ei pas de timp, inclusiv.
            while g.next < g.log.len() {
                let step = g.log[g.next].clone();
                g.next += 1;
                replay::apply(g.game.as_mut(), &step);
                if step == Input::Tick {
                    break;
                }
            }
        }
    });
}

#[no_mangle]
pub extern "C" fn pa_tick_ms() -> u32 {
    SESSION.with(|s| s.borrow().as_ref().map_or(0, |s| s.game.tick_ms()))
}

#[no_mangle]
pub extern "C" fn pa_view() -> *const u8 {
    output(SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .map(|s| role_text(s.game.as_ref(), &s.proof.lang, ROLE.get()))
            .unwrap_or_default()
    }))
}

/// Vederea unui rol: ghidul vede doar celulele lui, pilotul doar restul. Celulele ascunse sunt goale.
/// Tăcerea: rolul 3 vede coloanele din stânga, rolul 4 pe cele din dreapta (coloana din mijloc, dacă e una, o văd amândoi).
pub fn in_half(role: u8, w: usize, x: usize) -> bool {
    match role {
        3 => x < w.div_ceil(2),
        4 => x >= w / 2,
        _ => true,
    }
}

pub fn role_text(g: &dyn Game, lang: &str, role: u8) -> String {
    let text = view_text(g, lang);
    if role == 3 || role == 4 {
        let w = g.view().w;
        let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
        for i in 0..lines.len().saturating_sub(2) {
            if !in_half(role, w, i % w) {
                lines[i + 2] = "0\t0\t0\t".to_string();
            }
        }
        return lines.join("\n") + "\n";
    }
    let Some(mask) = g.split().filter(|_| role == 1 || role == 2) else {
        return text;
    };
    let mut lines: Vec<String> = text.lines().map(str::to_string).collect();
    for (i, guide_only) in mask.iter().enumerate() {
        if *guide_only != (role == 1) {
            if let Some(line) = lines.get_mut(i + 2) {
                *line = "0\t0\t0\t".to_string();
            }
        }
    }
    lines.join("\n") + "\n"
}

/// Alege rolul din cooperare (0, 1 = ghid, 2 = pilot). Întoarce 1 dacă jocul curent se poate împărți pe roluri;
/// altfel rolul rămâne 0.
#[no_mangle]
pub extern "C" fn pa_role(role: u32) -> u32 {
    let (split, turns) = SESSION.with(|s| {
        s.borrow().as_ref().map_or((false, false), |s| {
            (s.game.split().is_some(), s.game.tick_ms() == 0)
        })
    });
    // Rolurile 3 și 4 (Tăcerea) merg la orice joc pe ture; 1 și 2 doar la jocurile care se pot împărți.
    let ok = match role {
        1 | 2 => split,
        3 | 4 => turns,
        _ => false,
    };
    ROLE.set(if ok { role as u8 } else { 0 });
    if role >= 3 {
        ok as u32
    } else {
        split as u32
    }
}

/// Intrare: `joc \t limbă \t sămânță`, apoi, de la a doua linie, programul unui automat.
/// Ieșire: `ok \t dovadă \t stare \t mutări`, sau `err \t linie` dacă programul nu se poate citi.
#[no_mangle]
pub extern "C" fn pa_arena() -> *const u8 {
    let text = input();
    let (head, program) = text.split_once('\n').unwrap_or((&text, ""));
    let mut h = head.split('\t');
    let (id, lang, seed) = (
        h.next().unwrap_or(""),
        h.next().unwrap_or("ro"),
        h.next().and_then(|t| t.parse().ok()).unwrap_or(0),
    );
    output(match polyarcade_catalog::arena::parse(program) {
        Err(line) => format!("err\t{line}"),
        Ok(rules) => polyarcade_catalog::arena::run(id, seed, lang, &rules)
            .and_then(|p| {
                let moves = p.log.iter().filter(|i| **i != Input::Tick).count();
                Some(format!(
                    "ok\t{}\t{}\t{moves}",
                    p.to_text(),
                    polyarcade_core::status_key(p.replay()?.status())
                ))
            })
            .unwrap_or_else(|| "err\t0".to_string()),
    })
}

/// Intrare: `joc \t limbă \t sămânță \t generație`, apoi programul părinte. Ieșire: câte un urmaș pe linie,
/// `stare \t mutări \t program` (liniile programului despărțite prin ` | `), sau `err \t linie`.
#[no_mangle]
pub extern "C" fn pa_breed() -> *const u8 {
    use polyarcade_catalog::arena;
    let text = input();
    let (head, program) = text.split_once('\n').unwrap_or((&text, ""));
    let mut h = head.split('\t');
    let (id, lang) = (h.next().unwrap_or(""), h.next().unwrap_or("ro"));
    let (seed, generation) = (
        h.next().and_then(|t| t.parse().ok()).unwrap_or(0),
        h.next().and_then(|t| t.parse().ok()).unwrap_or(0),
    );
    output(match arena::parse(program) {
        Err(line) => format!("err\t{line}"),
        Ok(rules) => arena::litter(id, seed, lang, &rules, generation, 4)
            .iter()
            .map(|(r, status, moves)| {
                format!(
                    "{}\t{moves}\t{}\n",
                    polyarcade_core::status_key(*status),
                    arena::print(r).replace('\n', " | ")
                )
            })
            .collect(),
    })
}

/// Jocurile care pot intra într-un lanț, câte un id pe linie, în ordinea în care le numără sămânța lanțului.
#[no_mangle]
pub extern "C" fn pa_chain_pool() -> *const u8 {
    output(polyarcade_catalog::chain::POOL.join("\n"))
}

/// Dovada partidei de până acum: joc, sămânță, limbă și toate intrările.
#[no_mangle]
pub extern "C" fn pa_proof() -> *const u8 {
    output(SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .map(|s| s.proof.to_text())
            .unwrap_or_default()
    }))
}

/// Intrare: o dovadă. O rejoacă și o face partida curentă.
/// Întoarce 0 dacă e invalidă, altfel 1 = în joc, 2 = câștigată, 3 = pierdută, 4 = încheiată.
#[no_mangle]
pub extern "C" fn pa_load() -> u32 {
    let Some(proof) = Proof::parse(&input()) else {
        return 0;
    };
    let Some(game) = proof.replay() else { return 0 };
    let code = status_code(game.status());
    ROLE.set(0);
    SESSION.with(|s| *s.borrow_mut() = Some(Session { proof, game }));
    GHOST.with(|g| *g.borrow_mut() = None);
    code
}

/// Intrare: o dovadă. O rejoacă fără să atingă partida curentă. Ieșire: `stare \t mutări` (fără pașii de timp),
/// sau gol dacă dovada nu se poate citi ori jocul nu există.
#[no_mangle]
pub extern "C" fn pa_verify() -> *const u8 {
    let checked = Proof::parse(&input()).and_then(|p| {
        let game = p.replay()?;
        let moves = p.log.iter().filter(|i| **i != Input::Tick).count();
        Some(format!(
            "{}\t{moves}",
            polyarcade_core::status_key(game.status())
        ))
    });
    output(checked.unwrap_or_default())
}

/// Intrare: `dovadă \t index`. Ieșire: aceeași dovadă, tăiată la primele `index` intrări, dacă partida
/// mai este în joc în acel punct; altfel gol. Din ea se reconstituie starea unui exercițiu.
#[no_mangle]
pub extern "C" fn pa_cut() -> *const u8 {
    let text = input();
    let cut = text.rsplit_once('\t').and_then(|(proof, at)| {
        let mut p = Proof::parse(proof)?;
        let at: usize = at.parse().ok()?;
        (at <= p.log.len()).then(|| p.log.truncate(at))?;
        (p.replay()?.status() == Status::Playing).then(|| p.to_text())
    });
    output(cut.unwrap_or_default())
}

/// Anulează ultima mutare (doar în jocurile pe ture). Întoarce 1 dacă a anulat ceva.
#[no_mangle]
pub extern "C" fn pa_undo() -> u32 {
    SESSION.with(|s| {
        let mut s = s.borrow_mut();
        let Some(s) = s.as_mut() else { return 0 };
        if s.game.tick_ms() > 0 || !replay::drop_last_move(&mut s.proof.log) {
            return 0;
        }
        s.game = s
            .proof
            .replay()
            .expect("o partidă înregistrată se poate rejuca");
        1
    })
}

/// Intrare: textul unei dovezi. Ieșire: portretul ei, `size`×`size` pixeli RGBA.
#[no_mangle]
pub extern "C" fn pa_portrait(size: u32) -> *const u8 {
    let pixels = fractal::portrait(input().as_bytes(), (size as usize).clamp(8, 512));
    OUT.with(|b| {
        *b.borrow_mut() = pixels;
        b.borrow().as_ptr()
    })
}

/// Gradul partidei curente, 1–10, sau 0 dacă jocul nu are unul.
#[no_mangle]
pub extern "C" fn pa_grade() -> u32 {
    SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .and_then(|s| analysis::grade(&s.proof.id, s.proof.seed, &s.proof.lang))
            .map_or(0, u32::from)
    })
}

/// Intrare: `joc \t limbă \t sămânță`. Gradul acelei partide, fără să atingă partida curentă (0 = fără grad).
#[no_mangle]
pub extern "C" fn pa_grade_of() -> u32 {
    let text = input();
    let mut p = text.split('\t');
    let (id, lang) = (p.next().unwrap_or(""), p.next().unwrap_or("ro"));
    p.next()
        .and_then(|t| t.parse().ok())
        .and_then(|seed| analysis::grade(id, seed, lang))
        .map_or(0, u32::from)
}

/// Punctul de cotitură al partidei curente: `index \t mutare \t înainte \t după \t x \t y`
/// (x, y = -1 fără indiciu), sau text gol dacă nu există.
#[no_mangle]
pub extern "C" fn pa_turning() -> *const u8 {
    output(SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .and_then(|s| analysis::turning_point(&s.proof))
            .map_or(String::new(), |t| {
                let (x, y) = t.better.map_or((-1, -1), |(x, y)| (x as i64, y as i64));
                format!(
                    "{}\t{}\t{}\t{}\t{x}\t{y}",
                    t.at, t.move_no, t.before, t.after
                )
            })
    }))
}

/// Adnotarea partidei curente, o linie pe mutare:
/// `index \t mutare \t înainte \t după \t semn \t x \t y \t ix \t iy` (−1 unde lipsește celula).
#[no_mangle]
pub extern "C" fn pa_annotate() -> *const u8 {
    output(SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .and_then(|s| analysis::annotate(&s.proof))
            .map_or(String::new(), |notes| {
                let cell = |c: Option<(usize, usize)>| {
                    c.map_or("-1\t-1".to_string(), |(x, y)| format!("{x}\t{y}"))
                };
                notes
                    .iter()
                    .map(|n| {
                        format!(
                            "{}\t{}\t{}\t{}\t{}\t{}\t{}\n",
                            n.at,
                            n.move_no,
                            n.before,
                            n.after,
                            n.mark,
                            cell(n.played),
                            cell(n.better)
                        )
                    })
                    .collect()
            })
    }))
}

/// Întoarce partida la starea de dinaintea intrării cu indexul `at`.
#[no_mangle]
pub extern "C" fn pa_rewind(at: u32) -> u32 {
    SESSION.with(|s| {
        let mut s = s.borrow_mut();
        let Some(s) = s.as_mut() else { return 0 };
        if at as usize > s.proof.log.len() {
            return 0;
        }
        s.proof.log.truncate(at as usize);
        s.game = s
            .proof
            .replay()
            .expect("o partidă înregistrată se poate rejuca");
        1
    })
}

/// Intrare: `re \t im \t jumătate de latură`. Ieșire: harta Mandelbrot, `size`×`size` pixeli RGBA.
#[no_mangle]
pub extern "C" fn pa_map(size: u32) -> *const u8 {
    let text = input();
    let mut nums = text.split('\t').map(|t| t.parse::<f64>().unwrap_or(0.0));
    let (re, im, half) = (
        nums.next().unwrap_or(-0.6),
        nums.next().unwrap_or(0.0),
        nums.next().unwrap_or(1.5),
    );
    let pixels = fractal::mandelbrot_image((re, im), half.max(1e-9), (size as usize).clamp(8, 512));
    OUT.with(|b| {
        *b.borrow_mut() = pixels;
        b.borrow().as_ptr()
    })
}

/// Indiciu pentru partida curentă: `1 << 16 | y << 8 | x`, sau 0 dacă jocul nu are unul acum.
/// Nu se înregistrează: un indiciu nu schimbă partida.
#[no_mangle]
pub extern "C" fn pa_hint() -> u32 {
    SESSION.with(|s| {
        let s = s.borrow();
        let Some(s) = s.as_ref() else { return 0 };
        if s.game.status() != Status::Playing {
            return 0;
        }
        if ROLE.get() >= 3 {
            return 0; // în Tăcere nu ajută nimeni
        }
        s.game
            .hint()
            .map_or(0, |(x, y)| 1 << 16 | (y as u32) << 8 | x as u32)
    })
}

/// Intrare: `re \t im \t limbă`. Ieșire: nivelul acelui punct al hărții,
/// `lume \t joc \t sămânță \t grad țintă \t grad măsurat` (gradul măsurat e 0 la jocurile fără grad).
#[no_mangle]
pub extern "C" fn pa_continent() -> *const u8 {
    let text = input();
    let mut p = text.split('\t');
    let mut num = || p.next().and_then(|t| t.parse::<f64>().ok()).unwrap_or(0.0);
    let (re, im) = (num(), num());
    let l = polyarcade_catalog::continents::level(re, im, p.next().unwrap_or("ro"));
    output(format!(
        "{}\t{}\t{}\t{}\t{}",
        l.world,
        l.id,
        l.seed,
        l.target,
        l.grade.unwrap_or(0)
    ))
}

/// Provocarea partidei curente: `fel \t parametru \t îndeplinită (0/1)`, sau gol dacă jocul nu are provocări.
#[no_mangle]
pub extern "C" fn pa_challenge() -> *const u8 {
    output(SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .and_then(|s| polyarcade_catalog::extras::challenge(&s.proof))
            .map_or(String::new(), |(c, met)| {
                let (kind, param) = c.code();
                format!("{kind}\t{param}\t{}", met as u8)
            })
    }))
}

/// Intrare: id-ul jocului. Sămânța locului: celula geografică (latitudine și longitudine × 200, rotunjite în jos) și ziua.
#[no_mangle]
pub extern "C" fn pa_place(lat_cell: i32, lon_cell: i32, day: u32) -> u32 {
    polyarcade_catalog::extras::place_seed(&input(), lat_cell, lon_cell, day) as u32
}

/// Intrare: `zi \t de-la \t câte`. Conjectura zilei și rezultatul căutării:
/// `joc \t limită \t sămânță-contraexemplu (-1 = niciunul) \t intrări (-1 = jucătorul automat nu câștigă)`.
#[no_mangle]
pub extern "C" fn pa_conjecture() -> *const u8 {
    let text = input();
    let mut p = text.split('\t').map(|t| t.parse::<u64>().unwrap_or(0));
    let (day, from, count) = (
        p.next().unwrap_or(0) as u32,
        p.next().unwrap_or(0),
        p.next().unwrap_or(0),
    );
    let c = polyarcade_catalog::conjecture::of_day(day);
    output(match c.search(from, count) {
        Some(w) => format!(
            "{}\t{}\t{w}\t{}",
            c.id,
            c.limit,
            c.refuted_by(w).flatten().map_or(-1, |n| n as i64)
        ),
        None => format!("{}\t{}\t-1\t-1", c.id, c.limit),
    })
}

/// Seiful: soluția partidei curente, dacă jocul are una singură și partida e câștigată; altfel gol.
#[no_mangle]
pub extern "C" fn pa_secret() -> *const u8 {
    output(SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .and_then(|s| s.game.secret())
            .unwrap_or_default()
    }))
}

/// Locurile cu nume de pe hartă: câte o linie `re \t im` pentru fiecare relicvă, în ordinea cheilor `relic0`…
#[no_mangle]
pub extern "C" fn pa_relics() -> *const u8 {
    output(
        polyarcade_core::fractal::RELICS
            .iter()
            .map(|(re, im)| format!("{re}\t{im}\n"))
            .collect(),
    )
}

/// Intrare: o dovadă. Ieșire: două cifre pentru fiecare mutare (fără pașii de timp): cum stă față de
/// indiciul de dinaintea ei (0 = fără indiciu, 1 = chiar indiciul, 2 = altceva) și cât de plină era tabla (0–9).
#[no_mangle]
pub extern "C" fn pa_harmony() -> *const u8 {
    let Some(proof) = Proof::parse(&input()) else {
        return output(String::new());
    };
    let Some(mut game) = polyarcade_catalog::create(&proof.id, proof.seed, &proof.lang) else {
        return output(String::new());
    };
    let mut s = String::new();
    for step in &proof.log {
        if *step != Input::Tick {
            let v = game.view();
            // Plină = celule cu ceva pe ele; fundalurile „gol” (0) și „stins” (8) nu se numără.
            let full = v
                .cells
                .iter()
                .filter(|c| !c.text.is_empty() || (c.bg != 0 && c.bg != 8))
                .count()
                * 9
                / v.cells.len().max(1);
            let kind = match (game.hint(), step) {
                (Some(h), Input::Click(x, y)) => 1 + (h != (*x, *y)) as u8,
                _ => 0, // fără indiciu, sau o tastă: nu se poate compara
            };
            s.push_str(&format!("{kind}{full}"));
        }
        replay::apply(game.as_mut(), step);
    }
    output(s)
}

/// „De ce merge”: prima linie e explicația, în limba partidei; a doua, celulele marcate, `x,y` despărțite prin spații.
/// Gol dacă jocul nu are o explicație.
#[no_mangle]
pub extern "C" fn pa_why() -> *const u8 {
    output(SESSION.with(|s| {
        let s = s.borrow();
        let Some((text, cells)) = s.as_ref().and_then(|s| {
            s.game
                .why()
                .map(|w| (i18n::render(&s.proof.lang, &w.0), w.1))
        }) else {
            return String::new();
        };
        format!(
            "{}\n{}",
            text.replace('\n', " "),
            cells
                .iter()
                .map(|(x, y)| format!("{x},{y}"))
                .collect::<Vec<_>>()
                .join(" ")
        )
    }))
}

/// Intrare: id-ul jocului. Întoarce sămânța zilei `day` (zile de la 1 ianuarie 1970, UTC).
#[no_mangle]
pub extern "C" fn pa_daily(day: u32) -> u32 {
    daily_seed(&input(), day) as u32
}

/// Intrare: o dovadă pentru același joc și aceeași sămânță ca partida curentă.
/// Fantoma pornește de la început și avansează odată cu pașii de timp ai partidei.
#[no_mangle]
pub extern "C" fn pa_ghost() -> u32 {
    let Some(proof) = Proof::parse(&input()) else {
        return 0;
    };
    let same = SESSION.with(|s| {
        s.borrow().as_ref().is_some_and(|s| {
            s.proof.id == proof.id && s.proof.seed == proof.seed && s.proof.log.is_empty()
        })
    });
    if !same {
        return 0;
    }
    let fresh = Proof {
        log: Vec::new(),
        ..proof.clone()
    };
    let Some(game) = fresh.replay() else { return 0 };
    GHOST.with(|g| {
        *g.borrow_mut() = Some(Ghost {
            game,
            log: proof.log,
            next: 0,
        })
    });
    1
}

/// Vederea fantomei, în același format; gol dacă nu există fantomă.
#[no_mangle]
pub extern "C" fn pa_ghost_view() -> *const u8 {
    let lang = SESSION.with(|s| {
        s.borrow()
            .as_ref()
            .map(|s| s.proof.lang.clone())
            .unwrap_or_default()
    });
    output(GHOST.with(|g| {
        g.borrow()
            .as_ref()
            .map(|g| view_text(g.game.as_ref(), &lang))
            .unwrap_or_default()
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use polyarcade_catalog::create;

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
