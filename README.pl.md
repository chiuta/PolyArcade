# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · **Polski** · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Salon gier w jednym pliku.** Za darmo · Offline · Bez konta.

Wersja: 0.35.0 · Ostatnia aktualizacja: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 oryginalnych gier, napisanych od zera w Rust, grywalnych w przeglądarce w 2D i 3D. Każda partia zostawia dowód, który każdy może odtworzyć i sprawdzić — bez serwera, reklam i śledzenia.

Nowa wersja jest szukana tylko na twoje życzenie: przycisk „Sprawdź nową wersję” w grze (łączy się z polyarcade.chiuta.ro) lub polyarcade check-update w terminalu (łączy się z api.github.com); serwer widzi twój adres IP.

**▶ Graj w przeglądarce: <https://polyarcade.chiuta.ro/pl/>**

## Co ma, a czego inne nie mają

- **Dowody, nie wyniki.** Partia sprowadza się do krótkiego ciągu: gra, ziarno i ruchy. Kto go dostanie, odtwarza partię i widzi dokładnie ten sam wynik. W takim rankingu nie da się oszukać i nie potrzeba konta.
- **Razem, bez internetu.** Turniej na sali, współpraca na dwóch telefonach, sztafeta, pojedynek listowny: wszystko idzie przez kody QR i linki. Duży ekran pokazuje partię, telefony w nią grają, a gospodarz sprawdza każdy dowód.
- **Analiza jak w szachach.** Po partii widzisz ruch, którym przegrałeś, wszystkie ruchy z ich znakami oraz ćwiczenia z własnych błędów, które wracają po kilku dniach. Automatyczni gracze, którzy to robią, mierzą też trudność.
- **Fraktale są treścią.** Mapą poziomów jest zbiór Mandelbrota: każdy punkt to partia, a miejsca mające nazwy w matematyce kryją relikty. Sceny, drogi i portret każdej partii powstają z tych samych wzorów, nie z rysowanych obrazków.
- **Nawet bez ekranu.** W gry turowe można grać dźwiękiem i dotykiem: plansza jest czytana na głos, każda komórka ma własny ton i wibrację, a każda partia staje się krótkim utworem, którego można posłuchać i który można zapisać.
- **Napisz własnego gracza.** Na Arenie nie grasz: piszesz kilka reguł dla automatu, a potem hodujesz go przez mutacje. W Architekcie budujesz poziomy, które automat przegrywa. To programowanie podane jako zabawa.
- **Razem, nawet bez słów.** Dwóch graczy może dzielić jedną planszę bez rozmowy: każdy widzi tylko swoją połowę i może coś powiedzieć wyłącznie własnymi ruchami (Cisza). Dowód partii przechodzi z jednego telefonu na drugi przez kod QR, link, a nawet dźwiękiem, a ekran w sali sprawdza go w ten sam sposób.

## Gry

Fraktalne różnice · Fraktalny intruz · Architekt · Zbudowana plansza · Wymyślona gra · Zamiana klejnotów · Ekipa drogowa · Siedem kolumn · Pary kamieni · Bąbelki w kolumnach · Obraz fraktalny · Obraz z liczb · Wąż · Fraktalna droga · Strażnik gwiazd · Wieże przy szlaku · Reversi · Reversi we dwoje · Polowanie na słowa · Zgadnij słowo · Potęgi dwójki · Sudoku · Łańcuch gier · Restaurator · Archeolog · Zegar binarny · Zgaś światła · Rzuty karne · Ogród · Maraton

## Jak zacząć

1. Otwórz stronę gry. Nic się nie instaluje i o nic się nie pyta.
2. Wybierz grę i ziarno albo naciśnij "Ziarno dnia", aby dostać partię, którą dziś mają wszyscy.
3. Zapisz stronę gry na telefonie albo pendrivie: działa bez internetu tak długo, jak chcesz.

## Budowanie

Rust, bez żadnych zewnętrznych zależności; most do przeglądarki i renderer 3D są napisane ręcznie. Licencja Apache-2.0.

```sh
cargo test --workspace                      # dokumentacja: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room i uczciwość

PolyArcade wyszło od gatunków z katalogu gier casualowych, ale nie zawiera z niego niczego: żadnego tytułu, fabuły, poziomu, obrazka ani linii kodu. Gier wzorcowych nigdy nie pobierano, nie uruchamiano ani nie dezasemblowano. Każda reguła jest napisana od nowa i pokryta testami.

Czym jeszcze nie jest: nie zostało jeszcze sprawdzone na prawdziwych telefonach; widoków dźwiękowego i dotykowego nie wypróbowano z niewidomymi użytkownikami; tłumaczeń nie przejrzeli rodzimi użytkownicy języków; zmierzona trudność rozróżnia partie tylko w części gier. Grafika jest generowana, nie rysowana.

## Dokumentacja

- [docs/GHID.ro.md](docs/GHID.ro.md) — Pełny przewodnik techniczny (po rumuńsku): każda gra i funkcja, z jej ograniczeniami
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Zasada clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historia wersji

## Licencja

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Niezależny projekt osobisty · Fără Frontiere · trade-free

Pytania i poprawki: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
