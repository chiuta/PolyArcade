# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · **Hrvatski** · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Arkada u jednoj datoteci.** Besplatno · Izvan mreže · Bez računa.

Verzija: 0.35.0 · Zadnje ažuriranje: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 originalnih igara, napisanih od nule u Rustu, koje se igraju u pregledniku u 2D-u i 3D-u. Svaka igra ostavlja dokaz koji svatko može ponoviti i provjeriti — bez poslužitelja, bez reklama, bez praćenja.

Nova verzija traži se samo na vaš zahtjev: gumb „Provjeri novu verziju” u igri (kontaktira polyarcade.chiuta.ro) ili polyarcade check-update u terminalu (kontaktira api.github.com); poslužitelj vidi vašu IP adresu.

**▶ Igraj u pregledniku: <https://polyarcade.chiuta.ro/hr/>**

## Što ima, a drugi nemaju

- **Dokazi, ne rezultati.** Igra se svodi na kratki niz znakova: igru, početni broj i poteze. Tko ga primi, ponovi ga i vidi točno isti ishod. Ljestvica izgrađena na taj način ne može se prevariti i ne treba račun.
- **Zajedno, bez interneta.** Turnir u dvorani, suradnja na dva telefona, štafeta, dvoboj slovima: sve putuje QR kodovima i vezama. Veliki zaslon prikazuje igru, telefoni je igraju, a domaćin provjerava svaki dokaz.
- **Analiza kao u šahu.** Nakon igre vidite potez u kojem ste izgubili, svaki potez s njegovom oznakom i vježbe izrađene od vaših vlastitih grešaka koje se vraćaju nakon nekoliko dana. Automatski igrači koji to rade isti su oni koji mjere težinu.
- **Fraktali su sadržaj.** Karta razina je Mandelbrotov skup: svaka točka je igra, a mjesta s imenima u matematici kriju relikvije. Scene, ceste i portret svake igre dolaze iz istih formula, a ne iz nacrtanih slika.
- **Čak i bez zaslona.** Igre na poteze mogu se igrati zvukom i dodirom: ploča se čita naglas, svako polje ima svoj ton i vibraciju, a svaka igra postaje kratka skladba koju možete slušati i spremiti.
- **Napišite vlastitog igrača.** U Areni ne igrate: pišete nekoliko pravila za automat, a zatim ga uzgajate mutacijama. U Arhitektu gradite razine koje automat gubi. To je programiranje predstavljeno kao igra.
- **Zajedno, čak i bez riječi.** Dvoje igrača može dijeliti jednu ploču bez razgovora: svatko vidi samo svoju polovicu i može išta reći samo vlastitim potezima (Tišina). Dokaz igre putuje s jednog telefona na drugi QR kodom, vezom ili čak zvukom, a zaslon u dvorani provjerava ga na isti način.

## Igre

Fraktalne razlike · Fraktalni uljez · Arhitekt · Izgrađena ploča · Izmišljena igra · Zamjena dragulja · Cestovna ekipa · Sedam stupaca · Parovi pločica · Stupčasti mjehurići · Fraktalna slika · Slika po brojevima · Zmija · Fraktalna cesta · Zvjezdani čuvar · Tornjevi na stazi · Reversi · Reversi za dvoje · Lov na riječi · Pogodi riječ · Potencije broja dva · Sudoku · Lanac igara · Restaurator · Arheolog · Binarni sat · Ugasi svjetla · Raspucavanje jedanaesteraca · Vrt · Maraton

## Kako započeti

1. Otvorite stranicu za igru. Ništa se ne instalira i ništa se ne traži.
2. Odaberite igru i početni broj ili pritisnite „Početni broj dana“ da dobijete igru koju danas svi imaju.
3. Spremite stranicu za igru na telefon ili USB stick: radi bez interneta koliko god želite.

## Izgradnja

Rust, bez vanjskih ovisnosti; most prema pregledniku i 3D prikazivač napisani su ručno. Licenca Apache-2.0.

```sh
cargo test --workspace                      # dokumentacija: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room i iskrenost

PolyArcade je krenuo od žanrova kataloga ležernih igara, ali ne sadrži ništa iz njega: ni naslov, ni priču, ni razinu, ni sliku, ni redak koda. Referentne igre nikada nisu preuzete, pokrenute ni rastavljene. Svako je pravilo napisano iznova i pokriveno testovima.

Što još nije: još nije provjeren na pravim telefonima; zvučni i dodirni prikaz nisu isprobani sa slijepim korisnicima; prijevode nisu pregledali izvorni govornici; izmjerena težina razlikuje igre samo za dio kataloga. Grafika je generirana, ne crtana.

## Dokumentacija

- [docs/GHID.ro.md](docs/GHID.ro.md) — Cjeloviti tehnički vodič (na rumunjskom): svaka igra i značajka, s njezinim ograničenjima
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Pravilo clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Povijest verzija

## Licenca

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Neovisan osobni projekt · Fără Frontiere · trade-free

Pitanja i ispravci: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
