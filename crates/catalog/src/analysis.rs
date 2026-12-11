//! Măsurători făcute de jucători automați: gradul unei partide și punctul ei de cotitură.
//!
//! Jucătorul automat urmează indiciile jocului, dar „scapă” din când în când o mutare la
//! întâmplare. Cât de des mai câștigă așa spune cât de iertătoare e partida.
use crate::{create, Proof};
use polyarcade_core::{replay, Game, Rng, Status};

const STEP_CAP: usize = 4000;

/// Joacă partida până la capăt. `slip` = din o mie de mutări, câte sunt la întâmplare.
fn autoplay(game: &mut dyn Game, rng: &mut Rng, slip: usize) -> Status {
    autoplay_seeing(game, rng, slip).0
}

/// La fel, dar spune și dacă jocul a dat vreodată un indiciu.
fn autoplay_seeing(game: &mut dyn Game, rng: &mut Rng, slip: usize) -> (Status, bool) {
    let (mut steps, mut hinted) = (0, false);
    while game.status() == Status::Playing && steps < STEP_CAP {
        let hint = game.hint();
        hinted |= hint.is_some();
        match hint {
            Some((x, y)) if rng.below(1000) >= slip => game.click(x, y),
            None if game.tick_ms() > 0 => {} // nimic de făcut acum: trece timpul
            _ => {
                let v = game.view();
                game.click(rng.below(v.w), rng.below(v.h));
            }
        }
        if game.tick_ms() > 0 {
            game.tick();
        }
        steps += 1;
    }
    (game.status(), hinted)
}

/// Jocurile pentru care gradul n-ar spune nimic: cele fără victorie proprie și cele în care
/// indiciul nu ajunge pentru a juca (cifra de la Sudoku, alegerea culturii în Grădină).
const UNGRADED: [&str; 4] = ["maraton", "reversi-duel", "sudoku", "gradina"];

/// Gradul unei partide, de la 1 (iertătoare) la 10 (necruțătoare), măsurat prin 12 partide
/// jucate automat cu tot mai multe greșeli. `None` dacă jocul nu are indicii.
pub fn grade(id: &str, seed: u64, lang: &str) -> Option<u8> {
    if UNGRADED.contains(&id) {
        return None;
    }
    let mut rng = Rng::new(seed ^ 0x6772_6164);
    let mut wins = 0;
    for (k, slip) in [0, 0, 60, 60, 60, 150, 150, 150, 300, 300, 300, 300].into_iter().enumerate() {
        let mut game = create(id, seed, lang)?;
        let (status, hinted) = autoplay_seeing(game.as_mut(), &mut rng, slip);
        if k == 0 && !hinted {
            return None; // joc fără indicii: nu are cine să-l măsoare
        }
        wins += (status == Status::Won) as u32;
    }
    Some((1 + (12 - wins) * 9 / 12) as u8)
}

/// Mutarea după care partida pierdută nu mai putea fi salvată (sau mult mai greu).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Turning {
    /// Indexul mutării în lista de intrări a dovezii.
    pub at: usize,
    /// A câta mutare a jucătorului este (de la 1), fără pașii de timp.
    pub move_no: usize,
    /// Șansa de câștig înaintea mutării și după ea, în procente.
    pub before: u8,
    pub after: u8,
    /// Ce arăta indiciul în acel moment.
    pub better: Option<(usize, usize)>,
}

const ROLLS: u64 = 4;
const CHECKPOINTS: usize = 30;

fn state_at(proof: &Proof, upto: usize) -> Option<Box<dyn Game>> {
    let mut game = create(&proof.id, proof.seed, &proof.lang)?;
    for input in &proof.log[..upto] {
        replay::apply(game.as_mut(), input);
    }
    Some(game)
}

/// Șansa de câștig din starea de după primele `upto` intrări: câte din câteva continuări
/// automate, aceleași la fiecare punct de control, ajung la victorie.
fn chance(proof: &Proof, upto: usize) -> Option<u8> {
    let mut wins = 0;
    for roll in 0..ROLLS {
        let mut game = state_at(proof, upto)?;
        wins += (autoplay(game.as_mut(), &mut Rng::new(proof.seed ^ (roll + 1) * 7919), 80) == Status::Won) as u64;
    }
    Some((wins * 100 / ROLLS) as u8)
}

