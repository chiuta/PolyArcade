//! Lansator de terminal: `polyarcade [id-joc] [--seed N] [--lang ro|en]`.
//! `polyarcade check-update [--lang ro|en]` caută, numai la cerere, o versiune nouă.
mod update;

use polyarcade_catalog::{create, GAMES};
use polyarcade_core::{t, Status};
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut id, mut seed, mut lang) = (None, None, "ro".to_string());
    let (mut list, mut check_update) = (false, false);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--seed" => seed = it.next().and_then(|s| s.parse::<u64>().ok()),
            "--lang" => lang = it.next().cloned().unwrap_or(lang),
            "--list" => list = true,
            "check-update" => check_update = true,
            "--i18n-source" => {
                // Sursa traducerilor: fiecare cheie cu textul ei englezesc, apoi numele jocurilor.
                for (key, text) in polyarcade_core::i18n::english() {
                    println!("{key}\t{text}");
                }
                for g in polyarcade_catalog::GAMES {
                    println!("game.{}\t{}", g.id, g.name("en"));
                }
                return;
            }
            "--board" => {
                // Clasamentul din depozit: rejoacă toate fișierele `*.proof` din director.
                let dir = it.next().cloned().unwrap_or_else(|| "records".into());
                let mut files = Vec::new();
                let mut stack = vec![std::path::PathBuf::from(&dir)];
                while let Some(d) = stack.pop() {
                    let Ok(rd) = std::fs::read_dir(&d) else {
                        continue;
                    };
                    for e in rd.flatten() {
                        let p = e.path();
                        let Ok(kind) = e.file_type() else { continue };
                        if kind.is_symlink() {
                            continue; // nici legături simbolice (bucle, ieșiri din director)
                        } else if kind.is_dir() {
                            stack.push(p);
                        } else if p.extension().is_some_and(|x| x == "proof") {
                            let Ok(text) = std::fs::read_to_string(&p) else {
                                continue;
                            };
                            let rel = p.strip_prefix(&dir).unwrap_or(&p); // calea față de director: <joc>/<sămânță>/<nume>.proof
                            files.push((rel.to_string_lossy().into_owned(), text));
                        }
                    }
                }
                files.sort();
                match polyarcade_catalog::board::check(&files) {
                    Ok(r) => print!(
                        "{}",
                        polyarcade_catalog::board::table(&polyarcade_catalog::board::best(r))
                    ),
                    Err(bad) => {
                        for b in bad {
                            eprintln!("{b}");
                        }
                        std::process::exit(1);
                    }
                }
                return;
            }
            "--conjecture" => {
                // Conjectura zilei: `--conjecture [zi] [de-la] [câte]`; caută un contraexemplu.
                let day = it.next().and_then(|s| s.parse().ok()).unwrap_or_else(|| {
                    (std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map_or(0, |d| d.as_secs() / 86400)) as u32
                });
                let from = it
                    .next()
                    .and_then(|s| s.parse().ok())
                    .unwrap_or(polyarcade_catalog::conjecture::SAMPLE);
                let count = it.next().and_then(|s| s.parse().ok()).unwrap_or(300u64);
                let c = polyarcade_catalog::conjecture::of_day(day);
                println!(
                    "{}: pe orice sămânță, jucătorul automat câștigă în cel mult {} intrări",
                    c.id, c.limit
                );
                match c.search(from, count) {
                    Some(w) => println!("contraexemplu: sămânța {w} ({:?})", c.refuted_by(w).unwrap()),
                    None => println!("niciun contraexemplu în semințele {from}..{} (asta nu dovedește afirmația)", from + count),
                }
                return;
            }
            "--record" => {
                // Tipărește dovada unei partide câștigate de jucătorul automat: `--record joc sămânță`.
                let rid = it.next().cloned().unwrap_or_default();
                let rseed = it.next().and_then(|s| s.parse::<u64>().ok()).unwrap_or(1);
                match polyarcade_catalog::analysis::bot_proof(&rid, rseed, &lang) {
                    Some(p) => println!("{}", p.to_text()),
                    None => {
                        eprintln!("jucătorul automat nu câștigă {rid} cu sămânța {rseed}");
                        std::process::exit(1);
                    }
                }
                return;
            }
            "--verify" => {
                // Rejoacă o dovadă și spune cum s-a terminat partida de fapt.
                let text = it.next().cloned().unwrap_or_default();
                match polyarcade_catalog::Proof::parse(&text)
                    .and_then(|p| p.replay().map(|g| (p, g)))
                {
                    Some((p, g)) => {
                        let key = polyarcade_core::status_key(g.status());
                        println!(
                            "{}: {} · {} {} · {} ({} intrări)",
                            t(&p.lang, "proof_ok"),
                            p.id,
                            t(&p.lang, "seed"),
                            p.seed,
                            t(&p.lang, key),
                            p.log.len()
                        );
                    }
                    None => {
                        eprintln!("{}", t(&lang, "proof_bad"));
                        std::process::exit(1);
                    }
                }
                return;
            }
            other => id = Some(other.to_string()),
        }
    }
    if check_update {
        // Fără alte argumente: un `--offline` greșit plasat nu trebuie să ducă la o cerere în rețea.
        if let Some(extra) = id {
            eprintln!("check-update [--lang xx]: argument necunoscut: {extra}");
            std::process::exit(2);
        }
        std::process::exit(update::run(&lang));
    }
    if list {
        // După citirea tuturor argumentelor, ca `--list --lang hu` să țină cont de limbă.
        for e in GAMES {
            println!("{:<24} {:<4} {}", e.id, e.family, e.name(&lang));
        }
        return;
    }
    let seed = seed.unwrap_or_else(|| {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_secs())
            .unwrap_or(1)
    });
    let stdin = io::stdin();
    let mut lines = stdin.lock().lines();

    let id = match id {
        Some(id) => id,
        None => {
            println!("PolyArcade — {}", t(&lang, "choose"));
            for (i, e) in GAMES.iter().enumerate() {
                println!("  {}. {} ({})", i + 1, e.name(&lang), e.family);
            }
            print!("> ");
            io::stdout().flush().ok();
            let pick = lines.next().and_then(Result::ok).unwrap_or_default();
            match pick
                .trim()
                .parse::<usize>()
                .ok()
                .and_then(|n| GAMES.get(n.wrapping_sub(1)))
            {
                Some(e) => e.id.to_string(),
                None => return,
            }
        }
    };
    let Some(mut game) = create(&id, seed, &lang) else {
        eprintln!("Joc necunoscut: {id}. Vezi --list.");
        std::process::exit(2);
    };
    println!("{}: {seed}\n{}", t(&lang, "seed"), t(&lang, "help_term"));
    loop {
        let mut view = game.view();
        view.info = polyarcade_core::i18n::render(&lang, &view.info);
        print!("\n{}", view.to_text());
        if game.status() != Status::Playing {
            return println!("{}", t(&lang, polyarcade_core::status_key(game.status())));
        }
        print!("> ");
        io::stdout().flush().ok();
        let Some(Ok(line)) = lines.next() else { return };
        let parts: Vec<&str> = line.split_whitespace().collect();
        match parts.as_slice() {
            ["q"] => return,
            [x, y] => match (x.parse(), y.parse()) {
                (Ok(x), Ok(y)) => game.click(x, y),
                _ => game.key(parts[0]),
            },
            [k] => game.key(k),
            _ => {}
        }
        // În terminal, jocurile în timp real avansează un pas la fiecare linie.
        if game.tick_ms() > 0 {
            game.tick();
        }
    }
}
