# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Nederlands** · [Polski](README.pl.md) · [Українська](README.uk.md) · [Русский](README.ru.md)

**Een speelhal in één bestand.** Gratis · Offline · Geen account.

Versie: 0.29.0 · Laatst bijgewerkt: 2026-12-11

![PolyArcade](web/site/img/joc-3d.webp)

29 originele spellen, vanaf nul geschreven in Rust, speelbaar in de browser in 2D en 3D. Elke partij laat een bewijs achter dat iedereen kan naspelen en controleren — zonder server, reclame of tracking.

**▶ Spelen in de browser: <https://polyarcade.chiuta.ro/nl/>**

## Wat het heeft en andere niet

- **Bewijzen, geen scores.** Een partij komt neer op een korte tekenreeks: het spel, het zaadje en de zetten. Wie haar ontvangt, speelt haar na en ziet precies hetzelfde resultaat. Met zo'n ranglijst kun je niet valsspelen en je hebt geen account nodig.
- **Samen, zonder internet.** Zaaltoernooi, samenwerken op twee telefoons, estafette, duel per brief: alles gaat via QR-codes en links. Een groot scherm toont de partij, de telefoons spelen haar, en de gastheer controleert elk bewijs.
- **Analyse zoals bij schaken.** Na een partij zie je de zet waarmee je verloor, alle zetten met hun tekens, en oefeningen uit je eigen fouten die na dagen terugkomen. De automatische spelers die dit doen, meten ook de moeilijkheid.
- **Fractals zijn de inhoud.** De levelkaart is de Mandelbrotverzameling: elk punt is een partij, en de plekken met een naam in de wiskunde verbergen relikwieën. Scènes, wegen en het portret van elke partij komen uit dezelfde formules, niet uit getekende afbeeldingen.
- **Ook zonder scherm.** Beurtspellen zijn te spelen met geluid en aanraking: het bord wordt voorgelezen, elke cel heeft een eigen toon en trilling, en elke partij wordt een kort muziekstuk dat je kunt beluisteren en opslaan.
- **Schrijf je eigen speler.** In de Arena speel je niet: je schrijft een paar regels voor een automaat en kweekt hem daarna met mutaties. In de Architect bouw je levels die de automaat verliest. Het is programmeren, gebracht als spel.

## De spellen

Fractale verschillen · De fractale indringer · De architect · Het gebouwde bord · Het verzonnen spel · Edelstenen wisselen · De wegploeg · Zeven kolommen · Stenenparen · Bellen in kolommen · Fractale afbeelding · Afbeelding uit getallen · De slang · De fractale weg · De sterrenwachter · Torens langs het pad · Reversi · Reversi voor twee · Woordenjacht · Raad het woord · Machten van twee · Sudoku · Spellenketen · De restaurator · De archeoloog · Lichten uit · Strafschoppen · De tuin · De marathon

## Zo begin je

1. Open de speelpagina. Er wordt niets geïnstalleerd en niets gevraagd.
2. Kies een spel en een zaadje, of druk op "Zaadje van de dag" voor de partij die iedereen vandaag heeft.
3. Bewaar de speelpagina op je telefoon of een USB-stick: ze werkt zonder internet, zo lang je wilt.

## Bouwen

Rust, zonder externe afhankelijkheden; de brug naar de browser en de 3D-renderer zijn met de hand geschreven. Apache-2.0-licentie.

```sh
cargo test --workspace                      # documentatie: docs/
cargo run -p polyarcade -- --list      # terminal
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room en eerlijkheid

PolyArcade vertrok van de genres van een catalogus met casual games, maar bevat er niets uit: geen titel, verhaal, level, afbeelding of regel code. De referentiespellen zijn nooit gedownload, uitgevoerd of uit elkaar gehaald. Elke regel is opnieuw geschreven en door tests gedekt.

Wat het nog niet is: het is nog niet op echte telefoons gecontroleerd; de geluids- en aanraakweergave zijn niet met blinde gebruikers geprobeerd; de vertalingen zijn niet door moedertaalsprekers nagekeken; de gemeten moeilijkheid onderscheidt partijen slechts bij een deel van de spellen. De graphics zijn gegenereerd, niet getekend.

## Documentatie

- [docs/GHID.ro.md](docs/GHID.ro.md) — De volledige technische gids (in het Roemeens): elk spel en elke functie, met haar grenzen
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — De clean-room-regel
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Versiegeschiedenis

## Licentie

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Onafhankelijk persoonlijk project · Fără Frontiere · trade-free

Vragen en correcties: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
