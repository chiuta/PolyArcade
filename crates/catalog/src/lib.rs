//! Catalogul PolyArcade: un joc = o intrare + un motor.
use polyarcade_core::{i18n::FULL, Game};

pub struct Entry {
    pub id: &'static str,
    /// Familia de motor din specificație (F1–F16).
    pub family: &'static str,
    /// Numele jocului, în ordinea limbilor din `i18n::FULL`.
    pub names: [&'static str; 8],
}

impl Entry {
    /// Numele în limba dată; limbile necunoscute primesc numele englezesc.
    pub fn name(&self, lang: &str) -> &'static str {
        self.names[FULL.iter().position(|&l| l == lang).unwrap_or(1)]
    }
}

const fn e(id: &'static str, family: &'static str, names: [&'static str; 8]) -> Entry {
    Entry { id, family, names }
}

//                                             ro, en, fr, it, es, pt, de, hu
pub const GAMES: &[Entry] = &[
    e("diferente-in-fractal", "F1", ["Diferențe în fractal", "Fractal Differences", "Différences fractales", "Differenze nel frattale", "Diferencias en el fractal", "Diferenças no fractal", "Fraktal-Unterschiede", "Fraktálkülönbségek"]),
    e("schimb-de-pietre", "F2", ["Schimb de pietre", "Gem Swap", "Échange de gemmes", "Scambio di gemme", "Cambio de gemas", "Troca de gemas", "Steintausch", "Kőcsere"]),
    e("echipa-de-drum", "F3", ["Echipa de drum", "Road Crew", "L'équipe de la route", "La squadra della strada", "La cuadrilla del camino", "A equipa da estrada", "Der Straßentrupp", "Útépítő brigád"]),
    e("sapte-coloane", "F4", ["Șapte coloane", "Seven Columns", "Sept colonnes", "Sette colonne", "Siete columnas", "Sete colunas", "Sieben Spalten", "Hét oszlop"]),
    e("perechi-de-piese", "F5", ["Perechi de piese", "Tile Pairs", "Paires de tuiles", "Coppie di tessere", "Parejas de fichas", "Pares de peças", "Steinpaare", "Lappárok"]),
    e("bile-pe-coloane", "F6", ["Bile pe coloane", "Column Bubbles", "Bulles en colonnes", "Bolle in colonna", "Burbujas en columna", "Bolhas em coluna", "Spaltenkugeln", "Oszlopgolyók"]),
    e("tablou-fractal", "F7", ["Tablou fractal", "Fractal Picture", "Tableau fractal", "Quadro frattale", "Cuadro fractal", "Quadro fractal", "Fraktalbild", "Fraktálkép"]),
    e("tablou-din-cifre", "F7", ["Tablou din cifre", "Picture by Numbers", "Tableau en chiffres", "Quadro in cifre", "Cuadro en cifras", "Quadro em números", "Bild aus Zahlen", "Kép számokból"]),
    e("sarpele", "F8", ["Șarpele", "Snake", "Le serpent", "Il serpente", "La serpiente", "A serpente", "Die Schlange", "A kígyó"]),
    e("drumul-fractal", "F9", ["Drumul fractal", "Fractal Road", "La route fractale", "La strada frattale", "El camino fractal", "A estrada fractal", "Die Fraktalstraße", "Fraktálút"]),
    e("paznicul-stelar", "F10", ["Paznicul stelar", "Star Warden", "Le gardien stellaire", "Il guardiano stellare", "El guardián estelar", "O guardião estelar", "Der Sternenwächter", "A csillagőr"]),
    e("turnuri-pe-traseu", "F11", ["Turnuri pe traseu", "Towers on the Trail", "Tours sur le chemin", "Torri sul percorso", "Torres en el camino", "Torres no caminho", "Türme am Weg", "Tornyok az úton"]),
    e("reversi", "F12", ["Reversi", "Reversi", "Reversi", "Reversi", "Reversi", "Reversi", "Reversi", "Reversi"]),
    e("vanatoare-de-cuvinte", "F13", ["Vânătoare de cuvinte", "Word Hunt", "Chasse aux mots", "Caccia alle parole", "Caza de palabras", "Caça-palavras", "Wortjagd", "Szóvadászat"]),
    e("ghiceste-cuvantul", "F13", ["Ghicește cuvântul", "Guess the Word", "Devinez le mot", "Indovina la parola", "Adivina la palabra", "Adivinha a palavra", "Errate das Wort", "Találd ki a szót"]),
    e("puteri-de-doi", "F14", ["Puteri de doi", "Powers of Two", "Puissances de deux", "Potenze di due", "Potencias de dos", "Potências de dois", "Zweierpotenzen", "Kettő hatványai"]),
    e("sudoku", "F14", ["Sudoku", "Sudoku", "Sudoku", "Sudoku", "Sudoku", "Sudoku", "Sudoku", "Szudoku"]),
    e("stinge-luminile", "F14", ["Stinge luminile", "Lights Off", "Éteignez les lumières", "Spegni le luci", "Apaga las luces", "Apaga as luzes", "Lichter aus", "Oltsd le a lámpákat"]),
    e("lovituri-de-departajare", "F15", ["Lovituri de departajare", "Penalty Shootout", "Tirs au but", "Calci di rigore", "Tanda de penaltis", "Grandes penalidades", "Elfmeterschießen", "Tizenegyespárbaj"]),
    e("gradina", "F16", ["Grădina", "The Garden", "Le jardin", "Il giardino", "El huerto", "A horta", "Der Garten", "A kert"]),
];

pub fn create(id: &str, seed: u64, lang: &str) -> Option<Box<dyn Game>> {
    Some(match id {
        "diferente-in-fractal" => Box::new(engine_scenes::FractalDifferences::new(seed)),
        "schimb-de-pietre" => Box::new(engine_grid::GemSwap::new(seed)),
        "echipa-de-drum" => Box::new(engine_crew::RoadCrew::new(seed)),
        "sapte-coloane" => Box::new(engine_cards::SevenColumns::new(seed)),
        "perechi-de-piese" => Box::new(engine_tiles::TilePairs::new(seed)),
        "bile-pe-coloane" => Box::new(engine_bubbles::ColumnBubbles::new(seed)),
        "tablou-fractal" => Box::new(engine_picture::PictureGrid::fractal(seed)),
        "tablou-din-cifre" => Box::new(engine_picture::PictureGrid::new(seed)),
        "sarpele" => Box::new(engine_arcade::Snake::new(seed)),
        "drumul-fractal" => Box::new(engine_race::FractalRoad::new(seed)),
        "paznicul-stelar" => Box::new(engine_shooter::StarWarden::new(seed)),
        "turnuri-pe-traseu" => Box::new(engine_defense::TowerTrail::new(seed)),
        "reversi" => Box::new(engine_board::Reversi::new(seed)),
        "vanatoare-de-cuvinte" => Box::new(engine_words::WordHunt::new(seed, lang)),
        "ghiceste-cuvantul" => Box::new(engine_words::GuessWord::new(seed, lang)),
        "puteri-de-doi" => Box::new(engine_logic::PowersOfTwo::new(seed)),
        "sudoku" => Box::new(engine_logic::Sudoku::new(seed)),
        "stinge-luminile" => Box::new(engine_logic::LightsOut::new(seed)),
        "lovituri-de-departajare" => Box::new(engine_sport::Shootout::new(seed)),
        "gradina" => Box::new(engine_sim::Garden::new(seed)),
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use polyarcade_core::{i18n, Rng, Status};

    #[test]
    fn every_entry_builds_and_is_deterministic() {
        for e in GAMES {
            let a = create(e.id, 42, "ro").expect(e.id);
            let b = create(e.id, 42, "ro").unwrap();
            assert_eq!(a.view(), b.view(), "{}", e.id);
            assert_eq!(a.status(), Status::Playing, "{}", e.id);
            assert!(!a.view().info.is_empty());
            assert!(e.names.iter().all(|n| !n.trim().is_empty()), "{}", e.id);
        }
        assert!(create("inexistent", 1, "ro").is_none());
        assert_eq!(GAMES[0].name("hu"), "Fraktálkülönbségek");
        assert_eq!(GAMES[0].name("zz"), "Fractal Differences");
        let mut ids: Vec<&str> = GAMES.iter().map(|e| e.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), GAMES.len());
    }

    /// Joacă la întâmplare și verifică, în fiecare stare întâlnită, că linia de informații
    /// se traduce complet (nicio cheie necunoscută) în toate cele opt limbi.
    #[test]
    fn random_play_never_panics_and_every_info_line_translates() {
        let mut templates = std::collections::BTreeSet::new();
        for e in GAMES {
            for seed in [7, 8, 9] {
                let mut g = create(e.id, seed, "en").unwrap();
                let mut rng = Rng::new(seed + 2);
                let keys = ["left", "right", "up", "down", "5", "0", "E", "A", "zz", "", "1", "2"];
                for _ in 0..1500 {
                    if rng.below(4) == 0 {
                        g.tick();
                    } else if rng.below(3) == 0 {
                        g.key(keys[rng.below(keys.len())]);
                    } else {
                        g.click(rng.below(18), rng.below(18));
                    }
                    let v = g.view();
                    assert_eq!(v.cells.len(), v.w * v.h);
                    for lang in i18n::FULL {
                        let line = i18n::render(lang, &v.info);
                        assert!(!line.contains('{') && !line.contains('}'), "{} [{lang}]: {line}", e.id);
                    }
                    // Șablonul fără cifre: câte forme distincte are linia.
                    templates.insert(v.info.chars().filter(|c| !c.is_ascii_digit()).collect::<String>());
                }
            }
        }
        println!("i18n: {} forme distincte de linie de informații, verificate în 8 limbi", templates.len());
    }
}
