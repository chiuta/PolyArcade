//! Arena automatelor: jucătorul nu joacă, ci scrie câteva reguli pentru un automat, iar automatul joacă partida.
//! Rezultatul este o dovadă obișnuită, deci oricine o poate verifica rejucând-o.
//!
//! O regulă pe linie; la fiecare pas se execută prima regulă care se aplică:
//!
//! ```text
//! until 3: cell 1 1      # doar în primii 3 pași
//! every 5: random        # din 5 în 5 pași
//! hint 80%               # indiciul jocului, de 4 ori din 5
//! key left               # o tastă
//! ```
//!
//! Cuvintele au și forme românești: `indiciu`, `intamplare`, `tasta`, `celula`, `pana`, `la`, `dupa`.
use crate::{create, Proof};
use polyarcade_core::{replay, replay::Input, Rng, Status};

#[derive(Debug, Clone, PartialEq)]
pub enum Act {
    /// Urmează indiciul jocului, cu probabilitatea dată în procente.
    Hint(u32),
    Random,
    Key(String),
    /// Celula (x, y), numărată de la 0.
    Cell(usize, usize),
}

#[derive(Debug, Clone, PartialEq)]
pub enum When {
    Always,
    Every(u32),
    Until(u32),
    After(u32),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Rule {
    pub when: When,
    pub act: Act,
}

/// Cel mult atâtea acțiuni într-o partidă de automat.
pub const LIMIT: u32 = 600;

/// Citește un program. La eroare întoarce numărul liniei (de la 1) care nu a fost înțeleasă.
pub fn parse(src: &str) -> Result<Vec<Rule>, usize> {
    let mut rules = Vec::new();
    for (n, line) in src.lines().enumerate() {
        let line = line.split('#').next().unwrap_or("").trim().to_lowercase();
        if line.is_empty() {
            continue;
        }
        let (when, rest) = match line.split_once(':') {
            Some((cond, rest)) => {
                let mut w = cond.split_whitespace();
                let (word, num) = (w.next().ok_or(n + 1)?, w.next().and_then(|t| t.parse::<u32>().ok()).ok_or(n + 1)?);
                let when = match word {
                    "every" | "la" if num > 0 => When::Every(num),
                    "until" | "pana" | "până" => When::Until(num),
                    "after" | "dupa" | "după" => When::After(num),
                    _ => return Err(n + 1),
                };
                (when, rest.trim().to_string())
            }
            None => (When::Always, line.clone()),
        };
        let w: Vec<&str> = rest.split_whitespace().collect();
        let act = match w.as_slice() {
            ["hint"] | ["indiciu"] => Act::Hint(100),
            ["hint", p] | ["indiciu", p] => Act::Hint(p.trim_end_matches('%').parse().ok().filter(|&p| p <= 100).ok_or(n + 1)?),
            ["random"] | ["intamplare"] | ["întâmplare"] => Act::Random,
            ["key", k] | ["tasta", k] => Act::Key(k.to_string()),
            ["cell", x, y] | ["celula", x, y] => {
                let at = |t: &str| t.parse::<usize>().ok().filter(|&v| v >= 1).map(|v| v - 1).ok_or(n + 1);
                Act::Cell(at(x)?, at(y)?)
            }
            _ => return Err(n + 1),
        };
        rules.push(Rule { when, act });
    }
    if rules.is_empty() { Err(1) } else { Ok(rules) }
}

/// Joacă o partidă întreagă după reguli. Aceleași reguli și aceeași sămânță dau mereu aceeași dovadă.
pub fn run(id: &str, seed: u64, lang: &str, rules: &[Rule]) -> Option<Proof> {
    let mut game = create(id, seed, lang)?;
    let mut rng = Rng::new(seed ^ 0x6172_656e_61);
    let mut proof = Proof { id: id.to_string(), seed, lang: lang.to_string(), log: Vec::new() };
    let realtime = game.tick_ms() > 0;
    for step in 0..LIMIT {
        if game.status() != Status::Playing {
            break;
        }
        let hint = game.hint();
        let mut chosen = None;
        for r in rules {
            let on = match r.when {
                When::Always => true,
                When::Every(k) => step % k == 0,
                When::Until(k) => step < k,
                When::After(k) => step >= k,
            };
            if !on {
                continue;
            }
            chosen = match &r.act {
                Act::Hint(p) => hint.filter(|_| (rng.below(100) as u32) < *p).map(|(x, y)| Input::Click(x, y)),
                Act::Random => {
                    let v = game.view();
                    Some(Input::Click(rng.below(v.w), rng.below(v.h)))
                }
                Act::Key(k) => Some(Input::Key(k.clone())),
                Act::Cell(x, y) => Some(Input::Click(*x, *y)),
            };
            if chosen.is_some() {
                break;
            }
        }
        match chosen {
            Some(input) => {
                replay::apply(game.as_mut(), &input);
                proof.log.push(input);
            }
            None if !realtime => break, // nicio regulă nu se aplică: automatul s-a oprit
            None => {}
        }
        if realtime {
            replay::apply(game.as_mut(), &Input::Tick);
            proof.log.push(Input::Tick);
        }
    }
    Some(proof)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_parse_in_both_vocabularies() {
        let a = parse("until 3: cell 1 2\nevery 5: random  # comentariu\n\nhint 80%\nkey left").unwrap();
        let b = parse("pana 3: celula 1 2\nla 5: intamplare\nindiciu 80\ntasta left").unwrap();
        assert_eq!(a, b);
        assert_eq!(a[0], Rule { when: When::Until(3), act: Act::Cell(0, 1) });
        assert_eq!(parse("hint\nzboara"), Err(2));
        assert_eq!(parse("every 0: hint"), Err(1));
        assert_eq!(parse("cell 0 1"), Err(1));
        assert_eq!(parse("hint 140%"), Err(1));
        assert_eq!(parse("# doar comentarii"), Err(1));
    }

    #[test]
    fn a_hint_follower_wins_and_its_proof_replays() {
        let rules = parse("hint").unwrap();
        let proof = run("stinge-luminile", 7, "ro", &rules).unwrap();
        assert_eq!(proof.replay().unwrap().status(), Status::Won);
        assert_eq!(run("stinge-luminile", 7, "ro", &rules).unwrap().to_text(), proof.to_text(), "determinist");
        let reparsed = Proof::parse(&proof.to_text()).unwrap();
        assert_eq!(reparsed.replay().unwrap().status(), Status::Won);
    }

    #[test]
    fn worse_rules_do_worse_and_everything_stops() {
        let (good, sloppy) = (parse("hint").unwrap(), parse("hint 60%\nrandom").unwrap());
        let moves = |r: &[Rule]| run("stinge-luminile", 7, "ro", r).unwrap().log.len();
        assert!(moves(&good) < moves(&sloppy));
        // Un automat care nu are ce face se oprește; unul într-un joc în timp real joacă până la capăt sau la limită.
        assert_eq!(run("stinge-luminile", 7, "ro", &parse("until 2: cell 1 1").unwrap()).unwrap().log.len(), 2);
        let snake = run("sarpele", 7, "ro", &parse("every 7: key up\nevery 5: key left").unwrap()).unwrap();
        assert!(snake.log.len() as u32 <= 2 * LIMIT && snake.log.contains(&Input::Tick));
        assert!(run("nu-exista", 1, "ro", &good).is_none());
    }
}
