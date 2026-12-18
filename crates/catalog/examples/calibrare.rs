//! Măsoară ce grade (1–10) dau semințele fiecărui joc din lumile hărții. Rulare: cargo run --release -p polyarcade-catalog --example calibrare
use polyarcade_catalog::{analysis, continents};
fn main() {
    let n: u64 = std::env::args()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(40);
    for (w, games) in continents::WORLDS.iter().enumerate() {
        for id in games.iter() {
            let mut h = [0u32; 11];
            let mut ungraded = false;
            for s in 1..=n {
                match analysis::grade(id, s * 7919, "ro") {
                    Some(g) => h[g as usize] += 1,
                    None => {
                        ungraded = true;
                        break;
                    }
                }
            }
            if ungraded {
                println!("lumea {w} {id:28} fără grad");
                continue;
            }
            let hist: String = (1..=10)
                .map(|g| format!("{:>3}", h[g]))
                .collect::<Vec<_>>()
                .join("");
            println!("lumea {w} {id:28}{hist}   (grade 1..10)");
        }
    }
}
