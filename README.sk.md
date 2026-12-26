# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · **Slovenčina** · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Arkáda v jedinom súbore.** Zadarmo · Offline · Bez účtu.

Verzia: 0.35.0 · Posledná aktualizácia: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 pôvodných hier, napísaných od nuly v Ruste, hrateľných v prehliadači v 2D a 3D. Každá hra zanechá dôkaz, ktorý môže ktokoľvek znova prehrať a overiť — bez servera, bez reklám, bez sledovania.

Nová verzia sa hľadá len na vašu žiadosť: tlačidlo „Skontrolovať novú verziu“ v hre (kontaktuje polyarcade.chiuta.ro) alebo polyarcade check-update v termináli (kontaktuje api.github.com); server vidí vašu IP adresu.

**▶ Hrať v prehliadači: <https://polyarcade.chiuta.ro/sk/>**

## Čo má, čo iné nemajú

- **Dôkazy, nie skóre.** Hra sa zredukuje na krátky reťazec: hra, seed a ťahy. Kto ho dostane, prehrá ho a uvidí presne ten istý výsledok. Rebríček postavený takto sa nedá podvádzať a nepotrebuje účet.
- **Spolu, bez internetu.** Turnaj v miestnosti, spolupráca na dvoch telefónoch, štafeta, súboj po písmenách: všetko putuje cez QR kódy a odkazy. Veľká obrazovka ukazuje hru, telefóny ju hrajú a hostiteľ overuje každý dôkaz.
- **Analýza ako v šachu.** Po hre uvidíte ťah, v ktorom ste prehrali, každý ťah s hodnotením a cvičenia vytvorené z vašich vlastných chýb, ktoré sa vrátia o niekoľko dní. Automatickí hráči, ktorí to robia, sú tí istí, ktorí merajú obtiažnosť.
- **Fraktály sú obsah.** Mapa úrovní je Mandelbrotova množina: každý bod je hra a miesta s menami v matematike ukrývajú relikvie. Scény, cesty a portrét každej hry pochádzajú z tých istých vzorcov, nie z nakreslených obrázkov.
- **Aj bez obrazovky.** Ťahové hry sa dajú hrať zvukom a dotykom: doska sa číta nahlas, každá bunka má vlastný tón a vibráciu a každá hra sa stane krátkou skladbou, ktorú môžete počúvať a uložiť.
- **Napíšte si vlastného hráča.** V Aréne nehráte: napíšete niekoľko pravidiel pre automat a potom ho šľachtíte mutáciami. V Architektovi stavate úrovne, ktoré automat prehrá. Je to programovanie, podané ako hra.
- **Spolu, aj bez slov.** Dvaja hráči môžu zdieľať jednu dosku bez rozprávania: každý vidí iba svoju polovicu a môže niečo povedať iba vlastnými ťahmi (Ticho). Dôkaz o hre sa prenáša z jedného telefónu na druhý cez QR kód, odkaz alebo dokonca zvukom a obrazovka v sále ho overí rovnako.

## Hry

Fraktálne rozdiely · Fraktálny votrelec · Architekt · Postavená doska · Vymyslená hra · Výmena drahokamov · Cestárska čata · Sedem stĺpcov · Páry kameňov · Bubliny v stĺpcoch · Fraktálny obrázok · Obrázok podľa čísel · Had · Fraktálna cesta · Strážca hviezd · Veže na chodníku · Reversi · Reversi pre dvoch · Lov slov · Uhádni slovo · Mocniny dvojky · Sudoku · Reťaz hier · Reštaurátor · Archeológ · Binárne hodiny · Zhasni svetlá · Penaltový rozstrel · Záhrada · Maratón

## Ako začať

1. Otvorte stránku na hranie. Nič sa neinštaluje a nič sa nepýta.
2. Vyberte hru a seed alebo stlačte „Seed dňa“, aby ste dostali hru, ktorú majú dnes všetci.
3. Uložte stránku na hranie do telefónu alebo na USB kľúč: funguje bez internetu, ako dlho chcete.

## Zostavenie

Rust, bez externých závislostí; most do prehliadača a 3D renderer sú napísané ručne. Licencia Apache-2.0.

```sh
cargo test --workspace                      # dokumentácia: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room a úprimnosť

PolyArcade vznikol zo žánrov katalógu nenáročných hier, ale nič z neho neobsahuje: žiadny názov, príbeh, úroveň, obrázok ani riadok kódu. Referenčné hry sa nikdy nesťahovali, nespúšťali ani nerozoberali. Každé pravidlo je napísané nanovo a pokryté testami.

Čo ešte nie je: ešte nebol overený na skutočných telefónoch; zvukové a dotykové zobrazenia neboli vyskúšané s nevidiacimi používateľmi; preklady neprešli kontrolou rodenými hovorcami; nameraná obtiažnosť rozlišuje hry len v časti katalógu. Grafika je generovaná, nie kreslená.

## Dokumentácia

- [docs/GHID.ro.md](docs/GHID.ro.md) — Úplná technická príručka (v rumunčine): každá hra a funkcia s jej obmedzeniami
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Pravidlo čistej miestnosti
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — História verzií

## Licencia

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Nezávislý osobný projekt · Fără Frontiere · trade-free

Otázky a opravy: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
