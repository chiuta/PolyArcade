//! Catalogul PolyArcade: un joc = o intrare + un motor.
pub mod analysis;
pub mod arena;
pub mod board;
pub mod chain;
pub mod conjecture;
pub mod continents;
pub mod extras;
use polyarcade_core::{
    i18n::FULL,
    replay::{self, Input},
    Game, Rng, Status, View,
};

pub struct Entry {
    pub id: &'static str,
    /// Familia de motor din specificație (F1–F16).
    pub family: &'static str,
    /// Numele jocului, în ordinea limbilor din `i18n::FULL`.
    pub names: [&'static str; 8],
}

/// Numele unui joc într-o limbă suplimentară (`game.<id>` în `i18n/<limbă>.tsv`).
fn extra_name(lang: &str, id: &str) -> Option<&'static str> {
    polyarcade_core::i18n::extra(lang, &format!("game.{id}"))
}

impl Entry {
    /// Numele în limba dată; limbile necunoscute primesc numele englezesc.
    pub fn name(&self, lang: &str) -> &'static str {
        match FULL.iter().position(|&l| l == lang) {
            Some(col) => self.names[col],
            None => extra_name(lang, self.id).unwrap_or(self.names[1]),
        }
    }
}

const fn e(id: &'static str, family: &'static str, names: [&'static str; 8]) -> Entry {
    Entry { id, family, names }
}

//                                             ro, en, fr, it, es, pt, de, hu
pub const GAMES: &[Entry] = &[
    e(
        "diferente-in-fractal",
        "F1",
        [
            "Diferențe în fractal",
            "Fractal Differences",
            "Différences fractales",
            "Differenze nel frattale",
            "Diferencias en el fractal",
            "Diferenças no fractal",
            "Fraktal-Unterschiede",
            "Fraktálkülönbségek",
        ],
    ),
    e(
        "intrusul-din-fractal",
        "F1",
        [
            "Intrusul din fractal",
            "The Fractal Intruder",
            "L'intrus du fractal",
            "L'intruso nel frattale",
            "El intruso del fractal",
            "O intruso do fractal",
            "Der Eindringling im Fraktal",
            "Betolakodó a fraktálban",
        ],
    ),
    e(
        "arhitectul",
        "F2",
        [
            "Arhitectul",
            "The Architect",
            "L'Architecte",
            "L'Architetto",
            "El Arquitecto",
            "O Arquiteto",
            "Der Architekt",
            "Az építész",
        ],
    ),
    e(
        "tabla-construita",
        "F2",
        [
            "Tabla construită",
            "The Built Board",
            "La grille construite",
            "La griglia costruita",
            "El tablero construido",
            "O tabuleiro construído",
            "Das gebaute Brett",
            "A megépített tábla",
        ],
    ),
    e(
        "jocul-inventat",
        "F2",
        [
            "Jocul inventat",
            "The Invented Game",
            "Le jeu inventé",
            "Il gioco inventato",
            "El juego inventado",
            "O jogo inventado",
            "Das erfundene Spiel",
            "A kitalált játék",
        ],
    ),
    e(
        "schimb-de-pietre",
        "F2",
        [
            "Schimb de pietre",
            "Gem Swap",
            "Échange de gemmes",
            "Scambio di gemme",
            "Cambio de gemas",
            "Troca de gemas",
            "Steintausch",
            "Kőcsere",
        ],
    ),
    e(
        "echipa-de-drum",
        "F3",
        [
            "Echipa de drum",
            "Road Crew",
            "L'équipe de la route",
            "La squadra della strada",
            "La cuadrilla del camino",
            "A equipa da estrada",
            "Der Straßentrupp",
            "Útépítő brigád",
        ],
    ),
    e(
        "sapte-coloane",
        "F4",
        [
            "Șapte coloane",
            "Seven Columns",
            "Sept colonnes",
            "Sette colonne",
            "Siete columnas",
            "Sete colunas",
            "Sieben Spalten",
            "Hét oszlop",
        ],
    ),
    e(
        "perechi-de-piese",
        "F5",
        [
            "Perechi de piese",
            "Tile Pairs",
            "Paires de tuiles",
            "Coppie di tessere",
            "Parejas de fichas",
            "Pares de peças",
            "Steinpaare",
            "Lappárok",
        ],
    ),
    e(
        "bile-pe-coloane",
        "F6",
        [
            "Bile pe coloane",
            "Column Bubbles",
            "Bulles en colonnes",
            "Bolle in colonna",
            "Burbujas en columna",
            "Bolhas em coluna",
            "Spaltenkugeln",
            "Oszlopgolyók",
        ],
    ),
    e(
        "tablou-fractal",
        "F7",
        [
            "Tablou fractal",
            "Fractal Picture",
            "Tableau fractal",
            "Quadro frattale",
            "Cuadro fractal",
            "Quadro fractal",
            "Fraktalbild",
            "Fraktálkép",
        ],
    ),
    e(
        "tablou-din-cifre",
        "F7",
        [
            "Tablou din cifre",
            "Picture by Numbers",
            "Tableau en chiffres",
            "Quadro in cifre",
            "Cuadro en cifras",
            "Quadro em números",
            "Bild aus Zahlen",
            "Kép számokból",
        ],
    ),
    e(
        "sarpele",
        "F8",
        [
            "Șarpele",
            "Snake",
            "Le serpent",
            "Il serpente",
            "La serpiente",
            "A serpente",
            "Die Schlange",
            "A kígyó",
        ],
    ),
    e(
        "drumul-fractal",
        "F9",
        [
            "Drumul fractal",
            "Fractal Road",
            "La route fractale",
            "La strada frattale",
            "El camino fractal",
            "A estrada fractal",
            "Die Fraktalstraße",
            "Fraktálút",
        ],
    ),
    e(
        "paznicul-stelar",
        "F10",
        [
            "Paznicul stelar",
            "Star Warden",
            "Le gardien stellaire",
            "Il guardiano stellare",
            "El guardián estelar",
            "O guardião estelar",
            "Der Sternenwächter",
            "A csillagőr",
        ],
    ),
    e(
        "turnuri-pe-traseu",
        "F11",
        [
            "Turnuri pe traseu",
            "Towers on the Trail",
            "Tours sur le chemin",
            "Torri sul percorso",
            "Torres en el camino",
            "Torres no caminho",
            "Türme am Weg",
            "Tornyok az úton",
        ],
    ),
    e(
        "reversi",
        "F12",
        [
            "Reversi", "Reversi", "Reversi", "Reversi", "Reversi", "Reversi", "Reversi", "Reversi",
        ],
    ),
    e(
        "reversi-duel",
        "F12",
        [
            "Reversi în doi",
            "Reversi for Two",
            "Reversi à deux",
            "Reversi in due",
            "Reversi para dos",
            "Reversi a dois",
            "Reversi zu zweit",
            "Reversi kettesben",
        ],
    ),
    e(
        "vanatoare-de-cuvinte",
        "F13",
        [
            "Vânătoare de cuvinte",
            "Word Hunt",
            "Chasse aux mots",
            "Caccia alle parole",
            "Caza de palabras",
            "Caça-palavras",
            "Wortjagd",
            "Szóvadászat",
        ],
    ),
    e(
        "ghiceste-cuvantul",
        "F13",
        [
            "Ghicește cuvântul",
            "Guess the Word",
            "Devinez le mot",
            "Indovina la parola",
            "Adivina la palabra",
            "Adivinha a palavra",
            "Errate das Wort",
            "Találd ki a szót",
        ],
    ),
    e(
        "puteri-de-doi",
        "F14",
        [
            "Puteri de doi",
            "Powers of Two",
            "Puissances de deux",
            "Potenze di due",
            "Potencias de dos",
            "Potências de dois",
            "Zweierpotenzen",
            "Kettő hatványai",
        ],
    ),
    e(
        "sudoku",
        "F14",
        [
            "Sudoku", "Sudoku", "Sudoku", "Sudoku", "Sudoku", "Sudoku", "Sudoku", "Szudoku",
        ],
    ),
    e(
        "lant",
        "F14",
        [
            "Lanț de jocuri",
            "Chain of games",
            "Chaîne de jeux",
            "Catena di giochi",
            "Cadena de juegos",
            "Cadeia de jogos",
            "Spielekette",
            "Játéklánc",
        ],
    ),
    e(
        "restauratorul",
        "F14",
        [
            "Restauratorul",
            "The Restorer",
            "Le Restaurateur",
            "Il Restauratore",
            "El Restaurador",
            "O Restaurador",
            "Der Restaurator",
            "A restaurátor",
        ],
    ),
    e(
        "arheologul",
        "F14",
        [
            "Arheologul",
            "The Archaeologist",
            "L'Archéologue",
            "L'Archeologo",
            "El Arqueólogo",
            "O Arqueólogo",
            "Der Archäologe",
            "A régész",
        ],
    ),
    e(
        "ceasul-binar",
        "F14",
        [
            "Ceasul binar",
            "Binary Clock",
            "Horloge binaire",
            "Orologio binario",
            "Reloj binario",
            "Relógio binário",
            "Binäruhr",
            "Bináris óra",
        ],
    ),
    e(
        "stinge-luminile",
        "F14",
        [
            "Stinge luminile",
            "Lights Off",
            "Éteignez les lumières",
            "Spegni le luci",
            "Apaga las luces",
            "Apaga as luzes",
            "Lichter aus",
            "Oltsd le a lámpákat",
        ],
    ),
    e(
        "lovituri-de-departajare",
        "F15",
        [
            "Lovituri de departajare",
            "Penalty Shootout",
            "Tirs au but",
            "Calci di rigore",
            "Tanda de penaltis",
            "Grandes penalidades",
            "Elfmeterschießen",
            "Tizenegyespárbaj",
        ],
    ),
    e(
        "gradina",
        "F16",
        [
            "Grădina",
            "The Garden",
            "Le jardin",
            "Il giardino",
            "El huerto",
            "A horta",
            "Der Garten",
            "A kert",
        ],
    ),
    e(
        "maraton",
        "★",
        [
            "Maratonul",
            "The Marathon",
            "Le marathon",
            "La maratona",
            "El maratón",
            "A maratona",
            "Der Marathon",
            "A maraton",
        ],
    ),
];

pub fn create(id: &str, seed: u64, lang: &str) -> Option<Box<dyn Game>> {
    Some(match id {
        "diferente-in-fractal" => Box::new(engine_scenes::FractalDifferences::new(seed)),
        "intrusul-din-fractal" => Box::new(engine_scenes::FractalIntruder::new(seed)),
        "schimb-de-pietre" => Box::new(engine_grid::GemSwap::new(seed)),
        "jocul-inventat" => Box::new(engine_grid::Invented::new(seed)),
        "arhitectul" => Box::new(engine_grid::build::Architect::new(seed)),
        "tabla-construita" => Box::new(engine_grid::build::Built::new(seed)),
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
        "reversi-duel" => Box::new(engine_board::Reversi::duel(seed)),
        "maraton" => Box::new(Marathon::new(seed, lang)),
        "vanatoare-de-cuvinte" => Box::new(engine_words::WordHunt::new(seed, lang)),
        "ghiceste-cuvantul" => Box::new(engine_words::GuessWord::new(seed, lang)),
        "puteri-de-doi" => Box::new(engine_logic::PowersOfTwo::new(seed)),
        "sudoku" => Box::new(engine_logic::Sudoku::new(seed)),
        "arheologul" => Box::new(engine_logic::Archaeologist::new(seed)),
        "restauratorul" => Box::new(extras::Restorer::new(seed, lang)),
        "lant" => Box::new(chain::Chain::new(seed, lang)),
        "stinge-luminile" => Box::new(engine_logic::LightsOut::new(seed)),
        "ceasul-binar" => Box::new(engine_logic::BinaryClock::new(seed)),
        "lovituri-de-departajare" => Box::new(engine_sport::Shootout::new(seed)),
        "gradina" => Box::new(engine_sim::Garden::new(seed)),
        _ => return None,
    })
}

/// Maratonul: cinci jocuri scurte la rând, alese și semănate de aceeași sămânță.
/// Se câștigă cu cel puțin trei etape din cinci; dovada acoperă toată proba.
pub struct Marathon {
    lang: String,
    seed: u64,
    stages: Vec<&'static str>,
    at: usize,
    game: Box<dyn Game>,
    won: u32,
    settled: bool,
}

/// Jocurile care pot fi etape: partide scurte, cu final limpede.
const SPRINTS: [&str; 14] = [
    "arheologul",
    "stinge-luminile",
    "schimb-de-pietre",
    "ghiceste-cuvantul",
    "lovituri-de-departajare",
    "diferente-in-fractal",
    "intrusul-din-fractal",
    "perechi-de-piese",
    "sarpele",
    "drumul-fractal",
    "paznicul-stelar",
    "tablou-fractal",
    "bile-pe-coloane",
    "reversi",
];

impl Marathon {
    pub const STAGES: usize = 5;

    pub fn new(seed: u64, lang: &str) -> Self {
        let mut pool = SPRINTS.to_vec();
        Rng::new(seed ^ 0x4d41_5241).shuffle(&mut pool);
        pool.truncate(Self::STAGES);
        let game =
            create(pool[0], Self::stage_seed(seed, 0), lang).expect("etapele sunt în catalog");
        Marathon {
            lang: lang.to_string(),
            seed,
            stages: pool,
            at: 0,
            game,
            won: 0,
            settled: false,
        }
    }
    fn stage_seed(seed: u64, k: usize) -> u64 {
        seed.wrapping_mul(31).wrapping_add(k as u64 + 1) % 1_000_000
    }
    pub fn stages(&self) -> &[&'static str] {
        &self.stages
    }
    pub fn stage(&self) -> usize {
        self.at
    }
    pub fn stages_won(&self) -> u32 {
        self.won
    }
    fn settle(&mut self) {
        if !self.settled && self.game.status() != Status::Playing {
            self.settled = true;
            self.won += (self.game.status() == Status::Won) as u32;
        }
    }
    fn finished(&self) -> bool {
        self.settled && self.at + 1 == self.stages.len()
    }
    /// Etapa s-a încheiat: următoarea intrare a jucătorului pornește etapa următoare.
    fn advance(&mut self) -> bool {
        if !self.settled || self.finished() {
            return false;
        }
        self.at += 1;
        self.game = create(
            self.stages[self.at],
            Self::stage_seed(self.seed, self.at),
            &self.lang,
        )
        .expect("etapele sunt în catalog");
        self.settled = false;
        true
    }
}

impl Game for Marathon {
    fn split(&self) -> Option<Vec<bool>> {
        self.game.split()
    }
    fn why(&self) -> Option<(String, Vec<(usize, usize)>)> {
        self.game.why()
    }
    fn view(&self) -> View {
        let mut v = self.game.view();
        let result = match (self.settled, self.game.status()) {
            (true, Status::Won) => "  ·  {won}",
            (true, _) => "  ·  {lost}",
            _ => "",
        };
        let next = if self.settled && !self.finished() {
            "  ·  {next_stage}"
        } else {
            ""
        };
        v.info = format!(
            "{{stage}} {}/{}  ·  {{stages_won}}: {}{result}{next}  ·  {}",
            self.at + 1,
            self.stages.len(),
            self.won,
            v.info
        );
        v
    }
    fn click(&mut self, x: usize, y: usize) {
        if !self.finished() && !self.advance() {
            self.game.click(x, y);
            self.settle();
        }
    }
    fn key(&mut self, k: &str) {
        if !self.finished() && !self.advance() {
            self.game.key(k);
            self.settle();
        }
    }
    fn tick(&mut self) {
        if self.settled {
            return; // între etape și după final, timpul stă
        }
        self.game.tick();
        self.settle();
    }
    fn tick_ms(&self) -> u32 {
        if self.settled {
            0
        } else {
            self.game.tick_ms()
        }
    }
    fn hint(&self) -> Option<(usize, usize)> {
        if self.settled {
            None
        } else {
            self.game.hint()
        }
    }
    fn status(&self) -> Status {
        if !self.finished() {
            Status::Playing
        } else if self.won as usize * 2 > self.stages.len() {
            Status::Won
        } else {
            Status::Lost
        }
    }
}

/// Dovada unei partide: tot ce trebuie pentru a o rejuca identic, oriunde.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Proof {
    pub id: String,
    pub seed: u64,
    pub lang: String,
    pub log: Vec<Input>,
}

