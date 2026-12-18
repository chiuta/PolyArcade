//! Înregistrarea și rejucarea unei partide.
//!
//! Jocurile sunt deterministe, deci o partidă întreagă este sămânța plus lista
//! de intrări. Lista se scrie compact, ca text care încape într-o adresă web:
//!
//! * `cXY`  — clic pe celula (X, Y), cu coordonatele în baza 36;
//! * `aL` `aR` `aU` `aD` — săgeți;
//! * `kC`   — tasta cu un singur caracter C;
//! * `w…;`  — orice altă comandă, în clar;
//! * `tN.`  — N pași de timp la rând.
use crate::Game;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Input {
    Click(usize, usize),
    Key(String),
    Tick,
}

pub fn apply(game: &mut dyn Game, input: &Input) {
    match input {
        Input::Click(x, y) => game.click(*x, *y),
        Input::Key(k) => game.key(k),
        Input::Tick => game.tick(),
    }
}

/// Limită de siguranță la decodare: o dovadă nu poate cere mai mulți pași de atât.
pub const MAX_STEPS: usize = 200_000;

const DIGITS: &[u8; 36] = b"0123456789abcdefghijklmnopqrstuvwxyz";
const ARROWS: [(&str, char); 4] = [("left", 'L'), ("right", 'R'), ("up", 'U'), ("down", 'D')];

pub fn encode(log: &[Input]) -> String {
    let mut out = String::new();
    let mut ticks = 0usize;
    let flush = |out: &mut String, ticks: &mut usize| {
        if *ticks > 0 {
            out.push_str(&format!("t{ticks}."));
            *ticks = 0;
        }
    };
    for input in log {
        match input {
            Input::Tick => ticks += 1,
            Input::Click(x, y) => {
                flush(&mut out, &mut ticks);
                // Un clic în afara grilei nu schimbă nimic în niciun joc, deci poate lipsi.
                if *x < 36 && *y < 36 {
                    out.push('c');
                    out.push(DIGITS[*x] as char);
                    out.push(DIGITS[*y] as char);
                }
            }
            Input::Key(k) => {
                flush(&mut out, &mut ticks);
                let mut chars = k.chars();
                if let Some(&(_, letter)) = ARROWS.iter().find(|(name, _)| name == k) {
                    out.push('a');
                    out.push(letter);
                } else if let (Some(c), None) = (chars.next(), chars.next()) {
                    out.push('k');
                    out.push(c);
                } else if !k.contains(';') {
                    out.push_str(&format!("w{k};"));
                }
            }
        }
    }
    flush(&mut out, &mut ticks);
    out
}

pub fn decode(text: &str) -> Option<Vec<Input>> {
    let mut log = Vec::new();
    let mut chars = text.chars();
    while let Some(tag) = chars.next() {
        match tag {
            'c' => {
                let x = chars.next()?.to_digit(36)? as usize;
                let y = chars.next()?.to_digit(36)? as usize;
                log.push(Input::Click(x, y));
            }
            'a' => {
                let letter = chars.next()?;
                let (name, _) = ARROWS.iter().find(|(_, l)| *l == letter)?;
                log.push(Input::Key(name.to_string()));
            }
            'k' => log.push(Input::Key(chars.next()?.to_string())),
            'w' => {
                let word: String = chars.by_ref().take_while(|&c| c != ';').collect();
                log.push(Input::Key(word));
            }
            't' => {
                let digits: String = chars.by_ref().take_while(|&c| c != '.').collect();
                let n: usize = digits.parse().ok()?;
                if n == 0 || log.len() + n > MAX_STEPS {
                    return None;
                }
                log.extend(std::iter::repeat(Input::Tick).take(n));
            }
            _ => return None,
        }
        if log.len() > MAX_STEPS {
            return None;
        }
    }
    Some(log)
}

/// Scoate ultima mutare a jucătorului (și pașii de timp de după ea). Întoarce false dacă nu există.
pub fn drop_last_move(log: &mut Vec<Input>) -> bool {
    match log.iter().rposition(|i| *i != Input::Tick) {
        Some(at) => {
            log.truncate(at);
            true
        }
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip() {
        let log = vec![
            Input::Click(0, 0),
            Input::Click(16, 35),
            Input::Tick,
            Input::Tick,
            Input::Tick,
            Input::Key("left".into()),
            Input::Key("5".into()),
            Input::Key("Ș".into()),
            Input::Key("zz".into()),
            Input::Key(String::new()),
            Input::Tick,
        ];
        let text = encode(&log);
        assert_eq!(text, "c00cgzt3.aLk5kȘwzz;w;t1.");
        assert_eq!(decode(&text), Some(log));
        assert_eq!(decode(""), Some(vec![]));
    }

    #[test]
    fn malformed_proofs_are_rejected() {
        for bad in [
            "x",
            "c0",
            "c0!",
            "aX",
            "k",
            "t0.",
            "t.",
            "tabc.",
            "t999999999.",
        ] {
            assert_eq!(decode(bad), None, "{bad}");
        }
        // Clicurile în afara grilei se pierd la scriere, fără să strice restul.
        assert_eq!(encode(&[Input::Click(99, 0), Input::Tick]), "t1.");
    }

    #[test]
    fn undo_removes_one_move_and_its_ticks() {
        let mut log = vec![
            Input::Click(1, 1),
            Input::Tick,
            Input::Key("up".into()),
            Input::Tick,
            Input::Tick,
        ];
        assert!(drop_last_move(&mut log));
        assert_eq!(log, vec![Input::Click(1, 1), Input::Tick]);
        assert!(drop_last_move(&mut log));
        assert!(log.is_empty());
        assert!(!drop_last_move(&mut log));
    }
}
