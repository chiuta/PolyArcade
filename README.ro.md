# PolyArcade

**Română** · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**O sală de jocuri într-un singur fișier.** Gratuit · Offline · Fără cont.

Versiune: 0.35.0 · Ultima actualizare: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 jocuri originale, scrise de la zero în Rust, jucabile în browser în 2D și 3D. Fiecare partidă lasă o dovadă pe care oricine o poate rejuca și verifica — fără server, fără reclame, fără urmărire.

Versiunea nouă se caută numai la cererea ta: butonul „Caută versiune nouă” din joc (contactează polyarcade.chiuta.ro) sau polyarcade check-update în terminal (contactează api.github.com); serverul contactat vede adresa ta IP.

**▶ Joacă în browser: <https://polyarcade.chiuta.ro/ro/>**

## Ce are și altele nu au

- **Dovezi, nu scoruri.** O partidă se rezumă la un șir scurt: jocul, sămânța și mutările. Cine îl primește îl rejoacă și vede exact același rezultat. Un clasament făcut așa nu poate fi trișat și nu cere cont.
- **Împreună, fără internet.** Turneu într-o sală, cooperare pe două telefoane, ștafetă, duel prin scrisori: totul trece prin coduri QR și linkuri. Un ecran mare arată partida, telefoanele o joacă, iar gazda verifică fiecare dovadă.
- **Analiză ca la șah.** După partidă vezi mutarea la care ai pierdut, toate mutările cu semnele lor și exerciții făcute din propriile greșeli, care revin după zile. Jucătorii automați care fac asta sunt aceiași care măsoară dificultatea.
- **Fractalii sunt conținutul.** Harta nivelurilor este mulțimea Mandelbrot: fiecare punct e o partidă, iar locurile cu nume din matematică ascund relicve. Scenele, drumurile și portretul fiecărei partide ies din aceleași formule, nu din imagini desenate.
- **Și fără ecran.** Jocurile pe ture se pot juca din sunet și din atingere: tabla e citită cu voce, fiecare celulă are tonul și vibrația ei, iar fiecare partidă devine o piesă scurtă care se poate asculta și salva.
- **Scrie-ți singur jucătorul.** În Arenă nu joci, ci scrii câteva reguli pentru un automat, apoi îl crești prin mutații. În Arhitect construiești niveluri pe care automatul le pierde. E programare, prezentată ca joc.
- **Împreună, chiar și fără vorbe.** Doi jucători pot împărți aceeași tablă fără să-și vorbească: fiecare vede doar jumătatea lui și poate spune ceva numai prin mutările lui (Tăcerea). Dovada unei partide trece de la un telefon la altul prin cod QR, link sau chiar prin sunet, iar ecranul unei săli o verifică la fel.

## Jocurile

Diferențe în fractal · Intrusul din fractal · Arhitectul · Tabla construită · Jocul inventat · Schimb de pietre · Echipa de drum · Șapte coloane · Perechi de piese · Bile pe coloane · Tablou fractal · Tablou din cifre · Șarpele · Drumul fractal · Paznicul stelar · Turnuri pe traseu · Reversi · Reversi în doi · Vânătoare de cuvinte · Ghicește cuvântul · Puteri de doi · Sudoku · Lanț de jocuri · Restauratorul · Arheologul · Ceasul binar · Stinge luminile · Lovituri de departajare · Grădina · Maratonul

## Cum începi

1. Deschide pagina de joc. Nu se instalează nimic și nu se cere nimic.
2. Alege un joc și o sămânță, sau apasă pe „Sămânța zilei” ca să primești partida pe care o are azi toată lumea.
3. Salvează pagina de joc pe telefon sau pe un stick: merge și fără internet, cât timp vrei.

## Construire

Rust, fără nicio dependență externă; puntea către browser și rendererul 3D sunt scrise de mână. Licență Apache-2.0.

```sh
cargo test --workspace                      # documentație: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room și onestitate

PolyArcade a pornit de la genurile unui catalog de jocuri casual, dar nu conține nimic din el: niciun titlu, nicio poveste, niciun nivel, nicio imagine, nicio linie de cod. Jocurile de referință nu au fost descărcate, rulate sau dezasamblate. Fiecare regulă e scrisă din nou și acoperită de teste.

Ce nu este încă: nu a fost încă verificat pe telefoane reale; vederile prin sunet și atingere nu au fost încercate cu utilizatori nevăzători; traducerile nu au fost revăzute de vorbitori nativi; dificultatea măsurată desparte partidele doar la o parte din jocuri. Grafica e generată, nu desenată.

## Documentație

- [docs/GHID.ro.md](docs/GHID.ro.md) — Ghidul tehnic complet (în română): fiecare joc și fiecare funcție, cu limitele ei
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Regula clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Istoricul versiunilor

## Licență

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Proiect personal, independent · Fără Frontiere · trade-free

Întrebări și corecturi: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
