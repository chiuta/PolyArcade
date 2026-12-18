//! Probe adversare pe dovezi: text ostil nu are voie să dea panică, iar o dovadă acceptată trebuie să se reia de-a pururi la fel.
use polyarcade_catalog::{board, create, Proof, GAMES};
use polyarcade_core::{replay, Rng};

fn junk(rng: &mut Rng) -> String {
    const PIECES: &[&str] = &[
        "PA1",
        "~",
        "c",
        "k",
        "t",
        "0",
        "9",
        "99999999999999999999",
        "-1",
        "ro",
        "xx",
        "perechi-de-piese",
        "arheologul",
        "",
        " ",
        "\n",
        "é",
        "😀",
        "c0",
        "c1",
        "c255",
        "kA",
        "kEnter",
        "t",
        "tt",
        "c4294967295",
        "c18446744073709551615",
        "z",
        "~~",
        "~~~~~~",
        "\t",
    ];
    let n = rng.below(14);
    (0..n).map(|_| PIECES[rng.below(PIECES.len())]).collect()
}

#[test]
fn garbage_text_is_rejected_without_panic() {
    let mut rng = Rng::new(7);
    for _ in 0..20000 {
        let t = junk(&mut rng);
        let _ = replay::decode(&t);
        if let Some(p) = Proof::parse(&t) {
            let _ = p.replay();
        }
        let id = GAMES[rng.below(GAMES.len())].id;
        let _ = Proof::parse(&format!(
            "PA1~{id}~{}~ro~{}",
            rng.next_u64(),
            junk(&mut rng)
        ));
    }
}

#[test]
fn accepted_proofs_replay_the_same_and_are_stable_in_text() {
    let mut rng = Rng::new(9);
    for e in GAMES.iter().take(12) {
        for _ in 0..4 {
            let seed = rng.next_u64() >> 20;
            let Some(mut g) = create(e.id, seed, "en") else {
                continue;
            };
            let mut log = Vec::new();
            for _ in 0..40 {
                let (w, h) = {
                    let v = g.view();
                    (v.w.max(1), v.h.max(1))
                };
                let i = replay::Input::Click(rng.below(w), rng.below(h));
                replay::apply(g.as_mut(), &i);
                log.push(i);
            }
            let proof = Proof {
                id: e.id.into(),
                seed,
                lang: "en".into(),
                log,
            };
            let text = proof.to_text();
            let back =
                Proof::parse(&text).unwrap_or_else(|| panic!("{} nu se recitește: {text}", e.id));
            assert_eq!(back.to_text(), text, "{}", e.id);
            let a = back.replay().map(|g| {
                g.view()
                    .cells
                    .iter()
                    .map(|c| (c.bg, c.text.clone()))
                    .collect::<Vec<_>>()
            });
            let b = proof.replay().map(|g| {
                g.view()
                    .cells
                    .iter()
                    .map(|c| (c.bg, c.text.clone()))
                    .collect::<Vec<_>>()
            });
            assert_eq!(a, b, "{} se reia diferit", e.id);
        }
    }
}

#[test]
fn board_rejects_forged_records() {
    let honest =
        std::fs::read_to_string("../../records/arheologul/7/automat.proof").unwrap_or_default();
    assert!(!honest.is_empty(), "lipsește recordul de probă");
    let ok = |path: &str, text: &str| board::check(&[(path.to_string(), text.to_string())]).is_ok();
    assert!(ok("records/arheologul/7/automat.proof", &honest));
    assert!(
        !ok("records/arheologul/8/automat.proof", &honest),
        "sămânță nepotrivită"
    );
    assert!(
        !ok("records/sudoku/7/automat.proof", &honest),
        "joc nepotrivit"
    );
    assert!(
        !ok("records/arheologul/7/../../etc/x.proof", &honest),
        "urcare prin .."
    );
    assert!(
        !ok("/records/arheologul/7/automat.proof", &honest),
        "cale absolută"
    );
    assert!(
        !ok(
            "records/arheologul/7/automat.proof",
            &honest.replacen('c', "k", 1)
        ),
        "dovadă modificată"
    );
    assert!(
        !ok(
            "records/arheologul/7/automat.proof",
            &honest[..honest.len() / 2]
        ),
        "dovadă tăiată"
    );
}