impl Proof {
    /// Forma text, sigură într-o adresă web: `PA1~joc~sămânță~limbă~intrări`.
    pub fn to_text(&self) -> String {
        format!(
            "PA1~{}~{}~{}~{}",
            self.id,
            self.seed,
            self.lang,
            replay::encode(&self.log)
        )
    }

    pub fn parse(text: &str) -> Option<Proof> {
        let mut parts = text.trim().splitn(5, '~');
        if parts.next()? != "PA1" {
            return None;
        }
        let id = parts.next()?.to_string();
        let seed = parts.next()?.parse().ok()?;
        let lang = parts.next()?.to_string();
        let log = replay::decode(parts.next()?)?;
        GAMES.iter().any(|e| e.id == id).then_some(Proof {
            id,
            seed,
            lang,
            log,
        })
    }

    /// Rejoacă partida de la început. Rezultatul nu depinde de cine a trimis dovada:
    /// starea finală se calculează, nu se declară.
    pub fn replay(&self) -> Option<Box<dyn Game>> {
        let mut game = create(&self.id, self.seed, &self.lang)?;
        for input in &self.log {
            replay::apply(game.as_mut(), input);
        }
        Some(game)
    }
}

/// Sămânța zilei pentru un joc: aceeași pentru toată lumea, alta în fiecare zi și la fiecare joc.
/// `day` = zile de la 1 ianuarie 1970, UTC.
pub fn daily_seed(id: &str, day: u32) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ day as u64;
    for b in id.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0000_0100_0000_01b3);
    }
    Rng::new(h).next_u64() % 1_000_000
}

