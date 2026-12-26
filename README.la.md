# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · **Latina**

**Porticus ludorum in fasciculo unico.** Gratis · Sine nexu · Sine ratione.

Versio: 0.35.0 · Novissime renovatum: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 ludi proprii, lingua Rust ab integro scripti, in navigatro 2D et 3D ludendi. Quisque ludus probationem relinquit quam quilibet iterare et verificare potest — sine servitro, sine praeconiis, sine vestigatione.

Nova editio solum te rogante quaeritur: bulla „Novam editionem quaere” in ludo (polyarcade.chiuta.ro adit) aut polyarcade check-update in terminali (api.github.com adit); servitrum inscriptionem tuam IP videt.

**▶ In navigatro lude: <https://polyarcade.chiuta.ro/la/>**

## Quid habeat quod ceteri non habent

- **Probationes, non puncta.** Ludus in brevem seriem signorum redigitur: ludus, semen, motus. Qui eam accipit iterat et eundem prorsus exitum videt. Ordo sic factus falli non potest nec ratione eget.
- **Una, sine interreti.** Certamen conclavis, cooperatio duorum telephonorum, cursus per vices, duellum per litteras: omnia per codices QR et nexus eunt. Scrinium magnum ludum ostendit, telephona eum ludunt, et hospes quamque probationem verificat.
- **Analysis more scaccorum.** Post ludum vides motum quo amisisti, quemque motum cum nota sua, et exercitationes ex erroribus tuis factas quae post dies redeunt. Lusores automatici qui hoc faciunt iidem sunt qui difficultatem metiuntur.
- **Fractalia ipsa materia sunt.** Mappa graduum copia Mandelbrotiana est: quodque punctum ludus est, et loca quae in mathematica nomina habent reliquias celant. Scaenae, viae et effigies cuiusque ludi ex iisdem formulis oriuntur, non ex imaginibus pictis.
- **Etiam sine scrinio.** Ludi per vices sono et tactu ludi possunt: tabula clara voce legitur, quaeque cellula suum sonum et vibrationem habet, et quisque ludus fit breve carmen quod audire et servare potes.
- **Lusorem tuum scribe.** In Arena non ludis: paucas regulas automato scribis, deinde id per mutationes propagas. In Architecto gradus struis in quibus automaton vincitur. Programmatio est, ludi specie.
- **Una, etiam sine verbis.** Duo lusores unam tabulam sine sermone communicare possunt: uterque suam tantum partem videt et nonnisi per motus suos aliquid dicere potest (Silentium). Probatio ludi ab uno telephono ad alterum per codicem QR, per nexum vel etiam per sonum transit, et scrinium conclavis eam eodem modo verificat.

## Ludi

Differentiae Fractales · Intrusor Fractalis · Architectus · Tabula Structa · Ludus Excogitatus · Gemmae Permutandae · Viarum Munitores · Septem Columnae · Paria Tesserarum · Bullae in Columnis · Pictura Fractalis · Pictura e Numeris · Serpens · Via Fractalis · Custos Stellarum · Turres ad Semitam · Reversi · Reversi Duobus · Venatio Verborum · Verbum Divina · Potestates Binarii · Sudoku · Catena ludorum · Restitutor · Archaeologus · Horologium binarium · Lumina Exstincta · Ictus Poenales · Hortus · Marathon

## Quomodo incipias

1. Paginam ludi aperi. Nihil instituitur, nihil quaeritur.
2. Ludum et semen elige, vel preme "Semen diei" ut ludum accipias quem hodie omnes habent.
3. Paginam ludi in telephono vel in clave USB serva: sine interreti valet quamdiu libet.

## Compilatio

Rust, sine ulla dependentia externa; pons navigatri et redditor 3D manu scripti sunt. Licentia Apache-2.0.

```sh
cargo test --workspace                      # documenta: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room et probitas

PolyArcade a generibus catalogi ludorum levium profectum est, sed nihil ex eo continet: nullum titulum, fabulam, gradum, imaginem, versum codicis. Ludi exemplares numquam deprompti, acti aut resoluti sunt. Quaeque regula denuo scripta et examinibus tecta est.

Quid nondum sit: in telephonis veris nondum verificatum est; aspectus soni et tactus cum usoribus caecis non temptati sunt; translationes a locutoribus nativis non recognitae sunt; difficultas mensa ludos in parte tantum catalogi distinguit. Graphica generata sunt, non picta.

## Documenta

- [docs/GHID.ro.md](docs/GHID.ro.md) — Enchiridion technicum plenum (Dacoromanice): quisque ludus et functio, cum finibus suis
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Regula clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historia versionum

## Licentia

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Inceptum privatum sui iuris · Fără Frontiere · trade-free

Quaestiones et correctiones: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
