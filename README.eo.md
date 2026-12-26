# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · **Esperanto** · [Latina](README.la.md)

**Ludhalo en unu sola dosiero.** Senpaga · Senreta · Sen konto.

Versio: 0.35.0 · Laste ĝisdatigita: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 originalaj ludoj, skribitaj de nulo en Rust, ludeblaj en la retumilo en 2D kaj 3D. Ĉiu ludo lasas pruvon, kiun ĉiu povas reludi kaj kontroli — sen servilo, sen reklamoj, sen spurado.

Nova versio estas serĉata nur laŭ via peto: la butono „Serĉi novan version“ en la ludo (kontaktas polyarcade.chiuta.ro) aŭ polyarcade check-update en la terminalo (kontaktas api.github.com); la servilo vidas vian IP-adreson.

**▶ Ludi en la retumilo: <https://polyarcade.chiuta.ro/eo/>**

## Kion ĝi havas, kion aliaj ne havas

- **Pruvoj, ne poentoj.** Ludo reduktiĝas al mallonga ĉeno: la ludo, la semo kaj la movoj. Kiu ĝin ricevas, reludas ĝin kaj vidas precize la saman rezulton. Rangotabelo konstruita tiel ne povas esti trompita kaj ne bezonas konton.
- **Kune, sen interreto.** Ĉambra turniro, dutelefona kunlaboro, relajso, duelo per literoj: ĉio vojaĝas per QR-kodoj kaj ligiloj. Granda ekrano montras la ludon, la telefonoj ludas ĝin, kaj la gastiganto kontrolas ĉiun pruvon.
- **Analizo laŭ ŝaka stilo.** Post ludo vi vidas la movon, kie vi perdis, ĉiun movon kun ĝia noto, kaj ekzercojn faritajn el viaj propraj eraroj, kiuj revenas post tagoj. La aŭtomataj ludantoj, kiuj tion faras, estas la samaj, kiuj mezuras la malfacilecon.
- **Fraktaloj estas la enhavo.** La nivela mapo estas la aro de Mandelbrot: ĉiu punkto estas ludo, kaj la lokoj kun nomoj en matematiko kaŝas relikvojn. Scenoj, vojoj kaj la portreto de ĉiu ludo venas el la samaj formuloj, ne el desegnitaj bildoj.
- **Eĉ sen ekrano.** Vicaj ludoj povas esti ludataj per sono kaj tuŝo: la tabulo estas laŭte legata, ĉiu ĉelo havas sian tonon kaj vibradon, kaj ĉiu ludo fariĝas mallonga peco, kiun oni povas aŭskulti kaj konservi.
- **Skribu vian propran ludanton.** En la Areno vi ne ludas: vi skribas kelkajn regulojn por aŭtomato, poste bredas ĝin per mutacioj. En la Arkitekto vi konstruas nivelojn, kiujn la aŭtomato malvenkas. Tio estas programado, prezentita kiel ludo.
- **Kune, eĉ sen vortoj.** Du ludantoj povas dividi unu tabulon sen paroli: ĉiu vidas nur sian duonon kaj povas diri ion nur per siaj propraj movoj (Silento). La pruvo de ludo pasas de unu telefono al alia per QR-kodo, ligilo aŭ eĉ per sono, kaj ĉambra ekrano kontrolas ĝin same.

## La ludoj

Fraktaj Diferencoj · La Frakta Entrudiĝinto · La Arkitekto · La Konstruita Tabulo · La Inventita Ludo · Gem-Interŝanĝo · Vojlaboristoj · Sep Kolumnoj · Parigo de Breketoj · Kolumnaj Vezikoj · Frakta Bildo · Bildo laŭ Nombroj · Serpento · Frakta Vojo · Stelgardisto · Turoj sur la Vojeto · Reversi · Reversi por Du · Vortoĉaso · Diveni la Vorton · Potencoj de Du · Sudoku · Ĉeno de ludoj · La Restaŭristo · La Arkeologo · Duuma horloĝo · Lumoj Estingitaj · Punpafoj · La Ĝardeno · La Maratono

## Kiel komenci

1. Malfermu la ludpaĝon. Nenio estas instalata kaj nenio estas petata.
2. Elektu ludon kaj semon, aŭ premu "Semo de la tago" por ricevi la ludon, kiun ĉiuj havas hodiaŭ.
3. Konservu la ludpaĝon sur via telefono aŭ USB-bastono: ĝi funkcias sen interreto tiel longe, kiel vi volas.

## Konstruado

Rust, sen ekstera dependeco; la ponto al la retumilo kaj la 3D-bildigilo estas mane skribitaj. Licenco Apache-2.0.

```sh
cargo test --workspace                      # dokumentaro: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room kaj honesteco

PolyArcade komenciĝis el la ĝenroj de katalogo de senpretendaj ludoj, sed enhavas nenion el ĝi: neniun titolon, rakonton, nivelon, bildon aŭ linion de kodo. La referencaj ludoj neniam estis elŝutitaj, rulitaj aŭ malmuntitaj. Ĉiu regulo estas skribita denove kaj kovrita per testoj.

Kio ĝi ankoraŭ ne estas: ĝi ankoraŭ ne estas kontrolita sur realaj telefonoj; la sonaj kaj tuŝaj vidoj ne estis provitaj kun blindaj uzantoj; la tradukoj ne estis reviziitaj de denaskaj parolantoj; la mezurita malfacileco distingas ludojn nur por parto de la katalogo. La grafikaĵoj estas generitaj, ne desegnitaj.

## Dokumentaro

- [docs/GHID.ro.md](docs/GHID.ro.md) — La plena teknika gvidilo (en la rumana): ĉiu ludo kaj funkcio, kun siaj limoj
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — La clean-room regulo
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historio de versioj

## Licenco

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Sendependa persona projekto · Fără Frontiere · trade-free

Demandoj kaj korektoj: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
