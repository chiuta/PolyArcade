# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · **Čeština** · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Arkáda v jediném souboru.** Zdarma · Offline · Bez účtu.

Verze: 0.35.0 · Poslední aktualizace: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 původních her, napsaných od nuly v Rustu, hratelných v prohlížeči ve 2D a 3D. Každá hra zanechá důkaz, který může kdokoli znovu přehrát a ověřit — bez serveru, bez reklam, bez sledování.

Nová verze se hledá jen na vaši žádost: tlačítko „Zkontrolovat novou verzi“ ve hře (kontaktuje polyarcade.chiuta.ro) nebo polyarcade check-update v terminálu (kontaktuje api.github.com); server vidí vaši IP adresu.

**▶ Hrát v prohlížeči: <https://polyarcade.chiuta.ro/cs/>**

## Co mají, co jiné nemají

- **Důkazy, ne skóre.** Hra se zredukuje na krátký řetězec: hra, seed a tahy. Kdo ho dostane, přehraje ho a uvidí přesně stejný výsledek. Žebříček postavený takto nelze podvádět a nepotřebuje účet.
- **Společně, bez internetu.** Turnaj v místnosti, spolupráce na dvou telefonech, štafeta, souboj po písmenech: všechno putuje přes QR kódy a odkazy. Velká obrazovka ukazuje hru, telefony ji hrají a hostitel ověřuje každý důkaz.
- **Analýza jako v šachu.** Po hře uvidíte tah, ve kterém jste prohráli, každý tah s hodnocením a cvičení vytvořená z vašich vlastních chyb, která se vrátí za několik dní. Automatičtí hráči, kteří to dělají, jsou titíž, kteří měří obtížnost.
- **Fraktály jsou obsah.** Mapa úrovní je Mandelbrotova množina: každý bod je hra a místa se jmény v matematice ukrývají relikvie. Scény, cesty a portrét každé hry pocházejí ze stejných vzorců, ne z nakreslených obrázků.
- **I bez obrazovky.** Tahové hry lze hrát zvukem a dotykem: deska se čte nahlas, každá buňka má vlastní tón a vibraci a každá hra se stane krátkou skladbou, kterou můžete poslouchat a uložit.
- **Napište si vlastního hráče.** V Aréně nehrajete: napíšete několik pravidel pro automat a pak ho šlechtíte mutacemi. V Architektovi stavíte úrovně, které automat prohraje. Je to programování, podané jako hra.
- **Společně, i beze slov.** Dva hráči mohou sdílet jednu desku, aniž by mluvili: každý vidí jen svou polovinu a může něco říct jen vlastními tahy (Ticho). Důkaz hry putuje z jednoho telefonu na druhý přes QR kód, odkaz nebo dokonce zvukem a obrazovka v místnosti ho ověřuje stejným způsobem.

## Hry

Fraktální rozdíly · Fraktální vetřelec · Architekt · Postavená deska · Vymyšlená hra · Výměna drahokamů · Silniční četa · Sedm sloupců · Páry kamenů · Bubliny ve sloupcích · Fraktální obrázek · Obrázek podle čísel · Had · Fraktální cesta · Strážce hvězd · Věže na stezce · Reversi · Reversi pro dva · Lov slov · Uhodni slovo · Mocniny dvojky · Sudoku · Řetěz her · Restaurátor · Archeolog · Binární hodiny · Zhasni světla · Penaltový rozstřel · Zahrada · Maraton

## Jak začít

1. Otevřete stránku pro hraní. Nic se neinstaluje a nic se nepožaduje.
2. Vyberte hru a seed nebo stiskněte „Seed dne“, abyste dostali hru, kterou mají dnes všichni.
3. Uložte stránku pro hraní do telefonu nebo na USB flash disk: funguje bez internetu, jak dlouho chcete.

## Sestavení

Rust, bez externích závislostí; most do prohlížeče a 3D renderer jsou napsány ručně. Licence Apache-2.0.

```sh
cargo test --workspace                      # dokumentace: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room a upřímnost

PolyArcade vznikl ze žánrů katalogu nenáročných her, ale nic z něj neobsahuje: žádný název, příběh, úroveň, obrázek ani řádek kódu. Referenční hry se nikdy nestahovaly, nespouštěly ani nerozebíraly. Každé pravidlo je napsáno znovu a pokryto testy.

Co ještě není: ještě nebyl ověřen na skutečných telefonech; zvukové a dotykové zobrazení nebyla vyzkoušena s nevidomými uživateli; překlady neprošly kontrolou rodilými mluvčími; naměřená obtížnost rozlišuje hry jen v části katalogu. Grafika je generovaná, ne kreslená.

## Dokumentace

- [docs/GHID.ro.md](docs/GHID.ro.md) — Úplná technická příručka (v rumunštině): každá hra a funkce s jejími omezeními
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Pravidlo čisté místnosti
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historie verzí

## Licence

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Nezávislý osobní projekt · Fără Frontiere · trade-free

Otázky a opravy: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
