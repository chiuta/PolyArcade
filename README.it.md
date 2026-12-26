# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Una sala giochi in un solo file.** Gratuito · Offline · Senza account.

Versione: 0.35.0 · Ultimo aggiornamento: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 giochi originali, scritti da zero in Rust, giocabili nel browser in 2D e 3D. Ogni partita lascia una prova che chiunque può rigiocare e verificare — senza server, pubblicità o tracciamento.

Una nuova versione si cerca solo su tua richiesta: il pulsante «Cerca una nuova versione» nel gioco (contatta polyarcade.chiuta.ro) o polyarcade check-update nel terminale (contatta api.github.com); il server contattato vede il tuo indirizzo IP.

**▶ Gioca nel browser: <https://polyarcade.chiuta.ro/it/>**

## Cosa ha di diverso

- **Prove, non punteggi.** Una partita si riduce a una breve stringa: gioco, seme e mosse. Chi la riceve la rigioca e vede lo stesso identico risultato. Una classifica così non si può truccare e non richiede account.
- **Insieme, senza internet.** Torneo in sala, cooperazione su due telefoni, staffetta, duello per lettera: tutto passa per codici QR e link. Uno schermo grande mostra la partita, i telefoni la giocano e l'ospite verifica ogni prova.
- **Analisi come negli scacchi.** Dopo la partita vedi la mossa in cui hai perso, tutte le mosse con i loro segni ed esercizi tratti dai tuoi errori, che tornano dopo giorni. I giocatori automatici che lo fanno sono gli stessi che misurano la difficoltà.
- **I frattali sono il contenuto.** La mappa dei livelli è l'insieme di Mandelbrot: ogni punto è una partita e i luoghi con un nome in matematica nascondono reliquie. Scene, strade e ritratto di ogni partita nascono dalle stesse formule, non da immagini disegnate.
- **Anche senza schermo.** I giochi a turni si giocano con il suono e il tatto: la griglia viene letta ad alta voce, ogni casella ha il suo tono e la sua vibrazione, e ogni partita diventa un breve brano da ascoltare e salvare.
- **Scrivi il tuo giocatore.** Nell'Arena non giochi: scrivi alcune regole per un automa e poi lo allevi con mutazioni. Nell'Architetto costruisci livelli che l'automa perde. È programmazione, presentata come gioco.
- **Insieme, anche senza parole.** Due giocatori possono condividere una tavola senza parlarsi: ognuno vede solo la sua metà e può dire qualcosa solo con le proprie mosse (il Silenzio). La prova di una partita passa da un telefono all’altro con codice QR, link o perfino con il suono, e lo schermo di una sala la verifica allo stesso modo.

## I giochi

Differenze nel frattale · L'intruso nel frattale · L'Architetto · La griglia costruita · Il gioco inventato · Scambio di gemme · La squadra della strada · Sette colonne · Coppie di tessere · Bolle in colonna · Quadro frattale · Quadro in cifre · Il serpente · La strada frattale · Il guardiano stellare · Torri sul percorso · Reversi · Reversi in due · Caccia alle parole · Indovina la parola · Potenze di due · Sudoku · Catena di giochi · Il Restauratore · L'Archeologo · Orologio binario · Spegni le luci · Calci di rigore · Il giardino · La maratona

## Come iniziare

1. Apri la pagina di gioco. Non si installa nulla e non si chiede nulla.
2. Scegli un gioco e un seme, oppure premi «Seme del giorno» per avere la partita che oggi hanno tutti.
3. Salva la pagina di gioco sul telefono o su una chiavetta: funziona senza internet, per tutto il tempo che vuoi.

## Compilazione

Rust, senza alcuna dipendenza esterna; il ponte verso il browser e il renderer 3D sono scritti a mano. Licenza Apache-2.0.

```sh
cargo test --workspace                      # documentazione: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room e onestà

PolyArcade è partito dai generi di un catalogo di giochi casual, ma non ne contiene nulla: nessun titolo, storia, livello, immagine o riga di codice. I giochi di riferimento non sono stati scaricati, eseguiti o disassemblati. Ogni regola è riscritta e coperta da test.

Cosa non è ancora: non è ancora stato verificato su telefoni reali; le viste sonora e tattile non sono state provate con utenti non vedenti; le traduzioni non sono state riviste da madrelingua; la difficoltà misurata distingue le partite solo in parte dei giochi. La grafica è generata, non disegnata.

## Documentazione

- [docs/GHID.ro.md](docs/GHID.ro.md) — La guida tecnica completa (in romeno): ogni gioco e funzione, con i suoi limiti
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — La regola clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Cronologia delle versioni

## Licenza

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Progetto personale indipendente · Fără Frontiere · trade-free

Domande e correzioni: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
