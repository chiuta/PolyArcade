//! Catalogul PolyArcade: un joc = o intrare + un motor.
use polyarcade_core::Game;

pub struct Entry {
    pub id: &'static str,
    /// Familia de motor din specificație (F1–F16).
    pub family: &'static str,
    pub ro: &'static str,
    pub en: &'static str,
}

pub const GAMES: &[Entry] = &[
    Entry { id: "diferente-in-fractal", family: "F1", ro: "Diferențe în fractal", en: "Fractal Differences" },
    Entry { id: "schimb-de-pietre", family: "F2", ro: "Schimb de pietre", en: "Gem Swap" },
    Entry { id: "echipa-de-drum", family: "F3", ro: "Echipa de drum", en: "Road Crew" },
    Entry { id: "sapte-coloane", family: "F4", ro: "Șapte coloane", en: "Seven Columns" },
    Entry { id: "perechi-de-piese", family: "F5", ro: "Perechi de piese", en: "Tile Pairs" },
    Entry { id: "bile-pe-coloane", family: "F6", ro: "Bile pe coloane", en: "Column Bubbles" },
    Entry { id: "tablou-fractal", family: "F7", ro: "Tablou fractal", en: "Fractal Picture" },
    Entry { id: "drumul-fractal", family: "F9", ro: "Drumul fractal", en: "Fractal Road" },
    Entry { id: "tablou-din-cifre", family: "F7", ro: "Tablou din cifre", en: "Picture by Numbers" },
    Entry { id: "sarpele", family: "F8", ro: "Șarpele", en: "Snake" },
    Entry { id: "paznicul-stelar", family: "F10", ro: "Paznicul stelar", en: "Star Warden" },
    Entry { id: "turnuri-pe-traseu", family: "F11", ro: "Turnuri pe traseu", en: "Towers on the Trail" },
    Entry { id: "reversi", family: "F12", ro: "Reversi", en: "Reversi" },
    Entry { id: "vanatoare-de-cuvinte", family: "F13", ro: "Vânătoare de cuvinte", en: "Word Hunt" },
    Entry { id: "ghiceste-cuvantul", family: "F13", ro: "Ghicește cuvântul", en: "Guess the Word" },
    Entry { id: "puteri-de-doi", family: "F14", ro: "Puteri de doi", en: "Powers of Two" },
    Entry { id: "sudoku", family: "F14", ro: "Sudoku", en: "Sudoku" },
    Entry { id: "stinge-luminile", family: "F14", ro: "Stinge luminile", en: "Lights Off" },
    Entry { id: "lovituri-de-departajare", family: "F15", ro: "Lovituri de departajare", en: "Penalty Shootout" },
    Entry { id: "gradina", family: "F16", ro: "Grădina", en: "The Garden" },
];

pub fn create(id: &str, seed: u64, lang: &str) -> Option<Box<dyn Game>> {
    Some(match id {
        "schimb-de-pietre" => Box::new(engine_grid::GemSwap::new(seed)),
        "tablou-din-cifre" => Box::new(engine_picture::PictureGrid::new(seed)),
        "bile-pe-coloane" => Box::new(engine_bubbles::ColumnBubbles::new(seed)),
        "sarpele" => Box::new(engine_arcade::Snake::new(seed)),
        "reversi" => Box::new(engine_board::Reversi::new(seed)),
        "paznicul-stelar" => Box::new(engine_shooter::StarWarden::new(seed)),
        "turnuri-pe-traseu" => Box::new(engine_defense::TowerTrail::new(seed)),
        "echipa-de-drum" => Box::new(engine_crew::RoadCrew::new(seed)),
        "gradina" => Box::new(engine_sim::Garden::new(seed)),
        "diferente-in-fractal" => Box::new(engine_scenes::FractalDifferences::new(seed)),
        "tablou-fractal" => Box::new(engine_picture::PictureGrid::fractal(seed)),
        "drumul-fractal" => Box::new(engine_race::FractalRoad::new(seed)),
        "lovituri-de-departajare" => Box::new(engine_sport::Shootout::new(seed)),
        "sapte-coloane" => Box::new(engine_cards::SevenColumns::new(seed)),
        "perechi-de-piese" => Box::new(engine_tiles::TilePairs::new(seed)),
        "vanatoare-de-cuvinte" => Box::new(engine_words::WordHunt::new(seed, lang)),
        "ghiceste-cuvantul" => Box::new(engine_words::GuessWord::new(seed, lang)),
        "puteri-de-doi" => Box::new(engine_logic::PowersOfTwo::new(seed)),
        "sudoku" => Box::new(engine_logic::Sudoku::new(seed)),
        "stinge-luminile" => Box::new(engine_logic::LightsOut::new(seed)),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use polyarcade_core::{Rng, Status};

    #[test]
    fn every_entry_builds_and_is_deterministic() {
        for e in GAMES {
            let a = create(e.id, 42, "ro").expect(e.id);
            let b = create(e.id, 42, "ro").unwrap();
            assert_eq!(a.view(), b.view(), "{}", e.id);
            assert_eq!(a.status(), Status::Playing, "{}", e.id);
            assert!(!a.view().info.is_empty());
        }
        assert!(create("inexistent", 1, "ro").is_none());
    }

    #[test]
    fn random_input_never_panics() {
        for e in GAMES {
            let mut g = create(e.id, 7, "en").unwrap();
            let mut rng = Rng::new(9);
            let keys = ["left", "right", "up", "down", "5", "0", "E", "A", "zz", ""];
            for _ in 0..2000 {
                if rng.below(4) == 0 {
                    g.tick();
                } else if rng.below(3) == 0 {
                    g.key(keys[rng.below(keys.len())]);
                } else {
                    g.click(rng.below(18), rng.below(18));
                }
                let v = g.view();
                assert_eq!(v.cells.len(), v.w * v.h);
            }
        }
    }
}
