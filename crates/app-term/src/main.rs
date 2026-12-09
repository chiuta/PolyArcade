//! Lansator de terminal: `polyarcade [id-joc] [--seed N] [--lang ro|en]`.
use polyarcade_catalog::{create, GAMES};
use polyarcade_core::{t, Status};
use std::io::{self, BufRead, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (mut id, mut seed, mut lang) = (None, None, "ro".to_string());
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "--seed" => seed = it.next().and_then(|s| s.parse::<u64>().ok()),
            "--lang" => lang = it.next().cloned().unwrap_or(lang),
            "--list" => {
                for e in GAMES {
                    println!("{:<22} {:<4} {}", e.id, e.family, if lang == "ro" { e.ro } else { e.en });
                }
                return;
            }
            other => id = Some(other.to_string()),
        }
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
                println!("  {}. {} ({})", i + 1, if lang == "ro" { e.ro } else { e.en }, e.family);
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
        print!("\n{}", game.view().to_text());
        match game.status() {
            Status::Won => return println!("{}", t(&lang, "won")),
            Status::Lost => return println!("{}", t(&lang, "lost")),
            Status::Playing => {}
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