#[cfg(test)]
mod tests {
    use super::*;
    use polyarcade_core::i18n;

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

    /// Înregistrează o partidă la întâmplare pentru fiecare joc, o trece prin forma text
    /// și verifică: rejucarea dă exact aceeași stare, iar anularea dă starea dinaintea ultimei mutări.
    #[test]
    fn recorded_games_replay_exactly_and_undo_steps_back() {
        let mut longest = 0;
        for e in GAMES {
            let mut proof = Proof {
                id: e.id.into(),
                seed: 31,
                lang: "ro".into(),
                log: Vec::new(),
            };
            let mut game = proof.replay().unwrap();
            let mut rng = Rng::new(77);
            let mut before_last_move = game.view();
            let keys = ["left", "right", "up", "down", "3", "A", "E", "1", "2"];
            for _ in 0..600 {
                let input = match rng.below(5) {
                    0 | 1 => Input::Tick,
                    2 => Input::Key(keys[rng.below(keys.len())].into()),
                    _ => Input::Click(rng.below(17), rng.below(13)),
                };
                if input != Input::Tick {
                    before_last_move = game.view();
                }
                replay::apply(game.as_mut(), &input);
                proof.log.push(input);
            }
            let text = proof.to_text();
            longest = longest.max(text.len());
            let back = Proof::parse(&text).expect(e.id);
            assert_eq!(back, proof, "{}", e.id);
            let again = back.replay().unwrap();
            assert_eq!(
                (again.view(), again.status()),
                (game.view(), game.status()),
                "{}",
                e.id
            );

            // Anulare: fără ultima mutare și fără pașii de după ea.
            let mut undone = proof.clone();
            assert!(replay::drop_last_move(&mut undone.log));
            let ticks_before = undone
                .log
                .iter()
                .rev()
                .take_while(|i| **i == Input::Tick)
                .count();
            if ticks_before == 0 && game.tick_ms() == 0 {
                assert_eq!(
                    undone.replay().unwrap().view(),
                    before_last_move,
                    "{}",
                    e.id
                );
            }
        }
        println!("dovezi: cea mai lungă dintre cele 20 de partide de 600 de intrări are {longest} caractere");
    }

