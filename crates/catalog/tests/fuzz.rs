//! Probe adversare: intrări ostile pe fiecare joc din catalog. Nicio combinație nu are voie să dea panică,
//! iar vederea trebuie să rămână coerentă (w·h celule) după fiecare intrare.
use polyarcade_catalog::{create, GAMES};
use polyarcade_core::Rng;

const KEYS: &[&str] = &[
    "",
    " ",
    "a",
    "Z",
    "0",
    "9",
    "ArrowUp",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "Enter",
    "Escape",
    "Backspace",
    "Tab",
    "é",
    "😀",
    "\u{0}",
    "F1",
    "undo",
    "u",
    "z",
    "-",
    "+",
    "{}",
    "\n",
];
const BIG: &[usize] = &[
    0,
    1,
    2,
    7,
    15,
    63,
    255,
    1 << 16,
    1 << 31,
    usize::MAX / 2,
    usize::MAX,
];

#[test]
fn hostile_input_never_panics_or_breaks_the_view() {
    let mut rng = Rng::new(0xbad_c0de);
    for e in GAMES {
        for seed in [0u64, 42, u64::MAX] {
            for lang in ["en", "xx"] {
                let Some(mut g) = create(e.id, seed, lang) else {
                    panic!("{} nu se creează la sămânța {seed}", e.id)
                };
                for step in 0..(if cfg!(debug_assertions) { 40 } else { 200 }) {
                    match rng.below(10) {
                        0..=4 => {
                            let (w, h) = {
                                let v = g.view();
                                (v.w.max(1), v.h.max(1))
                            };
                            g.click(rng.below(w + 2), rng.below(h + 2))
                        }
                        5 => g.click(BIG[rng.below(BIG.len())], BIG[rng.below(BIG.len())]),
                        6 | 7 => g.key(KEYS[rng.below(KEYS.len())]),
                        _ => g.tick(),
                    }
                    let v = g.view();
                    assert_eq!(
                        v.cells.len(),
                        v.w * v.h,
                        "{} sămânța {seed} pasul {step}: {}×{} dar {} celule",
                        e.id,
                        v.w,
                        v.h,
                        v.cells.len()
                    );
                    let _ = (g.status(), g.hint(), g.why(), g.split(), g.secret());
                    if g.status() != polyarcade_core::Status::Playing && step > 50 {
                        break;
                    }
                }
            }
        }
    }
}
