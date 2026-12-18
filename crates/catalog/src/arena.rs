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
                let (word, num) = (
                    w.next().ok_or(n + 1)?,
                    w.next().and_then(|t| t.parse::<u32>().ok()).ok_or(n + 1)?,
                );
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
            ["hint", p] | ["indiciu", p] => Act::Hint(
                p.trim_end_matches('%')
                    .parse()
                    .ok()
                    .filter(|&p| p <= 100)
                    .ok_or(n + 1)?,
            ),
            ["random"] | ["intamplare"] | ["întâmplare"] => Act::Random,
            ["key", k] | ["tasta", k] => Act::Key(k.to_string()),
            ["cell", x, y] | ["celula", x, y] => {
                let at = |t: &str| {
                    t.parse::<usize>()
                        .ok()
                        .filter(|&v| v >= 1)
                        .map(|v| v - 1)
                        .ok_or(n + 1)
                };
                Act::Cell(at(x)?, at(y)?)
            }
            _ => return Err(n + 1),
        };
        rules.push(Rule { when, act });
    }
    if rules.is_empty() {
        Err(1)
    } else {
        Ok(rules)
    }
}

/// Joacă o partidă întreagă după reguli. Aceleași reguli și aceeași sămânță dau mereu aceeași dovadă.
pub fn run(id: &str, seed: u64, lang: &str, rules: &[Rule]) -> Option<Proof> {
    let mut game = create(id, seed, lang)?;
    let mut rng = Rng::new(seed ^ 0x0061_7265_6e61);
    let mut proof = Proof {
        id: id.to_string(),
        seed,
        lang: lang.to_string(),
        log: Vec::new(),
    };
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
                Act::Hint(p) => hint
                    .filter(|_| (rng.below(100) as u32) < *p)
                    .map(|(x, y)| Input::Click(x, y)),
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

/// Programul scris înapoi ca text, în vocabularul englezesc; `parse(&print(r)) == r`.
pub fn print(rules: &[Rule]) -> String {
    rules
        .iter()
        .map(|r| {
            let when = match r.when {
                When::Always => String::new(),
                When::Every(k) => format!("every {k}: "),
                When::Until(k) => format!("until {k}: "),
                When::After(k) => format!("after {k}: "),
            };
            let act = match &r.act {
                Act::Hint(100) => "hint".to_string(),
                Act::Hint(p) => format!("hint {p}%"),
                Act::Random => "random".to_string(),
                Act::Key(k) => format!("key {k}"),
                Act::Cell(x, y) => format!("cell {} {}", x + 1, y + 1),
            };
            when + &act
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Un urmaș: programul părintelui cu una până la trei mutații (o regulă schimbată, adăugată, scoasă sau mutată).
pub fn mutate(parent: &[Rule], rng: &mut Rng, w: usize, h: usize) -> Vec<Rule> {
    let mut child = parent.to_vec();
    let fresh = |rng: &mut Rng| Rule {
        when: match rng.below(5) {
            0 => When::Every(2 + rng.below(6) as u32),
            1 => When::Until(1 + rng.below(12) as u32),
            2 => When::After(1 + rng.below(12) as u32),
            _ => When::Always,
        },
        act: match rng.below(4) {
            0 => Act::Random,
            1 => Act::Cell(rng.below(w.max(1)), rng.below(h.max(1))),
            _ => Act::Hint(40 + 20 * rng.below(4) as u32),
        },
    };
    for _ in 0..1 + rng.below(3) {
        let at = rng.below(child.len().max(1));
        match rng.below(4) {
            0 => child.insert(at.min(child.len()), fresh(rng)),
            1 if child.len() > 1 => {
                child.remove(at);
            }
            2 if child.len() > 1 => {
                let other = rng.below(child.len());
                child.swap(at, other);
            }
            _ => {
                if let Some(Act::Hint(p)) = child.get_mut(at).map(|r| &mut r.act) {
                    *p = if rng.below(2) == 0 {
                        (*p + 20).min(100)
                    } else {
                        p.saturating_sub(20).max(20)
                    };
                } else if !child.is_empty() {
                    child[at] = fresh(rng);
                }
            }
        }
    }
    child.truncate(8);
    child
}

/// O generație: `count` urmași ai programului, fiecare jucat pe aceeași partidă. Aceeași generație dă aceiași urmași.
pub fn litter(
    id: &str,
    seed: u64,
    lang: &str,
    parent: &[Rule],
    generation: u32,
    count: usize,
) -> Vec<(Vec<Rule>, Status, usize)> {
    let Some(game) = create(id, seed, lang) else {
        return Vec::new();
    };
    let v = game.view();
    let stamp = print(parent)
        .bytes()
        .fold(0xcbf2_9ce4_8422_2325u64, |h, b| {
            (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3)
        });
    (0..count)
        .filter_map(|k| {
            let mut rng = Rng::new(stamp ^ ((generation as u64) << 32) ^ k as u64);
            let child = mutate(parent, &mut rng, v.w, v.h);
            let proof = run(id, seed, lang, &child)?;
            let moves = proof.log.iter().filter(|i| **i != Input::Tick).count();
            Some((child, proof.replay()?.status(), moves))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn programs_print_back_and_offspring_are_valid_and_varied() {
        let parent = parse("until 3: cell 1 2\nevery 5: random\nhint 80%\nkey left").unwrap();
        assert_eq!(parse(&print(&parent)).unwrap(), parent);
        let kids = litter("stinge-luminile", 7, "ro", &parent, 1, 6);
        assert_eq!(kids.len(), 6);
        let texts: std::collections::HashSet<String> = kids.iter().map(|k| print(&k.0)).collect();
        assert!(texts.len() >= 4, "urmașii trebuie să difere între ei");
        for (rules, _, _) in &kids {
            assert!(!rules.is_empty() && rules.len() <= 8);
            assert_eq!(
                &parse(&print(rules)).unwrap(),
                rules,
                "orice urmaș e un program valid"
            );
        }
        assert_eq!(
            litter("stinge-luminile", 7, "ro", &parent, 1, 6)
                .iter()
                .map(|k| print(&k.0))
                .collect::<Vec<_>>(),
            kids.iter().map(|k| print(&k.0)).collect::<Vec<_>>()
        );
        assert_ne!(
            print(&litter("stinge-luminile", 7, "ro", &parent, 2, 1)[0].0),
            print(&kids[0].0)
        );
    }

    #[test]
    fn selection_over_generations_improves_a_bad_program() {
        // Pornim de la un program slab și păstrăm, în fiecare generație, cel mai bun urmaș (cum ar alege un crescător).
        let score = |s: Status, m: usize| (s != Status::Won, m);
        let mut best = parse("random").unwrap();
        let first = run("stinge-luminile", 7, "ro", &best).unwrap();
        let mut best_score = score(first.replay().unwrap().status(), first.log.len());
        for generation in 0..12 {
            for (rules, status, moves) in litter("stinge-luminile", 7, "ro", &best, generation, 6) {
                if score(status, moves) < best_score {
                    best_score = score(status, moves);
                    best = rules;
                }
            }
        }
        assert!(
            !best_score.0,
            "după 12 generații selecția ajunge la un program care câștigă: {}",
            print(&best)
        );
    }

    #[test]
    fn programs_parse_in_both_vocabularies() {
        let a = parse("until 3: cell 1 2\nevery 5: random  # comentariu\n\nhint 80%\nkey left")
            .unwrap();
        let b = parse("pana 3: celula 1 2\nla 5: intamplare\nindiciu 80\ntasta left").unwrap();
        assert_eq!(a, b);
        assert_eq!(
            a[0],
            Rule {
                when: When::Until(3),
                act: Act::Cell(0, 1)
            }
        );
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
        assert_eq!(
            run("stinge-luminile", 7, "ro", &rules).unwrap().to_text(),
            proof.to_text(),
            "determinist"
        );
        let reparsed = Proof::parse(&proof.to_text()).unwrap();
        assert_eq!(reparsed.replay().unwrap().status(), Status::Won);
    }

    #[test]
    fn worse_rules_do_worse_and_everything_stops() {
        let (good, sloppy) = (parse("hint").unwrap(), parse("hint 60%\nrandom").unwrap());
        let moves = |r: &[Rule]| run("stinge-luminile", 7, "ro", r).unwrap().log.len();
        assert!(moves(&good) < moves(&sloppy));
        // Un automat care nu are ce face se oprește; unul într-un joc în timp real joacă până la capăt sau la limită.
        assert_eq!(
            run(
                "stinge-luminile",
                7,
                "ro",
                &parse("until 2: cell 1 1").unwrap()
            )
            .unwrap()
            .log
            .len(),
            2
        );
        let snake = run(
            "sarpele",
            7,
            "ro",
            &parse("every 7: key up\nevery 5: key left").unwrap(),
        )
        .unwrap();
        assert!(snake.log.len() as u32 <= 2 * LIMIT && snake.log.contains(&Input::Tick));
        assert!(run("nu-exista", 1, "ro", &good).is_none());
    }
}