    #[test]
    fn the_result_is_computed_from_the_moves_not_declared() {
        // O partidă câștigată cinstit: „Stinge luminile”, cu rețeta tablei.
        let recipe = engine_logic::LightsOut::new(5).recipe().to_vec();
        let mut won = Proof {
            id: "stinge-luminile".into(),
            seed: 5,
            lang: "ro".into(),
            log: Vec::new(),
        };
        won.log = recipe.iter().map(|&i| Input::Click(i % 5, i / 5)).collect();
        let text = won.to_text();
        assert_eq!(
            Proof::parse(&text).unwrap().replay().unwrap().status(),
            Status::Won
        );
        // Aceeași dovadă cu o mutare ștearsă, sau mutată pe altă sămânță, nu mai e o victorie.
        let mut cut = won.clone();
        cut.log.pop();
        assert_eq!(cut.replay().unwrap().status(), Status::Playing);
        let other = Proof {
            seed: 6,
            ..won.clone()
        };
        assert_ne!(other.replay().unwrap().status(), Status::Won);
        // O dovadă goală este o partidă neîncepută, orice ar pretinde cine o trimite.
        assert_eq!(
            Proof::parse("PA1~tablou-din-cifre~5~ro~")
                .unwrap()
                .replay()
                .unwrap()
                .status(),
            Status::Playing
        );
        for bad in [
            "",
            "PA2~sudoku~1~ro~",
            "PA1~joc-inexistent~1~ro~",
            "PA1~sudoku~x~ro~",
            "PA1~sudoku~1~ro~zz",
            "PA1~sudoku~1",
        ] {
            assert!(Proof::parse(bad).is_none(), "{bad}");
        }
    }

