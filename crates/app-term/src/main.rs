//! Lansator de terminal: `polyarcade [id-joc] [--seed N] [--lang ro|en]`.
use polyarcade_catalog::{create, GAMES};
use polyarcade_core::{t, Status};
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut id, mut seed, mut lang) = (None, None, "ro".to_string());
    let mut list = false;
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--seed" => seed = it.next().and_then(|s| s.parse::<u64>().ok()),
            "--lang" => lang = it.next().cloned().unwrap_or(lang),
            "--list" => list = true,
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
            "--verify" => {
                // Rejoacă o dovadă și spune cum s-a terminat partida de fapt.
                let text = it.next().cloned().unwrap_or_default();
                match polyarcade_catalog::Proof::parse(&text).and_then(|p| p.replay().map(|g| (p, g))) {
                    Some((p, g)) => {
                        let key = polyarcade_core::status_key(g.status());
                        println!("{}: {} · {} {} · {} ({} intrări)", t(&p.lang, "proof_ok"), p.id, t(&p.lang, "seed"), p.seed, t(&p.lang, key), p.log.len());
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
            match pick.trim().parse::<usize>().ok().and_then(|n| GAMES.get(n.wrapping_sub(1))) {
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
