# PolyArcade

Colecție de jocuri originale, scrise clean-room în Rust, care rulează identic pe desktop și în browser (WebAssembly). Modelul este PolyTabletop: un catalog, câte un motor pe familie de mecanici, fiecare joc o mașină de stări deterministă.

Harta genurilor vine din catalogul gametop.com. De acolo nu se preia nimic altceva: nici titluri, nici niveluri, nici grafică, nici cod. Vezi `catalog/`.

## Stare (v0.7.0)

| Familie | Motor | Jocuri jucabile |
| --- | --- | --- |
| F1 Scene | `engine-scenes` | Diferențe în fractal (două imagini Julia, șase diferențe) |
| F2 Grilă | `engine-grid` | Schimb de pietre (potrivire de trei, 1.500 de puncte în 20 de mutări) |
| F3 Gestiune | `engine-crew` | Echipa de drum (muncitori, resurse, obstacole, limită de timp) |
| F4 Cărți | `engine-cards` | Șapte coloane |
| F5 Piese | `engine-tiles` | Perechi de piese (așezări generate, mereu rezolvabile) |
| F6 Bile | `engine-bubbles` | Bile pe coloane (tun pe coloane, tavan care coboară) |
| F7 Imagine | `engine-picture` | Tablou din cifre (nonogramă 8×8), Tablou fractal (Sierpinski, covor, Julia) |
| F9 Curse | `engine-race` | Drumul fractal (traseu din deplasarea punctului de mijloc) |
| F8 Arcade | `engine-arcade` | Șarpele (primul joc în timp real) |
| F10 Tir | `engine-shooter` | Paznicul stelar (shooter vertical, 40 de intruși) |
| F11 Apărare | `engine-defense` | Turnuri pe traseu (8 valuri, traseu generat) |
| F12 Masă | `engine-board` | Reversi împotriva calculatorului |
| F13 Cuvinte | `engine-words` | Vânătoare de cuvinte, Ghicește cuvântul |
| F14 Logică | `engine-logic` | Puteri de doi, Sudoku (soluție unică), Stinge luminile |
| F15 Sport | `engine-sport` | Lovituri de departajare (tragi și aperi, cinci serii, apoi moarte subită) |
| F16 Simulare | `engine-sim` | Grădina (două culturi, sezon de 105 zile) |

Toate cele șaisprezece familii au cel puțin un joc; `catalog/SUMAR.md` arată câte titluri din inventar cad în fiecare.

Limite cunoscute ale acestei versiuni:

- desenul este o grilă de celule (terminal și canvas 2D); stratul `wgpu` din specificație nu este scris încă;
- textele de interfață sunt în română și engleză; celelalte 25 de limbi din `LANGS` cad pe engleză;
- listele de cuvinte sunt scurte și fără diacritice;
- textele din timpul jocului (linia de informații) sunt doar în română, chiar și cu `--lang en`;
- Lovituri de departajare e singurul sport și nu are fizică de minge;
- Diferențe în fractal acoperă din familia scenelor doar varianta „găsește diferențele”, fără poveste, inventar și mini-jocuri;
- Drumul fractal are viteză constantă și niciun adversar;
- Echipa de drum are două resurse și două feluri de obstacole, fără clădiri;
- Grădina are două culturi și niciun eveniment (vreme, dăunători);
- Turnuri pe traseu are un singur tip de turn și un singur tip de inamic;
- Paznicul stelar are un singur tip de intrus, care coboară drept;
- Bile pe coloane trage drept în sus, pe coloană, nu sub unghi;
- Reversi are un adversar simplu, de un singur nivel;
- în terminal, Șarpele avansează un pas la fiecare linie introdusă;
- Schimb de pietre are un singur tip de nivel (țintă de scor), fără obstacole și bonusuri;
- Tablou din cifre acceptă orice desen care respectă cifrele; soluția nu este garantat unică;
- Șapte coloane împarte cărțile la întâmplare, fără garanția că partida se poate câștiga.

## Fractali

`polyarcade_core::fractal` generează conținut fără nicio imagine desenată de mână: mulțimi Julia pentru scene și tablouri, triunghiul și covorul lui Sierpinski pentru tablouri, deplasarea punctului de mijloc pentru trasee. Se folosesc doar adunări și înmulțiri, deci rezultatul e identic pe desktop și în WebAssembly.

## Rulare

```sh
cargo test --workspace                 # toate testele
cargo run -p polyarcade                # lansatorul de terminal
cargo run -p polyarcade -- sudoku --seed 42 --lang ro
cargo run -p polyarcade -- --list

rustup target add wasm32-unknown-unknown
bash tools/build-web.sh                # dist/index.html, pagină unică, offline
node tools/smoke-web.mjs               # probă a modulului web
```

Aceeași sămânță dă aceeași partidă pe toate platformele.

## Structură

```
crates/core           contractul Game, generatorul determinist, vederea pe grilă, texte
crates/engine-*       câte un motor pe familie, fără dependențe între ele
crates/catalog        lista jocurilor și fabrica de partide
crates/app-term       lansatorul de terminal (binarul `polyarcade`)
crates/app-web        modulul WebAssembly, fără wasm-bindgen
web/index.html        interfața de browser
catalog/              inventarul T0: titluri de referință, clasificate pe familii
tools/                construcția web, proba web, generatorul de inventar
```

Un joc nou implementează `polyarcade_core::Game` (vedere, clic, tastă, stare, opțional `tick` pentru timp real) și primește o intrare în `crates/catalog`. Nu există dependențe externe.

## Licență

Apache-2.0.
