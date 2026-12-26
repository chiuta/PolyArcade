# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · **Shqip** · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Një arkadë në një skedar të vetëm.** Falas · Pa internet · Pa llogari.

Versioni: 0.35.0 · Përditësuar së fundi: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 lojëra origjinale, shkruar nga e para në Rust, të luajtshme në shfletues në 2D dhe 3D. Çdo lojë le një provë që kushdo mund ta riluajë dhe ta verifikojë — pa server, pa reklama, pa gjurmim.

Versioni i ri kërkohet vetëm kur e kërkon ti: butoni „Kontrollo për version të ri” në lojë (kontakton polyarcade.chiuta.ro) ose polyarcade check-update në terminal (kontakton api.github.com); serveri sheh adresën tënde IP.

**▶ Luaj në shfletues: <https://polyarcade.chiuta.ro/sq/>**

## Çfarë ka ai që të tjerët nuk e kanë

- **Prova, jo pikë.** Një lojë reduktohet në një varg të shkurtër: loja, fara dhe lëvizjet. Kushdo që e merr e riluan dhe sheh saktësisht të njëjtin rezultat. Një renditje e ndërtuar kështu nuk mund të mashtrohet dhe nuk kërkon llogari.
- **Së bashku, pa internet.** Një turne salle, bashkëpunim me dy telefona, një stafetë, një duel me shkronja: gjithçka udhëton nëpërmjet kodeve QR dhe lidhjeve. Një ekran i madh e shfaq lojën, telefonat e luajnë, dhe nikoqiri verifikon çdo provë.
- **Analizë në stilin e shahut.** Pas një loje sheh lëvizjen ku humbe, çdo lëvizje me notën e saj, dhe ushtrime të bëra nga gabimet e tua që kthehen ditë më vonë. Lojtarët automatikë që e bëjnë këtë janë të njëjtët që matin vështirësinë.
- **Fraktalet janë përmbajtja.** Harta e niveleve është bashkësia e Mandelbrotit: çdo pikë është një lojë, dhe vendet me emra në matematikë fshehin relike. Skenat, rrugët dhe portreti i çdo loje vijnë nga të njëjtat formula, jo nga imazhe të vizatuara.
- **Edhe pa ekran.** Lojërat me radhë mund të luhen me zë dhe prekje: tabela lexohet me zë, çdo qelizë ka tonin dhe dridhjen e vet, dhe çdo lojë bëhet një pjesë e shkurtër që mund ta dëgjosh dhe ta ruash.
- **Shkruaj lojtarin tënd.** Në Arenë nuk luan: shkruan disa rregulla për një automat, pastaj e shumon përmes mutacioneve. Te Arkitekti ndërton nivele që automati i humbet. Është programim, i paraqitur si lojë.
- **Së bashku, edhe pa fjalë.** Dy lojtarë mund ta ndajnë një tabelë pa folur: secili sheh vetëm gjysmën e vet dhe mund të thotë diçka vetëm përmes lëvizjeve të veta (Heshtje). Prova e një loje kalon nga një telefon te tjetri me kod QR, me lidhje ose edhe me tingull, dhe një ekran salle e verifikon në të njëjtën mënyrë.

## Lojërat

Dallimet Fraktale · Ndërhyrësi Fraktal · Arkitekti · Tabela e Ndërtuar · Loja e Shpikur · Këmbimi i Gurëve · Ekipi i Rrugës · Shtatë Kolonat · Çiftet e Pllakave · Flluskat e Kolonave · Pamja Fraktale · Pamja me Numra · Gjarpri · Rruga Fraktale · Rojtari i Yjeve · Kullat në Shteg · Reversi · Reversi për Dy · Gjuetia e Fjalëve · Gjej Fjalën · Fuqitë e Dyshit · Sudoku · Zinxhiri i lojërave · Restauruesi · Arkeologu · Ora binare · Dritat Fikur · Penalltitë · Kopshti · Maratona

## Si të nisësh

1. Hap faqen e lojës. Nuk instalohet asgjë dhe nuk kërkohet asgjë.
2. Zgjidh një lojë dhe një farë, ose shtyp "Fara e ditës" për të marrë lojën që e ka sot çdokush.
3. Ruaje faqen e lojës në telefon ose në një USB: punon pa internet sa të duash.

## Ndërtimi

Rust, pa varësi të jashtme; ura e shfletuesit dhe vizatuesi 3D janë shkruar me dorë. Licencë Apache-2.0.

```sh
cargo test --workspace                      # dokumentacioni: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room dhe ndershmëri

PolyArcade nisi nga zhanret e një katalogu lojërash të rastësishme, por nuk përmban asgjë prej tij: asnjë titull, histori, nivel, imazh apo rresht kodi. Lojërat e referencës nuk u shkarkuan, nuk u ekzekutuan dhe nuk u çmontuan kurrë. Çdo rregull është shkruar nga e para dhe mbulohet me teste.

Çfarë nuk është ende: nuk është verifikuar ende në telefona të vërtetë; pamjet me zë dhe prekje nuk janë provuar me përdorues të verbër; përkthimet nuk janë shqyrtuar nga folës amtarë; vështirësia e matur dallon lojërat vetëm për një pjesë të katalogut. Grafika është e gjeneruar, jo e vizatuar.

## Dokumentacioni

- [docs/GHID.ro.md](docs/GHID.ro.md) — Udhëzuesi i plotë teknik (në rumanisht): çdo lojë dhe veçori, me kufijtë e saj
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Rregulli clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historiku i versioneve

## Licenca

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Një projekt personal i pavarur · Fără Frontiere · trade-free

Pyetje dhe korrigjime: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