    #[test]
    fn marathon_runs_five_distinct_stages_and_counts_wins() {
        for seed in 0..12 {
            let mut m = Marathon::new(seed, "ro");
            let mut names = m.stages().to_vec();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), Marathon::STAGES, "seed {seed}");
            assert_eq!(Marathon::new(seed, "ro").stages(), m.stages());
            let mut rng = Rng::new(seed + 9);
            let mut steps = 0;
            while m.status() == Status::Playing {
                // Joacă după indicii unde există; altfel la întâmplare, cu pași de timp.
                match m.hint() {
                    Some((x, y)) if rng.below(8) != 0 => m.click(x, y),
                    _ if m.tick_ms() > 0 => m.tick(),
                    _ => {
                        m.click(rng.below(17), rng.below(13));
                        m.key(&((b'A' + rng.below(26) as u8) as char).to_string());
                        // jocurile de cuvinte
                    }
                }
                if m.tick_ms() > 0 {
                    m.tick();
                }
                steps += 1;
                assert!(
                    steps < 200_000,
                    "seed {seed}: blocat la etapa {} ({})",
                    m.stage() + 1,
                    m.stages()[m.stage()]
                );
            }
            assert_eq!(m.stage() + 1, Marathon::STAGES);
            assert!(m.stages_won() as usize <= Marathon::STAGES);
            assert_eq!(m.status() == Status::Won, m.stages_won() >= 3);
            let end = m.view();
            m.click(0, 0);
            m.tick();
            assert_eq!(m.view(), end);
            for lang in i18n::FULL {
                assert!(!i18n::render(lang, &end.info).contains('{'));
            }
        }
    }

    /// Cine urmează indiciile câștigă: indiciile sunt corecte, nu doar permise.
    #[test]
    fn following_hints_wins_the_games_that_promise_it() {
        for id in [
            "restauratorul",
            "jocul-inventat",
            "arheologul",
            "stinge-luminile",
            "perechi-de-piese",
            "diferente-in-fractal",
            "intrusul-din-fractal",
            "vanatoare-de-cuvinte",
            "tablou-din-cifre",
            "tablou-fractal",
            "echipa-de-drum",
        ] {
            for seed in 0..8 {
                let mut g = create(id, seed, "ro").unwrap();
                let mut steps = 0;
                while g.status() == Status::Playing {
                    match g.hint() {
                        Some((x, y)) => g.click(x, y),
                        None => g.tick(), // echipa de drum: se așteaptă muncitorii
                    }
                    steps += 1;
                    assert!(steps < 5000, "{id} seed {seed}");
                }
                assert_eq!(g.status(), Status::Won, "{id} seed {seed}");
                assert!(
                    g.hint().is_none() || id == "tablou-din-cifre" || id == "tablou-fractal",
                    "{id}: indiciu după final"
                );
            }
        }
    }

    /// În jocurile în timp real, indiciul e un pilot: urmat la fiecare pas, ține partida în viață.
    #[test]
    fn realtime_hints_steer_well() {
        let play = |id: &str, seed: u64, follow: bool| {
            let mut g = create(id, seed, "ro").unwrap();
            let mut ticks = 0;
            while g.status() == Status::Playing && ticks < 6000 {
                if follow {
                    if let Some((x, y)) = g.hint() {
                        g.click(x, y);
                    }
                }
                g.tick();
                ticks += 1;
            }
            g.status()
        };
        let wins = |id: &str, follow: bool| {
            (0..20)
                .filter(|&s| play(id, s, follow) == Status::Won)
                .count()
        };
        let (road, ship, snake) = (
            wins("drumul-fractal", true),
            wins("paznicul-stelar", true),
            wins("sarpele", true),
        );
        println!("pilot din indicii, din 20: drum {road}, paznic {ship}, șarpe {snake}");
        assert_eq!(road, 20);
        assert!(ship > wins("paznicul-stelar", false) && snake > wins("sarpele", false));
    }

    #[test]
    fn daily_seeds_differ_by_day_and_by_game() {
        let day = 20_798; // 11 decembrie 2026
        assert_eq!(daily_seed("sudoku", day), daily_seed("sudoku", day));
        assert_ne!(daily_seed("sudoku", day), daily_seed("sudoku", day + 1));
        assert_ne!(daily_seed("sudoku", day), daily_seed("reversi", day));
        let mut seen: Vec<u64> = (0..365).map(|d| daily_seed("sudoku", day + d)).collect();
        assert!(seen.iter().all(|&s| s < 1_000_000));
        seen.sort();
        seen.dedup();
        assert!(seen.len() >= 360, "prea multe semințe repetate într-un an");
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
                let keys = [
                    "left", "right", "up", "down", "5", "0", "E", "A", "zz", "", "1", "2",
                ];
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
                        assert!(
                            !line.contains('{') && !line.contains('}'),
                            "{} [{lang}]: {line}",
                            e.id
                        );
                    }
                    // Șablonul fără cifre: câte forme distincte are linia.
                    templates.insert(
                        v.info
                            .chars()
                            .filter(|c| !c.is_ascii_digit())
                            .collect::<String>(),
                    );
                }
            }
        }
        println!(
            "i18n: {} forme distincte de linie de informații, verificate în 8 limbi",
            templates.len()
        );
    }
}
