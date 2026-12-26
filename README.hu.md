# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar** · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Játékterem egyetlen fájlban.** Ingyenes · Offline · Fiók nélkül.

Verzió: 0.35.0 · Utolsó frissítés: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 saját játék, az alapoktól Rustban írva, böngészőben 2D-ben és 3D-ben játszható. Minden játszma bizonyítékot hagy, amelyet bárki újrajátszhat és ellenőrizhet — szerver, reklám és követés nélkül.

Új verziót csak a te kérésedre keresünk: a játék „Új verzió keresése” gombja (a polyarcade.chiuta.ro-hoz kapcsolódik) vagy a polyarcade check-update parancs a terminálban (az api.github.com-hoz kapcsolódik); a megkeresett szerver látja az IP-címedet.

**▶ Játék a böngészőben: <https://polyarcade.chiuta.ro/hu/>**

## Amiben más

- **Bizonyíték, nem pontszám.** Egy játszma egy rövid karakterlánc: a játék, a mag és a lépések. Aki megkapja, újrajátssza, és pontosan ugyanazt az eredményt látja. Az így készült ranglista nem csalható, és nem kell hozzá fiók.
- **Együtt, internet nélkül.** Termi bajnokság, kéttelefonos együttműködés, váltó, levelezős párbaj: minden QR-kódokon és linkeken megy. A nagy képernyő mutatja a játszmát, a telefonok játsszák, a házigazda minden bizonyítékot ellenőriz.
- **Elemzés, mint a sakkban.** A játszma után látod a lépést, ahol veszítettél, minden lépést a jelével, és a saját hibáidból készült feladatokat, amelyek napok múlva visszatérnek. Ugyanezek az automata játékosok mérik a nehézséget is.
- **A fraktál a tartalom.** A pályatérkép a Mandelbrot-halmaz: minden pont egy játszma, a matematikában névvel bíró helyek ereklyéket rejtenek. A jelenetek, az utak és minden játszma portréja ugyanazokból a képletekből születik, nem rajzolt képekből.
- **Képernyő nélkül is.** A körökre osztott játékok hanggal és érintéssel is játszhatók: a táblát felolvassa, minden mezőnek saját hangja és rezgése van, és minden játszmából rövid zenemű lesz, amely meghallgatható és elmenthető.
- **Írd meg a saját játékosodat.** Az arénában nem te játszol: szabályokat írsz egy automatának, majd mutációkkal tenyészted. Az építészben olyan pályákat építesz, amelyeket az automata elveszít. Programozás, játékként tálalva.
- **Együtt, szavak nélkül is.** Két játékos beszélgetés nélkül osztozhat egy táblán: mindegyik csak a saját felét látja, és csak a lépéseivel üzenhet (a Csend). Egy játszma bizonyítéka QR-kóddal, linkkel vagy akár hanggal jut át egyik telefonról a másikra, a terem képernyője pedig ugyanígy ellenőrzi.

## A játékok

Fraktálkülönbségek · Betolakodó a fraktálban · Az építész · A megépített tábla · A kitalált játék · Kőcsere · Útépítő brigád · Hét oszlop · Lappárok · Oszlopgolyók · Fraktálkép · Kép számokból · A kígyó · Fraktálút · A csillagőr · Tornyok az úton · Reversi · Reversi kettesben · Szóvadászat · Találd ki a szót · Kettő hatványai · Szudoku · Játéklánc · A restaurátor · A régész · Bináris óra · Oltsd le a lámpákat · Tizenegyespárbaj · A kert · A maraton

## Így kezdd

1. Nyisd meg a játékoldalt. Semmit sem kell telepíteni vagy megadni.
2. Válassz játékot és magot, vagy nyomd meg „A nap magja” gombot, hogy azt a játszmát kapd, amit ma mindenki.
3. Mentsd el a játékoldalt a telefonodra vagy pendrive-ra: internet nélkül is működik, ameddig csak akarod.

## Fordítás

Rust, külső függőség nélkül; a böngészőhíd és a 3D megjelenítő kézzel írt. Apache-2.0 licenc.

```sh
cargo test --workspace                      # dokumentáció: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room és őszinteség

A PolyArcade egy alkalmi játékkatalógus műfajaiból indult, de semmit sem tartalmaz belőle: sem címet, sem történetet, sem pályát, sem képet, sem kódsort. A referenciajátékokat nem töltöttük le, nem futtattuk és nem fejtettük vissza. Minden szabály újra van írva, és tesztek fedik.

Ami még nem: valódi telefonokon még nem ellenőriztük; a hang- és tapintásos nézetet nem próbálták ki vak felhasználók; a fordításokat nem nézték át anyanyelvűek; a mért nehézség csak a játékok egy részénél különbözteti meg a játszmákat. A grafika generált, nem rajzolt.

## Dokumentáció

- [docs/GHID.ro.md](docs/GHID.ro.md) — A teljes műszaki útmutató (románul): minden játék és funkció, a korlátaival
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — A clean-room szabály
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Verziótörténet

## Licenc

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Független személyes projekt · Fără Frontiere · trade-free

Kérdések és javítások: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
