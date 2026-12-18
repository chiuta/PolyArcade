//! Clasamentul din depozit: fiecare record este un fișier `records/<joc>/<sămânță>/<nume>.proof`
//! cu o singură dovadă. Programul rejoacă fiecare dovadă; cine o falsifică nu trece de verificare.
use crate::Proof;
use polyarcade_core::Status;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Record {
    pub id: String,
    pub seed: u64,
    pub who: String,
    /// Numărul de intrări din dovadă (clicuri, taste, pași de timp): mai puține = mai bine.
    pub moves: usize,
    pub path: String,
}

/// Verifică fișierele (cale, conținut). Întoarce recordurile valide sau lista tuturor problemelor.
pub fn check(files: &[(String, String)]) -> Result<Vec<Record>, Vec<String>> {
    let (mut out, mut bad) = (Vec::new(), Vec::new());
    for (path, text) in files {
        let norm = path.replace('\\', "/");
        let parts: Vec<&str> = norm.rsplit('/').take(3).collect(); // nume, sămânță, joc
        let hostile = norm.starts_with('/')
            || norm
                .split('/')
                .any(|c| c.is_empty() || c == "." || c == "..")
            || norm.contains(':');
        if hostile || parts.len() < 3 || !parts[0].ends_with(".proof") {
            bad.push(format!(
                "{path}: calea trebuie să fie records/<joc>/<sămânță>/<nume>.proof"
            ));
            continue;
        }
        let who = parts[0].trim_end_matches(".proof").to_string();
        let Some(p) = Proof::parse(text) else {
            bad.push(format!("{path}: dovadă ilizibilă"));
            continue;
        };
        if p.id != parts[2] || p.seed.to_string() != parts[1] {
            bad.push(format!(
                "{path}: calea spune {}/{}, dovada spune {}/{}",
                parts[2], parts[1], p.id, p.seed
            ));
            continue;
        }
        match p.replay() {
            Some(g) if g.status() == Status::Won => out.push(Record {
                id: p.id,
                seed: p.seed,
                who,
                moves: p.log.len(),
                path: norm,
            }),
            Some(_) => bad.push(format!("{path}: rejucată, partida nu este câștigată")),
            None => bad.push(format!("{path}: nu se poate rejuca")),
        }
    }
    if bad.is_empty() {
        Ok(out)
    } else {
        Err(bad)
    }
}

/// Cel mai bun record pentru fiecare pereche (joc, sămânță); la egalitate câștigă numele mai vechi alfabetic.
pub fn best(mut records: Vec<Record>) -> Vec<Record> {
    records.sort_by(|a, b| (&a.id, a.seed, a.moves, &a.who).cmp(&(&b.id, b.seed, b.moves, &b.who)));
    records.dedup_by(|b, a| a.id == b.id && a.seed == b.seed);
    records
}

pub fn table(records: &[Record]) -> String {
    let mut s = String::from("| Joc | Sămânță | Intrări | Cine |\n|---|---|---|---|\n");
    for r in records {
        s += &format!("| {} | {} | {} | {} |\n", r.id, r.seed, r.moves, r.who);
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{analysis, GAMES};

    fn winning(id: &str, seed: u64) -> Option<Proof> {
        analysis::bot_proof(id, seed, "ro")
    }

    #[test]
    fn real_wins_pass_forgeries_and_wrong_paths_fail() {
        let (id, seed) = ("arheologul", 7);
        let p = winning(id, seed).expect("botul câștigă");
        let ok = vec![(format!("records/{id}/{seed}/ana.proof"), p.to_text())];
        let recs = check(&ok).unwrap();
        assert_eq!(recs.len(), 1);
        assert_eq!(best(recs.clone()), recs);
        let wrong_path = vec![(format!("records/{id}/{}/ana.proof", seed + 1), p.to_text())];
        assert!(check(&wrong_path).is_err());
        let mut cut = p.clone();
        cut.log.truncate(1);
        assert!(check(&[(format!("records/{id}/{seed}/x.proof"), cut.to_text())]).is_err());
        assert!(check(&[("records/ceva.txt".into(), "PA1".into())]).is_err());
        assert!(GAMES.iter().any(|e| e.id == id));
    }

    #[test]
    fn best_keeps_the_shortest_per_game_and_seed() {
        let r = |who: &str, moves| Record {
            id: "a".into(),
            seed: 1,
            who: who.into(),
            moves,
            path: String::new(),
        };
        let b = best(vec![r("lent", 9), r("rapid", 3), r("mediu", 5)]);
        assert_eq!(b.len(), 1);
        assert_eq!(b[0].who, "rapid");
    }
}
