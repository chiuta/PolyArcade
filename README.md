# PolyArcade

[Română](README.ro.md) · **English** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**An arcade in a single file.** Free · Offline · No account.

Version: 0.35.0 · Last updated: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 original games, written from scratch in Rust, playable in the browser in 2D and 3D. Every game leaves a proof that anyone can replay and verify — no server, no ads, no tracking.

A newer version is looked for only when you ask: the “Check for new version” button in the game (contacts polyarcade.chiuta.ro) or polyarcade check-update in the terminal (contacts api.github.com); the server contacted sees your IP address.

**▶ Play in the browser: <https://polyarcade.chiuta.ro/en/>**

## What it has that others don't

- **Proofs, not scores.** A game boils down to a short string: the game, the seed and the moves. Whoever receives it replays it and sees exactly the same result. A ranking built this way cannot be cheated and needs no account.
- **Together, without internet.** A room tournament, two-phone co-op, a relay, a duel by letters: everything travels through QR codes and links. A big screen shows the game, the phones play it, and the host verifies every proof.
- **Chess-style analysis.** After a game you see the move where you lost, every move with its mark, and exercises made from your own mistakes that come back days later. The automatic players doing this are the same ones that measure difficulty.
- **Fractals are the content.** The level map is the Mandelbrot set: every point is a game, and the places with names in mathematics hide relics. Scenes, roads and the portrait of each game come from the same formulas, not from drawn images.
- **Even without a screen.** Turn-based games can be played by sound and touch: the board is read aloud, every cell has its own tone and vibration, and every game becomes a short piece you can listen to and save.
- **Write your own player.** In the Arena you do not play: you write a few rules for an automaton, then breed it through mutations. In the Architect you build levels the automaton loses. It is programming, presented as play.
- **Together, even without words.** Two players can share one board without talking: each sees only their half and can say something only through their own moves (Silence). The proof of a game passes from one phone to another by QR code, link or even by sound, and a hall screen checks it the same way.

## The games

Fractal Differences · The Fractal Intruder · The Architect · The Built Board · The Invented Game · Gem Swap · Road Crew · Seven Columns · Tile Pairs · Column Bubbles · Fractal Picture · Picture by Numbers · Snake · Fractal Road · Star Warden · Towers on the Trail · Reversi · Reversi for Two · Word Hunt · Guess the Word · Powers of Two · Sudoku · Chain of games · The Restorer · The Archaeologist · Binary Clock · Lights Off · Penalty Shootout · The Garden · The Marathon

## How to start

1. Open the play page. Nothing is installed and nothing is asked.
2. Pick a game and a seed, or press "Seed of the day" to get the game everyone has today.
3. Save the play page to your phone or a USB stick: it works without internet for as long as you like.

## Building

Rust, with no external dependency; the browser bridge and the 3D renderer are hand-written. Apache-2.0 licence.

```sh
cargo test --workspace                      # documentation: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room and honesty

PolyArcade started from the genres of a casual-games catalogue but contains nothing from it: no title, story, level, image or line of code. The reference games were never downloaded, run or disassembled. Every rule is written anew and covered by tests.

What it is not yet: it has not yet been verified on real phones; the sound and touch views have not been tried with blind users; the translations have not been reviewed by native speakers; measured difficulty tells games apart for only part of the catalogue. The graphics are generated, not drawn.

## Documentation

- [docs/GHID.ro.md](docs/GHID.ro.md) — The full technical guide (in Romanian): every game and feature, with its limits
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — The clean-room rule
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Version history

## Calitate și securitate / Quality and security

Checked locally on 2026-12-18 with Rust 1.97.0 (stable):

- `cargo fmt --all --check` — ok (after `cargo fmt`)
- `cargo clippy --workspace --all-targets -- -D warnings` — ok (0 warnings): auto-fixes (`is_multiple_of`, `map_or`, `div_ceil`, precedence) plus targeted `#[allow]` for index-loops, `to_*` method names and one complex return type, with no behaviour change
- `cargo test --workspace` — ok (121 tests passed, 0 failed)
- `cargo audit` — not run (tool not installed in the build environment); Dependabot watches Cargo and GitHub Actions dependencies weekly.

Report vulnerabilities privately, see [SECURITY.md](SECURITY.md).

## Licence

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · An independent personal project · Fără Frontiere · trade-free

Questions and corrections: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
