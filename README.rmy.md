# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Romani čhib** · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Jekh arkada ande jekh fajlo.** Bi lovengo · Bi internet · Bi konto.

Versija: 0.35.0 · Agorutno nevjaripen: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 originale khelimata, ramome katar zero ande Rust, so khelen pes ando brauzero ande 2D thaj 3D. Sako khelipen mukhel jekh dovada so sako šaj khelel palem thaj verifikil — bi serverosko, bi reklamengo, bi dikhimasko pala tute.

E nevi verzia rodel pes numaj kana manges: o butono «Rod nevi verzia» ando khelipen (kontaktisarel polyarcade.chiuta.ro) vaj polyarcade check-update ando terminalo (kontaktisarel api.github.com); o serveri dikhel ti IP adresa.

**▶ Khel ando brauzero: <https://polyarcade.chiuta.ro/rmy/>**

## So si les thaj aver naj len

- **Dovade, na skorura.** Jekh khelipen kerdjol jekh harno širo: o khelipen, o seed thaj e miškimata. Kon lel les khelel les palem thaj dikhel čače sa kodo rezultato. Jekh klasamento kerdo kade našti xoxavel pes thaj či trubul konto.
- **Khetane, bi internet.** Turniro ande sala, ko-op duje telefonurenca, štafeta, duelo prin lila: sa phirel prin QR kodura thaj linkura. Jekh baro ekrano sikavel o khelipen, e telefonura khelen les, thaj o gazda verifikil sako dovada.
- **Analiza sar ko šaxo.** Pala jekh khelipen dikhes o miškipen kaj xasardan, sako miškipen peske semnosa, thaj ekzercicja kerde katar tje doša so aven palpale pala dives. E automate khelne so keren kado si sa kodola so mesurin o phariipen.
- **E fraktalura si o kontinuto.** E mapa e nivelurengi si e Mandelbrot multimja: sako punkto si jekh khelipen, thaj e thana so si len anav ande matematika garaven relikve. E scene, e droma thaj o portreto sakone khelimasko aven katar sa kodola formule, na katar xramome patretura.
- **Vi bi ekranosko.** E khelimata pe rindo šaj khelen pes glasosa thaj azbavimasa: e tabla ginavel pes zurales, sako celula si la pesko tono thaj vibracija, thaj sako khelipen kerdjol jekh harni muzika so šaj šunes thaj salvisares.
- **Ramosar tje khelnes.** Ande Arena tu či kheles: ramos varesode regule vaš jekh automato, pala kodo baravdes les prin mutacije. Ando Arxitekto keres nivelura so o automato xasarel. Si programipen, sikado sar khelipen.
- **Khetane, vi bi alava.** Duj khelne šaj kheleven pe jekh tabla bi te vorbin: sako dikhel faqe peskiro paš thaj šaj phenel vareso numa pe peske ćhuvimata (Ćhup). O dovada e khelimasko phirel anda jekh telefono ko aver prin QR kodo, linko vaj vi prin glaso, thaj jekh ekrano e salako dikhel les kade-ar.

## E khelimata

Fraktale Diference · O Fraktalo Intruso · O Arxitekto · E Kerdi Tabla · O Arakhlo Khelipen · Paruvipen e Kuč Barrengo · Dromeski Ekipa · Efta Kolone · Pereki Kotorengi · Bule pe Kolone · Fraktalo Patreto · Patreto anda Numerura · Sap · Fraktalo Drom · Rakhno e Čerxajengo · Turnura pe Drom · Reversi · Reversi vaš Duj · Rodipen e Lavengo · Arakh o Lav · Putera e Dujeske · Sudoku · Lanco khelimatengo · O Restauratori · O Arxeologo · Binaro sahati · Mudar e Lampi · Penaltura · E Gradina · O Maratono

## Sar te astares

1. Putar e pagina e khelimaski. Khanči či instalil pes thaj khanči či mangel pes.
2. Alosar jekh khelipen thaj jekh seed, vaj kikide "Seed e divesesko" te les o khelipen so si sakones adjes.
3. Salvisar e pagina e khelimaski pe tjo telefono vaj pe jekh USB stiko: kerel buti bi internet sode kames.

## Keripen

Rust, bi nijekhe avrutne dependencako; o podo karing o brauzero thaj o 3D renderero si ramome vastesa. Licenca Apache-2.0.

```sh
cargo test --workspace                      # dokumentacija: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room thaj čačipen

PolyArcade astardas katar e žanrura jekhe katalogoske lokhe khelimatengo, numa naj les khanči lestar: nijekh titlo, paramiči, nivelo, patreto vaj linija kodoski. E referencake khelimata nikana či sas deskerkime, mukhle vaj dezasemblime. Sako regula si ramome nevestar thaj učhardi testurenca.

So inke nane: inke či sas verifikime pe čače telefonura; o dikhipen prin glaso thaj azbavipen či sas zumavdo korre labjarnenca; e boldimata či sas dikhle katar dajake vorbitora; o mesurime phariipen ulavel e khelimata numa vaš jekh rig e katalogoski. E grafika si generime, na xramome.

## Dokumentacija

- [docs/GHID.ro.md](docs/GHID.ro.md) — O pherdo tehniko gido (ande rumunikani čhib): sako khelipen thaj funkcija, peske limiturenca
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — E clean-room regula
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historija e versijengi

## Licenca

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Jekh biphandlo personalo projekto · Fără Frontiere · trade-free

Pučhimata thaj korekcije: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