/// Caută punctul de cotitură al unei partide pierdute. `None` dacă partida nu e pierdută,
/// dacă jocul nu are indicii sau dacă nicio mutare nu a scăzut șansa cu cel puțin un sfert.
pub fn turning_point(proof: &Proof) -> Option<Turning> {
    if UNGRADED.contains(&proof.id.as_str()) || state_at(proof, proof.log.len())?.status() != Status::Lost {
        return None;
    }
    grade(&proof.id, proof.seed, &proof.lang)?; // doar jocurile pe care automatul le poate juca
    let moves: Vec<usize> = (0..proof.log.len()).filter(|&i| proof.log[i] != replay::Input::Tick).collect();
    if moves.is_empty() {
        return None;
    }
    // Cel mult CHECKPOINTS mutări, răspândite egal; ultima e mereu printre ele.
    let stride = moves.len().div_ceil(CHECKPOINTS);
    let mut picks: Vec<usize> = (0..moves.len()).step_by(stride).collect();
    if *picks.last()? != moves.len() - 1 {
        picks.push(moves.len() - 1);
    }
    let chances: Vec<u8> = picks.iter().map(|&k| chance(proof, moves[k])).collect::<Option<_>>()?;
    let mut best: Option<(u8, usize)> = None;
    for j in 0..picks.len() {
        let after = chances.get(j + 1).copied().unwrap_or(0); // după ultima mutare partida e pierdută
        let drop = chances[j].saturating_sub(after);
        if drop >= 25 && best.map_or(true, |(d, _)| drop > d) {
            best = Some((drop, j));
        }
    }
    let (_, j) = best?;
    let at = moves[picks[j]];
    Some(Turning {
        at,
        move_no: picks[j] + 1,
        before: chances[j],
        after: chances.get(j + 1).copied().unwrap_or(0),
        better: state_at(proof, at)?.hint(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GAMES;
    use polyarcade_core::replay::Input;

    #[test]
    fn grades_are_stable_bounded_and_tell_seeds_apart() {
        let mut line = Vec::new();
        for e in GAMES {
            let grades: Vec<Option<u8>> = (0..6).map(|s| grade(e.id, s, "ro")).collect();
            assert_eq!(grades[0], grade(e.id, 0, "ro"), "{}", e.id);
            if let Some(g) = grades[0] {
                assert!(grades.iter().all(|g| matches!(g, Some(1..=10))), "{}", e.id);
                let (lo, hi) = (grades.iter().flatten().min().unwrap(), grades.iter().flatten().max().unwrap());
                line.push(format!("{} {lo}–{hi}", e.id));
                let _ = g;
            } else {
                assert!(grades.iter().all(Option::is_none), "{}", e.id);
            }
        }
        println!("grade pe 6 semințe: {}", line.join(", "));
        assert!(line.len() >= 14, "prea puține jocuri cu grad");
        let spread = line.iter().filter(|l| { let r: Vec<&str> = l.rsplit(' ').next().unwrap().split('–').collect(); r[0] != r[1] }).count();
        assert!(spread >= 5, "gradul trebuie să deosebească semințele la măcar câteva jocuri");
        assert_eq!(grade("sudoku", 1, "ro"), None);
        assert_eq!(grade("inexistent", 1, "ro"), None);
    }

    #[test]
    fn the_third_wrong_guess_is_the_turning_point() {
        // „Diferențe în fractal”: trei clicuri greșite pierd partida. Primele două lasă șansa
        // aproape întreagă; al treilea o duce la zero.
        let game = create("diferente-in-fractal", 5, "ro").unwrap();
        let hint = game.hint().unwrap();
        let view = game.view();
        let n = (view.w - 1) / 2;
        let right = create("diferente-in-fractal", 5, "ro").unwrap();
        let _ = right;
        // Celule care nu sunt diferențe: se încearcă până când jocul numără o greșeală.
        let mut proof = Proof { id: "diferente-in-fractal".into(), seed: 5, lang: "ro".into(), log: Vec::new() };
        let mut g = create(&proof.id, proof.seed, &proof.lang).unwrap();
        'outer: for y in 0..n {
            for x in 0..n {
                let before = g.view().info;
                g.click(x, y);
                proof.log.push(Input::Click(x, y));
                if g.view().info == before || !g.view().info.contains("{mistakes}") {
                    continue;
                }
                if g.status() == Status::Lost {
                    break 'outer;
                }
            }
        }
        assert_eq!(g.status(), Status::Lost);
        let t = turning_point(&proof).expect("o partidă pierdută are un punct de cotitură");
        assert_eq!(t.after, 0);
        assert!(t.before >= 50, "{t:?}");
        assert!(t.better.is_some());
        let _ = hint;
        // O partidă neterminată sau câștigată nu are punct de cotitură.
        assert_eq!(turning_point(&Proof { log: Vec::new(), ..proof.clone() }), None);
    }
}
