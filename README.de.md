# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Eine Spielhalle in einer einzigen Datei.** Kostenlos · Offline · Ohne Konto.

Version: 0.35.0 · Zuletzt aktualisiert: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 eigene Spiele, von Grund auf in Rust geschrieben, im Browser in 2D und 3D spielbar. Jede Partie hinterlässt einen Beweis, den jeder nachspielen und prüfen kann — ohne Server, Werbung oder Tracking.

Nach einer neuen Version wird nur auf deinen Wunsch gesucht: die Schaltfläche „Nach neuer Version suchen“ im Spiel (kontaktiert polyarcade.chiuta.ro) oder polyarcade check-update im Terminal (kontaktiert api.github.com); der kontaktierte Server sieht deine IP-Adresse.

**▶ Im Browser spielen: <https://polyarcade.chiuta.ro/de/>**

## Was es anders macht

- **Beweise statt Punkte.** Eine Partie ist eine kurze Zeichenkette: Spiel, Startwert und Züge. Wer sie erhält, spielt sie nach und sieht genau dasselbe Ergebnis. Eine so gebaute Rangliste lässt sich nicht fälschen und braucht kein Konto.
- **Gemeinsam, ohne Internet.** Turnier im Saal, Kooperation mit zwei Handys, Staffel, Duell per Brief: Alles läuft über QR-Codes und Links. Ein großer Bildschirm zeigt die Partie, die Handys spielen sie, der Gastgeber prüft jeden Beweis.
- **Analyse wie beim Schach.** Nach der Partie siehst du den Zug, mit dem du verloren hast, alle Züge mit ihren Zeichen und Übungen aus deinen eigenen Fehlern, die nach Tagen wiederkommen. Dieselben automatischen Spieler messen auch die Schwierigkeit.
- **Fraktale sind der Inhalt.** Die Levelkarte ist die Mandelbrot-Menge: Jeder Punkt ist eine Partie, und die Orte mit Namen aus der Mathematik verbergen Relikte. Szenen, Straßen und das Porträt jeder Partie entstehen aus denselben Formeln, nicht aus gezeichneten Bildern.
- **Auch ohne Bildschirm.** Rundenspiele lassen sich über Klang und Berührung spielen: Das Brett wird vorgelesen, jedes Feld hat Ton und Vibration, und jede Partie wird zu einem kurzen Stück zum Anhören und Speichern.
- **Schreib deinen eigenen Spieler.** In der Arena spielst du nicht: Du schreibst ein paar Regeln für einen Automaten und züchtest ihn durch Mutationen. Im Architekten baust du Level, die der Automat verliert. Programmieren, als Spiel verpackt.
- **Gemeinsam, auch ohne Worte.** Zwei Spieler können sich ein Brett teilen, ohne zu reden: Jeder sieht nur seine Hälfte und kann nur durch die eigenen Züge etwas sagen (die Stille). Der Beweis einer Partie wandert per QR-Code, Link oder sogar per Ton von einem Handy zum anderen, und der Bildschirm eines Saals prüft ihn auf dieselbe Weise.

## Die Spiele

Fraktal-Unterschiede · Der Eindringling im Fraktal · Der Architekt · Das gebaute Brett · Das erfundene Spiel · Steintausch · Der Straßentrupp · Sieben Spalten · Steinpaare · Spaltenkugeln · Fraktalbild · Bild aus Zahlen · Die Schlange · Die Fraktalstraße · Der Sternenwächter · Türme am Weg · Reversi · Reversi zu zweit · Wortjagd · Errate das Wort · Zweierpotenzen · Sudoku · Spielekette · Der Restaurator · Der Archäologe · Binäruhr · Lichter aus · Elfmeterschießen · Der Garten · Der Marathon

## So fängst du an

1. Öffne die Spielseite. Nichts wird installiert, nichts wird verlangt.
2. Wähle ein Spiel und einen Startwert oder drücke „Startwert des Tages“, um die Partie zu bekommen, die heute alle haben.
3. Speichere die Spielseite auf dem Handy oder einem USB-Stick: Sie läuft ohne Internet, so lange du willst.

## Bauen

Rust, ohne externe Abhängigkeit; die Brücke zum Browser und der 3D-Renderer sind von Hand geschrieben. Apache-2.0-Lizenz.

```sh
cargo test --workspace                      # dokumentation: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-Room und Ehrlichkeit

PolyArcade ging von den Genres eines Casual-Game-Katalogs aus, enthält aber nichts daraus: keinen Titel, keine Geschichte, kein Level, kein Bild, keine Codezeile. Die Referenzspiele wurden weder heruntergeladen noch ausgeführt oder zerlegt. Jede Regel ist neu geschrieben und durch Tests abgedeckt.

Was es noch nicht ist: Es wurde noch nicht auf echten Handys geprüft; Klang- und Tastansicht wurden nicht mit blinden Nutzern erprobt; die Übersetzungen wurden nicht von Muttersprachlern geprüft; die gemessene Schwierigkeit unterscheidet Partien nur bei einem Teil der Spiele. Die Grafik ist erzeugt, nicht gezeichnet.

## Dokumentation

- [docs/GHID.ro.md](docs/GHID.ro.md) — Der vollständige technische Leitfaden (auf Rumänisch): jedes Spiel und jede Funktion, mit ihren Grenzen
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Die Clean-Room-Regel
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Versionsgeschichte

## Lizenz

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Unabhängiges persönliches Projekt · Fără Frontiere · trade-free

Fragen und Korrekturen: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
