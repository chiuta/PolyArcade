// Construiește pagina de prezentare în `site/`: câte o pagină pe limbă (/ro/, /en/, …), rădăcina în română,
// jocul la /play/ și capturile din web/site/img. Numele jocurilor vin din modulul WebAssembly, nu dintr-o listă copiată.
// Rulare: bash tools/build-web.sh && node tools/build-site.mjs
import { readFileSync, writeFileSync, mkdirSync, cpSync, existsSync } from "node:fs";

const root = new URL("..", import.meta.url).pathname, at = p => root + p;
const VERSION = /version = "([^"]+)"/.exec(readFileSync(at("Cargo.toml"), "utf8"))[1];
const DATE = new Date().toISOString().slice(0, 10);
const DOMAIN = "polyarcade.chiuta.ro", REPO = "https://github.com/chiuta/PolyArcade";
const BASE = 8;   // primele opt limbi au textele chiar în acest fișier; celelalte vin din i18n/<limbă>.tsv (cheile `site.*`)
const LANGS = ["ro", "en", "fr", "it", "es", "pt", "de", "hu", "uk", "rmy", "tr", "crh", "ru", "sr", "sk", "bg", "hr", "el", "yi", "cs", "pl", "hy", "rue", "sq", "mk", "eo", "la"];
const NAMES = ["Română", "English", "Français", "Italiano", "Español", "Português", "Deutsch", "Magyar", "Українська", "Romani čhib", "Türkçe", "Qırımtatarca", "Русский", "Српски", "Slovenčina", "Български", "Hrvatski", "Ελληνικά", "ייִדיש", "Čeština", "Polski", "Հայերեն", "Русиньскый язык", "Shqip", "Македонски", "Esperanto", "Latina"];
const RTL = ["yi"];   // limbi scrise de la dreapta la stânga

// ---------------------------------------------------------------- catalogul, din modul
const wasm = await WebAssembly.instantiate(readFileSync(at("dist/polyarcade_web.wasm")));
const ex = wasm.instance.exports, enc = new TextEncoder(), dec = new TextDecoder();
const send = s => { const b = enc.encode(s), p = ex.pa_in(b.length); new Uint8Array(ex.memory.buffer, p, b.length).set(b); };   // întâi alocarea: memoria poate crește
const out = p => dec.decode(new Uint8Array(ex.memory.buffer, p, ex.pa_len()));
const catalogOf = lang => { send(lang); return out(ex.pa_catalog()).trim().split("\n").map(l => { const [id, family, name] = l.split("\t"); return { id, family, name }; }); };
const GAMES = Object.fromEntries(LANGS.map(l => [l, catalogOf(l)]));
const COUNT = GAMES.ro.length, FAMILIES = new Set(GAMES.ro.map(g => g.family)).size;
const KB = Math.round(readFileSync(at("dist/index.html")).length / 1024);

// ---------------------------------------------------------------- textele, în ordinea limbilor din LANGS
const T = {
  title: ["PolyArcade — jocuri care se pot dovedi", "PolyArcade — games you can prove", "PolyArcade — des jeux que l'on peut prouver", "PolyArcade — giochi che si possono dimostrare", "PolyArcade — juegos que se pueden demostrar", "PolyArcade — jogos que se podem provar", "PolyArcade — Spiele, die sich beweisen lassen", "PolyArcade — bizonyítható játékok"],
  badge: ["Gratuit · Offline · Fără cont", "Free · Offline · No account", "Gratuit · Hors ligne · Sans compte", "Gratuito · Offline · Senza account", "Gratis · Sin conexión · Sin cuenta", "Grátis · Offline · Sem conta", "Kostenlos · Offline · Ohne Konto", "Ingyenes · Offline · Fiók nélkül"],
  tagline: ["O sală de jocuri într-un singur fișier.", "An arcade in a single file.", "Une salle de jeux dans un seul fichier.", "Una sala giochi in un solo file.", "Un salón de juegos en un solo archivo.", "Um salão de jogos num único ficheiro.", "Eine Spielhalle in einer einzigen Datei.", "Játékterem egyetlen fájlban."],
  lead: ["{n} jocuri originale, scrise de la zero în Rust, jucabile în browser în 2D și 3D. Fiecare partidă lasă o dovadă pe care oricine o poate rejuca și verifica — fără server, fără reclame, fără urmărire.", "{n} original games, written from scratch in Rust, playable in the browser in 2D and 3D. Every game leaves a proof that anyone can replay and verify — no server, no ads, no tracking.", "{n} jeux originaux, écrits de zéro en Rust, jouables dans le navigateur en 2D et 3D. Chaque partie laisse une preuve que chacun peut rejouer et vérifier — sans serveur, sans publicité, sans pistage.", "{n} giochi originali, scritti da zero in Rust, giocabili nel browser in 2D e 3D. Ogni partita lascia una prova che chiunque può rigiocare e verificare — senza server, pubblicità o tracciamento.", "{n} juegos originales, escritos desde cero en Rust, jugables en el navegador en 2D y 3D. Cada partida deja una prueba que cualquiera puede repetir y verificar — sin servidor, sin anuncios, sin rastreo.", "{n} jogos originais, escritos de raiz em Rust, jogáveis no navegador em 2D e 3D. Cada partida deixa uma prova que qualquer pessoa pode repetir e verificar — sem servidor, sem anúncios, sem rastreio.", "{n} eigene Spiele, von Grund auf in Rust geschrieben, im Browser in 2D und 3D spielbar. Jede Partie hinterlässt einen Beweis, den jeder nachspielen und prüfen kann — ohne Server, Werbung oder Tracking.", "{n} saját játék, az alapoktól Rustban írva, böngészőben 2D-ben és 3D-ben játszható. Minden játszma bizonyítékot hagy, amelyet bárki újrajátszhat és ellenőrizhet — szerver, reklám és követés nélkül."],
  netNote: ["Versiunea nouă se caută numai la cererea ta: butonul „Caută versiune nouă” din joc (contactează polyarcade.chiuta.ro) sau polyarcade check-update în terminal (contactează api.github.com); serverul contactat vede adresa ta IP.", "A newer version is looked for only when you ask: the “Check for new version” button in the game (contacts polyarcade.chiuta.ro) or polyarcade check-update in the terminal (contacts api.github.com); the server contacted sees your IP address.", "Une nouvelle version n'est cherchée qu'à votre demande : le bouton « Rechercher une nouvelle version » du jeu (contacte polyarcade.chiuta.ro) ou polyarcade check-update dans le terminal (contacte api.github.com) ; le serveur contacté voit votre adresse IP.", "Una nuova versione si cerca solo su tua richiesta: il pulsante «Cerca una nuova versione» nel gioco (contatta polyarcade.chiuta.ro) o polyarcade check-update nel terminale (contatta api.github.com); il server contattato vede il tuo indirizzo IP.", "La versión nueva solo se busca cuando tú lo pides: el botón «Buscar nueva versión» del juego (contacta con polyarcade.chiuta.ro) o polyarcade check-update en el terminal (contacta con api.github.com); el servidor contactado ve tu dirección IP.", "Só se procura uma versão nova a teu pedido: o botão «Procurar nova versão» no jogo (contacta polyarcade.chiuta.ro) ou polyarcade check-update no terminal (contacta api.github.com); o servidor contactado vê o teu endereço IP.", "Nach einer neuen Version wird nur auf deinen Wunsch gesucht: die Schaltfläche „Nach neuer Version suchen“ im Spiel (kontaktiert polyarcade.chiuta.ro) oder polyarcade check-update im Terminal (kontaktiert api.github.com); der kontaktierte Server sieht deine IP-Adresse.", "Új verziót csak a te kérésedre keresünk: a játék „Új verzió keresése” gombja (a polyarcade.chiuta.ro-hoz kapcsolódik) vagy a polyarcade check-update parancs a terminálban (az api.github.com-hoz kapcsolódik); a megkeresett szerver látja az IP-címedet."],
  play: ["Joacă acum", "Play now", "Jouer", "Gioca ora", "Jugar ahora", "Jogar agora", "Jetzt spielen", "Játék most"],
  source: ["Codul sursă", "Source code", "Code source", "Codice sorgente", "Código fuente", "Código-fonte", "Quellcode", "Forráskód"],
  live: ["Ce vezi mai jos nu e un film: sunt jocurile, jucându-se singure, chiar acum.", "What you see below is not a video: these are the games, playing themselves, right now.", "Ce que vous voyez ci-dessous n'est pas une vidéo : ce sont les jeux, qui se jouent tout seuls, en ce moment.", "Quello che vedi qui sotto non è un video: sono i giochi, che si giocano da soli, proprio ora.", "Lo que ves abajo no es un vídeo: son los juegos, jugándose solos, ahora mismo.", "O que vês abaixo não é um vídeo: são os jogos, a jogarem-se sozinhos, agora mesmo.", "Was du unten siehst, ist kein Video: Das sind die Spiele, die sich gerade selbst spielen.", "Amit lent látsz, nem videó: a játékok játsszák önmagukat, éppen most."],
  sGames: ["jocuri originale", "original games", "jeux originaux", "giochi originali", "juegos originales", "jogos originais", "eigene Spiele", "saját játék"],
  sFam: ["familii de genuri", "genre families", "familles de genres", "famiglie di generi", "familias de géneros", "famílias de géneros", "Genrefamilien", "műfajcsalád"],
  sLang: ["limbi complete", "complete languages", "langues complètes", "lingue complete", "idiomas completos", "línguas completas", "vollständige Sprachen", "teljes nyelv"],
  sSize: ["KB, tot jocul", "KB, the whole thing", "Ko, le tout", "KB, tutto compreso", "KB, todo incluido", "KB, tudo incluído", "KB, alles zusammen", "KB az egész"],
  sSent: ["octeți trimiși", "bytes sent", "octets envoyés", "byte inviati", "bytes enviados", "bytes enviados", "gesendete Bytes", "elküldött bájt"],
  hDiff: ["Ce are și altele nu au", "What it has that others don't", "Ce qu'il a de différent", "Cosa ha di diverso", "Lo que tiene de distinto", "O que tem de diferente", "Was es anders macht", "Amiben más"],
  f1: ["Dovezi, nu scoruri", "Proofs, not scores", "Des preuves, pas des scores", "Prove, non punteggi", "Pruebas, no puntuaciones", "Provas, não pontuações", "Beweise statt Punkte", "Bizonyíték, nem pontszám"],
  f1t: ["O partidă se rezumă la un șir scurt: jocul, sămânța și mutările. Cine îl primește îl rejoacă și vede exact același rezultat. Un clasament făcut așa nu poate fi trișat și nu cere cont.", "A game boils down to a short string: the game, the seed and the moves. Whoever receives it replays it and sees exactly the same result. A ranking built this way cannot be cheated and needs no account.", "Une partie se résume à une courte chaîne : le jeu, la graine et les coups. Celui qui la reçoit la rejoue et voit exactement le même résultat. Un classement ainsi fait ne peut pas être triché et n'exige aucun compte.", "Una partita si riduce a una breve stringa: gioco, seme e mosse. Chi la riceve la rigioca e vede lo stesso identico risultato. Una classifica così non si può truccare e non richiede account.", "Una partida se resume en una cadena corta: el juego, la semilla y los movimientos. Quien la recibe la repite y ve exactamente el mismo resultado. Una clasificación así no admite trampas ni exige cuenta.", "Uma partida resume-se a uma cadeia curta: o jogo, a semente e as jogadas. Quem a recebe repete-a e vê exatamente o mesmo resultado. Uma classificação assim não admite batota nem exige conta.", "Eine Partie ist eine kurze Zeichenkette: Spiel, Startwert und Züge. Wer sie erhält, spielt sie nach und sieht genau dasselbe Ergebnis. Eine so gebaute Rangliste lässt sich nicht fälschen und braucht kein Konto.", "Egy játszma egy rövid karakterlánc: a játék, a mag és a lépések. Aki megkapja, újrajátssza, és pontosan ugyanazt az eredményt látja. Az így készült ranglista nem csalható, és nem kell hozzá fiók."],
  f2: ["Împreună, fără internet", "Together, without internet", "Ensemble, sans internet", "Insieme, senza internet", "Juntos, sin internet", "Juntos, sem internet", "Gemeinsam, ohne Internet", "Együtt, internet nélkül"],
  f2t: ["Turneu într-o sală, cooperare pe două telefoane, ștafetă, duel prin scrisori: totul trece prin coduri QR și linkuri. Un ecran mare arată partida, telefoanele o joacă, iar gazda verifică fiecare dovadă.", "A room tournament, two-phone co-op, a relay, a duel by letters: everything travels through QR codes and links. A big screen shows the game, the phones play it, and the host verifies every proof.", "Tournoi en salle, coopération à deux téléphones, relais, duel par lettres : tout passe par des codes QR et des liens. Un grand écran montre la partie, les téléphones la jouent, l'hôte vérifie chaque preuve.", "Torneo in sala, cooperazione su due telefoni, staffetta, duello per lettera: tutto passa per codici QR e link. Uno schermo grande mostra la partita, i telefoni la giocano e l'ospite verifica ogni prova.", "Torneo en una sala, cooperación con dos teléfonos, relevos, duelo por cartas: todo viaja por códigos QR y enlaces. Una pantalla grande muestra la partida, los teléfonos la juegan y el anfitrión verifica cada prueba.", "Torneio numa sala, cooperação em dois telemóveis, estafeta, duelo por cartas: tudo passa por códigos QR e ligações. Um ecrã grande mostra a partida, os telemóveis jogam-na e o anfitrião verifica cada prova.", "Turnier im Saal, Kooperation mit zwei Handys, Staffel, Duell per Brief: Alles läuft über QR-Codes und Links. Ein großer Bildschirm zeigt die Partie, die Handys spielen sie, der Gastgeber prüft jeden Beweis.", "Termi bajnokság, kéttelefonos együttműködés, váltó, levelezős párbaj: minden QR-kódokon és linkeken megy. A nagy képernyő mutatja a játszmát, a telefonok játsszák, a házigazda minden bizonyítékot ellenőriz."],
  f3: ["Analiză ca la șah", "Chess-style analysis", "Une analyse comme aux échecs", "Analisi come negli scacchi", "Análisis como en ajedrez", "Análise como no xadrez", "Analyse wie beim Schach", "Elemzés, mint a sakkban"],
  f3t: ["După partidă vezi mutarea la care ai pierdut, toate mutările cu semnele lor și exerciții făcute din propriile greșeli, care revin după zile. Jucătorii automați care fac asta sunt aceiași care măsoară dificultatea.", "After a game you see the move where you lost, every move with its mark, and exercises made from your own mistakes that come back days later. The automatic players doing this are the same ones that measure difficulty.", "Après la partie, vous voyez le coup où vous avez perdu, tous les coups annotés et des exercices tirés de vos propres erreurs, qui reviennent après quelques jours. Les joueurs automatiques qui font cela mesurent aussi la difficulté.", "Dopo la partita vedi la mossa in cui hai perso, tutte le mosse con i loro segni ed esercizi tratti dai tuoi errori, che tornano dopo giorni. I giocatori automatici che lo fanno sono gli stessi che misurano la difficoltà.", "Tras la partida ves el movimiento donde perdiste, todos los movimientos con sus signos y ejercicios hechos con tus propios errores, que vuelven días después. Los jugadores automáticos que lo hacen son los mismos que miden la dificultad.", "Depois da partida vês a jogada em que perdeste, todas as jogadas com os seus sinais e exercícios feitos dos teus próprios erros, que voltam dias depois. Os jogadores automáticos que o fazem são os mesmos que medem a dificuldade.", "Nach der Partie siehst du den Zug, mit dem du verloren hast, alle Züge mit ihren Zeichen und Übungen aus deinen eigenen Fehlern, die nach Tagen wiederkommen. Dieselben automatischen Spieler messen auch die Schwierigkeit.", "A játszma után látod a lépést, ahol veszítettél, minden lépést a jelével, és a saját hibáidból készült feladatokat, amelyek napok múlva visszatérnek. Ugyanezek az automata játékosok mérik a nehézséget is."],
  f4: ["Fractalii sunt conținutul", "Fractals are the content", "Les fractales sont le contenu", "I frattali sono il contenuto", "Los fractales son el contenido", "Os fractais são o conteúdo", "Fraktale sind der Inhalt", "A fraktál a tartalom"],
  f4t: ["Harta nivelurilor este mulțimea Mandelbrot: fiecare punct e o partidă, iar locurile cu nume din matematică ascund relicve. Scenele, drumurile și portretul fiecărei partide ies din aceleași formule, nu din imagini desenate.", "The level map is the Mandelbrot set: every point is a game, and the places with names in mathematics hide relics. Scenes, roads and the portrait of each game come from the same formulas, not from drawn images.", "La carte des niveaux est l'ensemble de Mandelbrot : chaque point est une partie, et les lieux qui portent un nom en mathématiques cachent des reliques. Scènes, routes et portrait de chaque partie sortent des mêmes formules, pas d'images dessinées.", "La mappa dei livelli è l'insieme di Mandelbrot: ogni punto è una partita e i luoghi con un nome in matematica nascondono reliquie. Scene, strade e ritratto di ogni partita nascono dalle stesse formule, non da immagini disegnate.", "El mapa de niveles es el conjunto de Mandelbrot: cada punto es una partida y los lugares con nombre en matemáticas esconden reliquias. Escenas, caminos y el retrato de cada partida salen de las mismas fórmulas, no de imágenes dibujadas.", "O mapa de níveis é o conjunto de Mandelbrot: cada ponto é uma partida e os lugares com nome na matemática escondem relíquias. Cenas, estradas e o retrato de cada partida saem das mesmas fórmulas, não de imagens desenhadas.", "Die Levelkarte ist die Mandelbrot-Menge: Jeder Punkt ist eine Partie, und die Orte mit Namen aus der Mathematik verbergen Relikte. Szenen, Straßen und das Porträt jeder Partie entstehen aus denselben Formeln, nicht aus gezeichneten Bildern.", "A pályatérkép a Mandelbrot-halmaz: minden pont egy játszma, a matematikában névvel bíró helyek ereklyéket rejtenek. A jelenetek, az utak és minden játszma portréja ugyanazokból a képletekből születik, nem rajzolt képekből."],
  f5: ["Și fără ecran", "Even without a screen", "Même sans écran", "Anche senza schermo", "También sin pantalla", "Também sem ecrã", "Auch ohne Bildschirm", "Képernyő nélkül is"],
  f5t: ["Jocurile pe ture se pot juca din sunet și din atingere: tabla e citită cu voce, fiecare celulă are tonul și vibrația ei, iar fiecare partidă devine o piesă scurtă care se poate asculta și salva.", "Turn-based games can be played by sound and touch: the board is read aloud, every cell has its own tone and vibration, and every game becomes a short piece you can listen to and save.", "Les jeux au tour par tour se jouent au son et au toucher : la grille est lue à voix haute, chaque case a son ton et sa vibration, et chaque partie devient un court morceau à écouter et à garder.", "I giochi a turni si giocano con il suono e il tatto: la griglia viene letta ad alta voce, ogni casella ha il suo tono e la sua vibrazione, e ogni partita diventa un breve brano da ascoltare e salvare.", "Los juegos por turnos se pueden jugar con sonido y tacto: el tablero se lee en voz alta, cada casilla tiene su tono y su vibración, y cada partida se convierte en una pieza breve que puedes escuchar y guardar.", "Os jogos por turnos podem jogar-se com som e toque: o tabuleiro é lido em voz alta, cada casa tem o seu tom e a sua vibração, e cada partida torna-se uma peça curta para ouvir e guardar.", "Rundenspiele lassen sich über Klang und Berührung spielen: Das Brett wird vorgelesen, jedes Feld hat Ton und Vibration, und jede Partie wird zu einem kurzen Stück zum Anhören und Speichern.", "A körökre osztott játékok hanggal és érintéssel is játszhatók: a táblát felolvassa, minden mezőnek saját hangja és rezgése van, és minden játszmából rövid zenemű lesz, amely meghallgatható és elmenthető."],
  f6: ["Scrie-ți singur jucătorul", "Write your own player", "Écrivez votre propre joueur", "Scrivi il tuo giocatore", "Escribe tu propio jugador", "Escreve o teu próprio jogador", "Schreib deinen eigenen Spieler", "Írd meg a saját játékosodat"],
  f6t: ["În Arenă nu joci, ci scrii câteva reguli pentru un automat, apoi îl crești prin mutații. În Arhitect construiești niveluri pe care automatul le pierde. E programare, prezentată ca joc.", "In the Arena you do not play: you write a few rules for an automaton, then breed it through mutations. In the Architect you build levels the automaton loses. It is programming, presented as play.", "Dans l'Arène, vous ne jouez pas : vous écrivez quelques règles pour un automate, puis vous l'élevez par mutations. Dans l'Architecte, vous construisez des niveaux que l'automate perd. C'est de la programmation, présentée comme un jeu.", "Nell'Arena non giochi: scrivi alcune regole per un automa e poi lo allevi con mutazioni. Nell'Architetto costruisci livelli che l'automa perde. È programmazione, presentata come gioco.", "En la Arena no juegas: escribes unas reglas para un autómata y luego lo crías con mutaciones. En el Arquitecto construyes niveles que el autómata pierde. Es programación, presentada como juego.", "Na Arena não jogas: escreves algumas regras para um autómato e depois crias-o por mutações. No Arquiteto constróis níveis que o autómato perde. É programação, apresentada como jogo.", "In der Arena spielst du nicht: Du schreibst ein paar Regeln für einen Automaten und züchtest ihn durch Mutationen. Im Architekten baust du Level, die der Automat verliert. Programmieren, als Spiel verpackt.", "Az arénában nem te játszol: szabályokat írsz egy automatának, majd mutációkkal tenyészted. Az építészben olyan pályákat építesz, amelyeket az automata elveszít. Programozás, játékként tálalva."],
  f7: ["Împreună, chiar și fără vorbe", "Together, even without words", "Ensemble, même sans paroles", "Insieme, anche senza parole", "Juntos, incluso sin palabras", "Juntos, até sem palavras", "Gemeinsam, auch ohne Worte", "Együtt, szavak nélkül is"],
  f7t: ["Doi jucători pot împărți aceeași tablă fără să-și vorbească: fiecare vede doar jumătatea lui și poate spune ceva numai prin mutările lui (Tăcerea). Dovada unei partide trece de la un telefon la altul prin cod QR, link sau chiar prin sunet, iar ecranul unei săli o verifică la fel.", "Two players can share one board without talking: each sees only their half and can say something only through their own moves (Silence). The proof of a game passes from one phone to another by QR code, link or even by sound, and a hall screen checks it the same way.", "Deux joueurs peuvent partager un plateau sans se parler : chacun ne voit que sa moitié et ne peut rien dire que par ses coups (le Silence). La preuve d’une partie passe d’un téléphone à l’autre par code QR, lien ou même par le son, et l’écran d’une salle la vérifie de la même façon.", "Due giocatori possono condividere una tavola senza parlarsi: ognuno vede solo la sua metà e può dire qualcosa solo con le proprie mosse (il Silenzio). La prova di una partita passa da un telefono all’altro con codice QR, link o perfino con il suono, e lo schermo di una sala la verifica allo stesso modo.", "Dos jugadores pueden compartir un tablero sin hablar: cada uno ve solo su mitad y solo puede decir algo con sus jugadas (el Silencio). La prueba de una partida pasa de un teléfono a otro por código QR, enlace o incluso por sonido, y la pantalla de una sala la verifica igual.", "Dois jogadores podem partilhar um tabuleiro sem falar: cada um vê só a sua metade e só pode dizer algo com as suas jogadas (o Silêncio). A prova de uma partida passa de um telemóvel para outro por código QR, ligação ou até por som, e o ecrã de uma sala verifica-a da mesma maneira.", "Zwei Spieler können sich ein Brett teilen, ohne zu reden: Jeder sieht nur seine Hälfte und kann nur durch die eigenen Züge etwas sagen (die Stille). Der Beweis einer Partie wandert per QR-Code, Link oder sogar per Ton von einem Handy zum anderen, und der Bildschirm eines Saals prüft ihn auf dieselbe Weise.", "Két játékos beszélgetés nélkül osztozhat egy táblán: mindegyik csak a saját felét látja, és csak a lépéseivel üzenhet (a Csend). Egy játszma bizonyítéka QR-kóddal, linkkel vagy akár hanggal jut át egyik telefonról a másikra, a terem képernyője pedig ugyanígy ellenőrzi."],
  hGames: ["Jocurile", "The games", "Les jeux", "I giochi", "Los juegos", "Os jogos", "Die Spiele", "A játékok"],
  gamesNote: ["Apasă pe un joc ca să-l deschizi. Toate numele, regulile și nivelurile sunt originale.", "Tap a game to open it. All names, rules and levels are original.", "Touchez un jeu pour l'ouvrir. Tous les noms, règles et niveaux sont originaux.", "Tocca un gioco per aprirlo. Tutti i nomi, le regole e i livelli sono originali.", "Toca un juego para abrirlo. Todos los nombres, reglas y niveles son originales.", "Toca num jogo para o abrir. Todos os nomes, regras e níveis são originais.", "Tippe auf ein Spiel, um es zu öffnen. Alle Namen, Regeln und Level sind eigene.", "Koppints egy játékra a megnyitásához. Minden név, szabály és pálya saját."],
  hShots: ["Din aplicație", "From the app", "Dans l'application", "Dall'app", "De la aplicación", "Da aplicação", "Aus der App", "Az alkalmazásból"],
  c1: ["Vederea 3D, scrisă de mână în WebGL", "The 3D view, hand-written in WebGL", "La vue 3D, écrite à la main en WebGL", "La vista 3D, scritta a mano in WebGL", "La vista 3D, escrita a mano en WebGL", "A vista 3D, escrita à mão em WebGL", "Die 3D-Ansicht, von Hand in WebGL geschrieben", "A 3D nézet, kézzel írt WebGL-ben"],
  c2: ["Un joc în timp real", "A real-time game", "Un jeu en temps réel", "Un gioco in tempo reale", "Un juego en tiempo real", "Um jogo em tempo real", "Ein Echtzeitspiel", "Egy valós idejű játék"],
  c3: ["Vederea stereoscopică, pentru ochelari", "The stereoscopic view, for goggles", "La vue stéréoscopique, pour lunettes", "La vista stereoscopica, per visori", "La vista estereoscópica, para gafas", "A vista estereoscópica, para óculos", "Die Stereoansicht für Brillen", "A sztereó nézet, szemüveghez"],
  c4: ["Meniul, cu fiecare funcție pe nume", "The menu, every feature by name", "Le menu, chaque fonction par son nom", "Il menu, ogni funzione col suo nome", "El menú, cada función por su nombre", "O menu, cada função pelo nome", "Das Menü, jede Funktion mit Namen", "A menü, minden funkció névvel"],
  c5: ["Harta: mulțimea Mandelbrot", "The map: the Mandelbrot set", "La carte : l'ensemble de Mandelbrot", "La mappa: l'insieme di Mandelbrot", "El mapa: el conjunto de Mandelbrot", "O mapa: o conjunto de Mandelbrot", "Die Karte: die Mandelbrot-Menge", "A térkép: a Mandelbrot-halmaz"],
  c6: ["Turneul din sală, cu codul partidei", "The room tournament, with the game's code", "Le tournoi en salle, avec le code de la partie", "Il torneo in sala, con il codice della partita", "El torneo en la sala, con el código de la partida", "O torneio na sala, com o código da partida", "Das Saalturnier mit dem Code der Partie", "A termi bajnokság, a játszma kódjával"],
  hHow: ["Cum începi", "How to start", "Pour commencer", "Come iniziare", "Cómo empezar", "Como começar", "So fängst du an", "Így kezdd"],
  h1: ["Deschide pagina de joc. Nu se instalează nimic și nu se cere nimic.", "Open the play page. Nothing is installed and nothing is asked.", "Ouvrez la page de jeu. Rien ne s'installe, rien n'est demandé.", "Apri la pagina di gioco. Non si installa nulla e non si chiede nulla.", "Abre la página de juego. No se instala nada ni se pide nada.", "Abre a página de jogo. Nada se instala e nada é pedido.", "Öffne die Spielseite. Nichts wird installiert, nichts wird verlangt.", "Nyisd meg a játékoldalt. Semmit sem kell telepíteni vagy megadni."],
  h2: ["Alege un joc și o sămânță, sau apasă pe „Sămânța zilei” ca să primești partida pe care o are azi toată lumea.", "Pick a game and a seed, or press \"Seed of the day\" to get the game everyone has today.", "Choisissez un jeu et une graine, ou appuyez sur « Graine du jour » pour recevoir la partie que tout le monde a aujourd'hui.", "Scegli un gioco e un seme, oppure premi «Seme del giorno» per avere la partita che oggi hanno tutti.", "Elige un juego y una semilla, o pulsa «Semilla del día» para recibir la partida que hoy tiene todo el mundo.", "Escolhe um jogo e uma semente, ou carrega em «Semente do dia» para receberes a partida que hoje todos têm.", "Wähle ein Spiel und einen Startwert oder drücke „Startwert des Tages“, um die Partie zu bekommen, die heute alle haben.", "Válassz játékot és magot, vagy nyomd meg „A nap magja” gombot, hogy azt a játszmát kapd, amit ma mindenki."],
  h3: ["Salvează pagina de joc pe telefon sau pe un stick: merge și fără internet, cât timp vrei.", "Save the play page to your phone or a USB stick: it works without internet for as long as you like.", "Enregistrez la page de jeu sur votre téléphone ou une clé USB : elle marche sans internet, aussi longtemps que vous voulez.", "Salva la pagina di gioco sul telefono o su una chiavetta: funziona senza internet, per tutto il tempo che vuoi.", "Guarda la página de juego en el teléfono o en una memoria USB: funciona sin internet todo el tiempo que quieras.", "Guarda a página de jogo no telemóvel ou numa pen: funciona sem internet, pelo tempo que quiseres.", "Speichere die Spielseite auf dem Handy oder einem USB-Stick: Sie läuft ohne Internet, so lange du willst.", "Mentsd el a játékoldalt a telefonodra vagy pendrive-ra: internet nélkül is működik, ameddig csak akarod."],
  hClean: ["Clean-room și onestitate", "Clean-room and honesty", "Clean-room et honnêteté", "Clean-room e onestà", "Clean-room y honestidad", "Clean-room e honestidade", "Clean-Room und Ehrlichkeit", "Clean-room és őszinteség"],
  clean: ["PolyArcade a pornit de la genurile unui catalog de jocuri casual, dar nu conține nimic din el: niciun titlu, nicio poveste, niciun nivel, nicio imagine, nicio linie de cod. Jocurile de referință nu au fost descărcate, rulate sau dezasamblate. Fiecare regulă e scrisă din nou și acoperită de teste.", "PolyArcade started from the genres of a casual-games catalogue but contains nothing from it: no title, story, level, image or line of code. The reference games were never downloaded, run or disassembled. Every rule is written anew and covered by tests.", "PolyArcade est parti des genres d'un catalogue de jeux grand public, mais n'en contient rien : ni titre, ni histoire, ni niveau, ni image, ni ligne de code. Les jeux de référence n'ont été ni téléchargés, ni exécutés, ni désassemblés. Chaque règle est réécrite et couverte par des tests.", "PolyArcade è partito dai generi di un catalogo di giochi casual, ma non ne contiene nulla: nessun titolo, storia, livello, immagine o riga di codice. I giochi di riferimento non sono stati scaricati, eseguiti o disassemblati. Ogni regola è riscritta e coperta da test.", "PolyArcade partió de los géneros de un catálogo de juegos casuales, pero no contiene nada de él: ningún título, historia, nivel, imagen ni línea de código. Los juegos de referencia no se descargaron, ejecutaron ni desensamblaron. Cada regla está escrita de nuevo y cubierta por pruebas.", "O PolyArcade partiu dos géneros de um catálogo de jogos casuais, mas não contém nada dele: nenhum título, história, nível, imagem ou linha de código. Os jogos de referência não foram descarregados, executados nem desmontados. Cada regra foi escrita de novo e coberta por testes.", "PolyArcade ging von den Genres eines Casual-Game-Katalogs aus, enthält aber nichts daraus: keinen Titel, keine Geschichte, kein Level, kein Bild, keine Codezeile. Die Referenzspiele wurden weder heruntergeladen noch ausgeführt oder zerlegt. Jede Regel ist neu geschrieben und durch Tests abgedeckt.", "A PolyArcade egy alkalmi játékkatalógus műfajaiból indult, de semmit sem tartalmaz belőle: sem címet, sem történetet, sem pályát, sem képet, sem kódsort. A referenciajátékokat nem töltöttük le, nem futtattuk és nem fejtettük vissza. Minden szabály újra van írva, és tesztek fedik."],
  limits: ["Ce nu este încă: nu a fost încă verificat pe telefoane reale; vederile prin sunet și atingere nu au fost încercate cu utilizatori nevăzători; traducerile nu au fost revăzute de vorbitori nativi; dificultatea măsurată desparte partidele doar la o parte din jocuri. Grafica e generată, nu desenată.", "What it is not yet: it has not yet been verified on real phones; the sound and touch views have not been tried with blind users; the translations have not been reviewed by native speakers; measured difficulty tells games apart for only part of the catalogue. The graphics are generated, not drawn.", "Ce qu'il n'est pas encore : il n'a pas encore été vérifié sur de vrais téléphones ; les vues sonore et tactile n'ont pas été essayées avec des personnes aveugles ; les traductions n'ont pas été relues par des locuteurs natifs ; la difficulté mesurée ne distingue les parties que pour une partie des jeux. Les graphismes sont générés, non dessinés.", "Cosa non è ancora: non è ancora stato verificato su telefoni reali; le viste sonora e tattile non sono state provate con utenti non vedenti; le traduzioni non sono state riviste da madrelingua; la difficoltà misurata distingue le partite solo in parte dei giochi. La grafica è generata, non disegnata.", "Lo que aún no es: aún no se ha verificado en teléfonos reales; las vistas por sonido y tacto no se han probado con usuarios ciegos; las traducciones no han sido revisadas por hablantes nativos; la dificultad medida solo distingue las partidas en parte de los juegos. Los gráficos son generados, no dibujados.", "O que ainda não é: ainda não foi verificado em telemóveis reais; as vistas por som e toque não foram experimentadas com utilizadores cegos; as traduções não foram revistas por falantes nativos; a dificuldade medida só distingue as partidas em parte dos jogos. Os gráficos são gerados, não desenhados.", "Was es noch nicht ist: Es wurde noch nicht auf echten Handys geprüft; Klang- und Tastansicht wurden nicht mit blinden Nutzern erprobt; die Übersetzungen wurden nicht von Muttersprachlern geprüft; die gemessene Schwierigkeit unterscheidet Partien nur bei einem Teil der Spiele. Die Grafik ist erzeugt, nicht gezeichnet.", "Ami még nem: valódi telefonokon még nem ellenőriztük; a hang- és tapintásos nézetet nem próbálták ki vak felhasználók; a fordításokat nem nézték át anyanyelvűek; a mért nehézség csak a játékok egy részénél különbözteti meg a játszmákat. A grafika generált, nem rajzolt."],
  hBuild: ["Pentru cei care vor codul", "For those who want the code", "Pour ceux qui veulent le code", "Per chi vuole il codice", "Para quienes quieren el código", "Para quem quer o código", "Für alle, die den Code wollen", "Azoknak, akik a kódot akarják"],
  build: ["Rust, fără nicio dependență externă; puntea către browser și rendererul 3D sunt scrise de mână. Licență Apache-2.0.", "Rust, with no external dependency; the browser bridge and the 3D renderer are hand-written. Apache-2.0 licence.", "Rust, sans aucune dépendance externe ; le pont vers le navigateur et le moteur 3D sont écrits à la main. Licence Apache-2.0.", "Rust, senza alcuna dipendenza esterna; il ponte verso il browser e il renderer 3D sono scritti a mano. Licenza Apache-2.0.", "Rust, sin ninguna dependencia externa; el puente con el navegador y el renderizador 3D están escritos a mano. Licencia Apache-2.0.", "Rust, sem nenhuma dependência externa; a ponte para o navegador e o renderizador 3D são escritos à mão. Licença Apache-2.0.", "Rust, ohne externe Abhängigkeit; die Brücke zum Browser und der 3D-Renderer sind von Hand geschrieben. Apache-2.0-Lizenz.", "Rust, külső függőség nélkül; a böngészőhíd és a 3D megjelenítő kézzel írt. Apache-2.0 licenc."],
  footer: ["Proiect personal, independent · Fără Frontiere · trade-free", "An independent personal project · Fără Frontiere · trade-free", "Projet personnel indépendant · Fără Frontiere · trade-free", "Progetto personale indipendente · Fără Frontiere · trade-free", "Proyecto personal independiente · Fără Frontiere · trade-free", "Projeto pessoal independente · Fără Frontiere · trade-free", "Unabhängiges persönliches Projekt · Fără Frontiere · trade-free", "Független személyes projekt · Fără Frontiere · trade-free"],
  contact: ["Întrebări și corecturi", "Questions and corrections", "Questions et corrections", "Domande e correzioni", "Preguntas y correcciones", "Perguntas e correções", "Fragen und Korrekturen", "Kérdések és javítások"],
  version: ["Versiune", "Version", "Version", "Versione", "Versión", "Versão", "Version", "Verzió"],
  updated: ["Ultima actualizare", "Last updated", "Dernière mise à jour", "Ultimo aggiornamento", "Última actualización", "Última atualização", "Zuletzt aktualisiert", "Utolsó frissítés"],
  rPlay: ["Joacă în browser", "Play in the browser", "Jouer dans le navigateur", "Gioca nel browser", "Jugar en el navegador", "Jogar no navegador", "Im Browser spielen", "Játék a böngészőben"],
  rDoc: ["Documentație", "Documentation", "Documentation", "Documentazione", "Documentación", "Documentação", "Dokumentation", "Dokumentáció"],
  rGuide: ["Ghidul tehnic complet (în română): fiecare joc și fiecare funcție, cu limitele ei", "The full technical guide (in Romanian): every game and feature, with its limits", "Le guide technique complet (en roumain) : chaque jeu et chaque fonction, avec ses limites", "La guida tecnica completa (in romeno): ogni gioco e funzione, con i suoi limiti", "La guía técnica completa (en rumano): cada juego y función, con sus límites", "O guia técnico completo (em romeno): cada jogo e função, com os seus limites", "Der vollständige technische Leitfaden (auf Rumänisch): jedes Spiel und jede Funktion, mit ihren Grenzen", "A teljes műszaki útmutató (románul): minden játék és funkció, a korlátaival"],
  rChanges: ["Istoricul versiunilor", "Version history", "Historique des versions", "Cronologia delle versioni", "Historial de versiones", "Histórico de versões", "Versionsgeschichte", "Verziótörténet"],
  rClean: ["Regula clean-room", "The clean-room rule", "La règle clean-room", "La regola clean-room", "La regla clean-room", "A regra clean-room", "Die Clean-Room-Regel", "A clean-room szabály"],
  rLic: ["Licență", "Licence", "Licence", "Licenza", "Licencia", "Licença", "Lizenz", "Licenc"],
  rBuild: ["Construire", "Building", "Compilation", "Compilazione", "Compilación", "Compilação", "Bauen", "Fordítás"],
  skip: ["Sari la conținut", "Skip to content", "Aller au contenu", "Vai al contenuto", "Saltar al contenido", "Saltar para o conteúdo", "Zum Inhalt springen", "Ugrás a tartalomhoz"],
};
for (const [k, v] of Object.entries(T)) if (v.length !== BASE) throw new Error(`textul „${k}” nu are toate limbile de bază`);
// Limbile suplimentare: textul tradus din fișierul limbii sau, dacă lipsește, cel englezesc.
const SOURCE_KEYS = readFileSync(at("i18n/_en.tsv"), "utf8").split("\n").filter(Boolean).length;
const COMPLETE = [];
LANGS.slice(BASE).forEach(l => {
  const lines = readFileSync(at(`i18n/${l}.tsv`), "utf8").split("\n").filter(x => x.includes("\t")), have = new Map(lines.map(x => { const i = x.indexOf("\t"); return [x.slice(0, i), x.slice(i + 1)]; }));
  for (const [k, v] of Object.entries(T)) v.push(have.get(`site.${k}`) || v[1]);
  if (have.size >= SOURCE_KEYS) COMPLETE.push(l);
});
const FULL_COUNT = BASE + COMPLETE.length;
const SHOWN = LANGS.map((l, i) => i).filter(i => i < BASE || COMPLETE.includes(LANGS[i]));   // pagini și README doar pentru limbile complete

const esc = s => s.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

function page(li, depth) {
  const lang = LANGS[li], t = k => esc(T[k][li]), up = "../".repeat(depth), play = `${up}play/?lang=${lang}`;
  const url = depth ? `https://${DOMAIN}/${lang}/` : `https://${DOMAIN}/`;
  const shots = [["joc-3d", "c1"], ["timp-real", "c2"], ["stereo", "c3"], ["meniu", "c4"], ["harta", "c5"], ["sala", "c6"]];
  return `<!doctype html>
<html lang="${lang}"${RTL.includes(lang) ? ' dir="rtl"' : ""}>
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>${t("title")}</title>
<meta name="description" content="${esc(T.lead[li].replace("{n}", COUNT))}">
<link rel="canonical" href="${url}">
${SHOWN.map(i => `<link rel="alternate" hreflang="${LANGS[i]}" href="https://${DOMAIN}/${LANGS[i]}/">`).join("\n")}
<meta property="og:title" content="${t("title")}"><meta property="og:description" content="${t("tagline")}"><meta property="og:url" content="${url}"><meta property="og:image" content="https://${DOMAIN}/img/joc-3d.webp"><meta property="og:type" content="website">
<meta name="theme-color" content="#0b0e15">
<style>
  :root { --bg:#0b0e15; --panel:#131824; --line:#232a3a; --ink:#ece9e0; --mute:#9aa3b5; --gold:#e3a33b; --blue:#7fb6ff; }
  * { box-sizing:border-box; } html { scroll-behavior:smooth; }
  body { margin:0; background:var(--bg); color:var(--ink); font:17px/1.6 system-ui, -apple-system, "Segoe UI", Roboto, sans-serif; -webkit-font-smoothing:antialiased; }
  a { color:var(--blue); } a:focus-visible, button:focus-visible { outline:3px solid var(--gold); outline-offset:3px; }
  .skip { position:absolute; left:0; top:0; width:1px; height:1px; overflow:hidden; clip-path:inset(50%); } .skip:focus { left:12px; top:12px; width:auto; height:auto; clip-path:none; overflow:visible; background:var(--gold); color:#000; padding:8px 12px; border-radius:8px; z-index:9; }
  .wrap { max-width:1080px; margin:0 auto; padding:0 20px; }
  nav.langs { display:flex; flex-wrap:wrap; gap:6px 14px; justify-content:flex-end; padding:14px 0; font-size:.86rem; } nav.langs a { color:var(--mute); text-decoration:none; } nav.langs a[aria-current] { color:var(--gold); font-weight:600; }
  header.hero { position:relative; overflow:hidden; border-bottom:1px solid var(--line); }
  #fractal { position:absolute; inset:0; width:100%; height:100%; opacity:.55; image-rendering:auto; }
  .hero .wrap { position:relative; padding-bottom:56px; }
  .badge { display:inline-block; border:1px solid var(--line); background:rgba(11,14,21,.72); color:var(--mute); border-radius:999px; padding:4px 14px; font-size:.82rem; letter-spacing:.04em; margin-top:36px; }
  h1 { font-size:clamp(2.6rem, 9vw, 5.4rem); line-height:1; letter-spacing:.14em; font-weight:800; margin:18px 0 6px; text-shadow:0 2px 24px #000; } h1 span { color:var(--gold); }
  .tag { font-size:clamp(1.25rem, 3.4vw, 1.9rem); font-weight:600; margin:0 0 14px; text-shadow:0 2px 16px #000; }
  .lead { max-width:44em; color:#d5d2c8; background:rgba(11,14,21,.62); border-radius:12px; padding:10px 14px; margin:0 0 22px -14px; }
  .cta { display:flex; flex-wrap:wrap; gap:12px; } .btn { display:inline-block; padding:13px 26px; border-radius:12px; font-weight:700; text-decoration:none; border:1px solid var(--line); background:var(--panel); color:var(--ink); }
  .btn.go { background:var(--gold); color:#141005; border-color:var(--gold); box-shadow:0 8px 30px rgba(227,163,59,.28); }
  section { padding:54px 0 8px; } h2 { font-size:clamp(1.5rem, 4vw, 2.1rem); margin:0 0 18px; letter-spacing:.01em; } h2::after { content:""; display:block; width:56px; height:3px; background:var(--gold); margin-top:10px; border-radius:2px; }
  .demo { border:1px solid var(--line); border-radius:16px; overflow:hidden; background:#000; aspect-ratio:16/9; max-height:70vh; width:100%; display:block; } .demo-note { color:var(--mute); font-size:.92rem; margin:10px 0 0; }
  .stats { display:grid; grid-template-columns:repeat(auto-fit, minmax(150px, 1fr)); gap:12px; margin-top:26px; } .stat { background:var(--panel); border:1px solid var(--line); border-radius:14px; padding:16px; } .stat b { display:block; font-size:2rem; color:var(--gold); line-height:1.1; font-variant-numeric:tabular-nums; } .stat span { color:var(--mute); font-size:.9rem; }
  .cards { display:grid; grid-template-columns:repeat(auto-fit, minmax(290px, 1fr)); gap:14px; } .card { background:var(--panel); border:1px solid var(--line); border-radius:16px; padding:20px; } .card h3 { margin:0 0 8px; font-size:1.12rem; color:var(--gold); } .card p { margin:0; color:#cfd3dc; font-size:.96rem; }
  .fam { margin:0 0 14px; } .fam h3 { font-size:.8rem; letter-spacing:.12em; color:var(--mute); margin:0 0 8px; font-weight:600; } .chips { display:flex; flex-wrap:wrap; gap:8px; } .chips a { text-decoration:none; color:var(--ink); background:var(--panel); border:1px solid var(--line); border-radius:999px; padding:7px 14px; font-size:.94rem; } .chips a:hover { border-color:var(--gold); color:var(--gold); }
  .shots { display:grid; grid-template-columns:repeat(auto-fit, minmax(260px, 1fr)); gap:14px; } figure { margin:0; background:var(--panel); border:1px solid var(--line); border-radius:14px; overflow:hidden; } figure img { display:block; width:100%; height:220px; object-fit:cover; object-position:top left; background:#000; } figcaption { padding:10px 14px; font-size:.9rem; color:var(--mute); }
  ol.steps { counter-reset:s; list-style:none; padding:0; display:grid; grid-template-columns:repeat(auto-fit, minmax(240px, 1fr)); gap:14px; } ol.steps li { counter-increment:s; background:var(--panel); border:1px solid var(--line); border-radius:14px; padding:18px 18px 18px 62px; position:relative; } ol.steps li::before { content:counter(s); position:absolute; left:18px; top:16px; width:32px; height:32px; border-radius:50%; background:var(--gold); color:#141005; font-weight:800; display:grid; place-items:center; }
  .note { border-left:3px solid var(--gold); padding:4px 0 4px 16px; color:#cfd3dc; max-width:52em; } .limits { border-left-color:var(--blue); margin-top:16px; }
  pre { background:#06080d; border:1px solid var(--line); border-radius:12px; padding:14px 16px; overflow:auto; font:14px/1.5 ui-monospace, SFMono-Regular, Menlo, monospace; color:#cfe3ff; }
  footer { border-top:1px solid var(--line); margin-top:60px; padding:26px 0 46px; color:var(--mute); font-size:.9rem; } footer p { margin:4px 0; }
  @media (prefers-reduced-motion: reduce) { html { scroll-behavior:auto; } }
</style>
</head>
<body>
<a class="skip" href="#continut">${t("skip")}</a>
<header class="hero">
  <canvas id="fractal" width="240" height="150" aria-hidden="true"></canvas>
  <div class="wrap">
    <nav class="langs" aria-label="Languages">${SHOWN.map(i => `<a href="${up}${LANGS[i]}/" hreflang="${LANGS[i]}" lang="${LANGS[i]}"${i === li ? ' aria-current="page"' : ""}>${NAMES[i]}</a>`).join("")}</nav>
    <span class="badge">${t("badge")}</span>
    <h1>POLY<span>ARCADE</span></h1>
    <p class="tag">${t("tagline")}</p>
    <p class="lead">${esc(T.lead[li].replace("{n}", COUNT))}</p>
    <div class="cta"><a class="btn go" href="${play}">▶ ${t("play")}</a><a class="btn" href="${REPO}">${t("source")}</a></div>
  </div>
</header>
<main id="continut" class="wrap">
  <section aria-label="demo">
    <iframe class="demo" src="${play}&vitrina=1" title="PolyArcade" loading="lazy"></iframe>
    <p class="demo-note">${t("live")}</p>
    <div class="stats">
      <div class="stat"><b>${COUNT}</b><span>${t("sGames")}</span></div>
      <div class="stat"><b>${FAMILIES}</b><span>${t("sFam")}</span></div>
      <div class="stat"><b>${FULL_COUNT}</b><span>${t("sLang")}</span></div>
      <div class="stat"><b>${KB}</b><span>${t("sSize")}</span></div>
      <div class="stat"><b>0</b><span>${t("sSent")}</span></div>
    </div>
    <p class="demo-note">${t("netNote")}</p>
  </section>
  <section><h2>${t("hDiff")}</h2><div class="cards">${[1, 2, 3, 4, 5, 6, 7].map(n => `<article class="card"><h3>${t("f" + n)}</h3><p>${t(`f${n}t`)}</p></article>`).join("")}</div></section>
  <section><h2>${t("hGames")}</h2>
    <div class="chips">${GAMES[lang].map(g => `<a href="${up}play/?lang=${lang}&amp;joc=${g.id}">${esc(g.name)}</a>`).join("")}</div>
    <p class="demo-note">${t("gamesNote")}</p></section>
  <section><h2>${t("hShots")}</h2><div class="shots">${shots.map(([f, c]) => `<figure><img src="${up}img/${f}.webp" alt="${t(c)}" loading="lazy" width="900" height="600"><figcaption>${t(c)}</figcaption></figure>`).join("")}</div></section>
  <section><h2>${t("hHow")}</h2><ol class="steps"><li>${t("h1")}</li><li>${t("h2")}</li><li>${t("h3")}</li></ol></section>
  <section><h2>${t("hClean")}</h2><p class="note">${t("clean")}</p><p class="note limits">${t("limits")}</p></section>
  <section><h2>${t("hBuild")}</h2><p>${t("build")}</p>
<pre tabindex="0">git clone ${REPO}.git
cd PolyArcade
cargo test --workspace
cargo run -p polyarcade -- --list
bash tools/build-web.sh        # dist/index.html</pre></section>
</main>
<footer><div class="wrap">
  <p>© 2026 Alexandru-Ionuț Chiuță (Alexio) · ${t("footer")}</p>
  <p>${t("version")}: ${VERSION} · ${t("updated")}: ${DATE} · Apache-2.0 · <a href="${REPO}">GitHub</a> · <a href="https://chiuta.ro">chiuta.ro</a> · <a href="https://buymeacoffee.com/echo.of.the.strings">Buy Me a Coffee</a></p>
  <p>${t("contact")}: <a href="mailto:alexio@trom.tf">alexio@trom.tf</a></p>
</div></footer>
<script>
// Fundalul: o mulțime Julia care își schimbă încet constanta. Calculată aici, în pagină; nicio imagine descărcată.
(() => {
  const cv = document.getElementById("fractal"), g = cv.getContext("2d"), W = cv.width, H = cv.height, img = g.createImageData(W, H);
  const still = matchMedia("(prefers-reduced-motion: reduce)").matches;
  function draw(time) {
    const a = time / 9000, cr = -0.78 + 0.1 * Math.cos(a), ci = 0.14 + 0.1 * Math.sin(a * 1.3);
    for (let y = 0, p = 0; y < H; y++) for (let x = 0; x < W; x++, p += 4) {
      let zr = (x / W - .5) * 3.2, zi = (y / H - .5) * 2, n = 0;
      while (n < 48 && zr * zr + zi * zi < 4) { const t = zr * zr - zi * zi + cr; zi = 2 * zr * zi + ci; zr = t; n++; }
      const v = n === 48 ? 0 : Math.sqrt(n / 48); img.data[p] = 20 + 210 * v * v; img.data[p + 1] = 18 + 130 * v; img.data[p + 2] = 34 + 60 * Math.sqrt(v); img.data[p + 3] = 255;
    }
    g.putImageData(img, 0, 0); if (!still && !document.hidden) setTimeout(() => requestAnimationFrame(draw), 60);
  }
  draw(still ? 4000 : performance.now()); document.addEventListener("visibilitychange", () => { if (!document.hidden && !still) requestAnimationFrame(draw); });
})();
</script>
</body>
</html>
`;
}

mkdirSync(at("site/play"), { recursive: true });
SHOWN.forEach(i => { mkdirSync(at(`site/${LANGS[i]}`), { recursive: true }); writeFileSync(at(`site/${LANGS[i]}/index.html`), page(i, 1)); });
writeFileSync(at("site/index.html"), page(0, 0));
writeFileSync(at("site/play/index.html"), readFileSync(at("dist/index.html")));
writeFileSync(at("site/CNAME"), DOMAIN + "\n");
writeFileSync(at("site/.nojekyll"), "");
// citit de butonul „Caută versiune nouă” din joc, numai la apăsare
writeFileSync(at("site/app.json"), JSON.stringify({ name: "PolyArcade", version: VERSION }) + "\n");
if (existsSync(at("web/site/img"))) cpSync(at("web/site/img"), at("site/img"), { recursive: true });
// ---------------------------------------------------------------- README în cele opt limbi, din aceleași texte
const readmeName = l => (l === "en" ? "README.md" : `README.${l}.md`);
SHOWN.forEach(i => {
  const l = LANGS[i], t = k => T[k][i], bar = SHOWN.map(j => (j === i ? `**${NAMES[j]}**` : `[${NAMES[j]}](${readmeName(LANGS[j])})`)).join(" · ");
  writeFileSync(at(readmeName(l)), `# PolyArcade

${bar}

**${t("tagline")}** ${t("badge")}.

${t("version")}: ${VERSION} · ${t("updated")}: ${DATE}

![PolyArcade](web/site/img/joc-3d.webp)

${T.lead[i].replace("{n}", COUNT)}

${t("netNote")}

**▶ ${t("rPlay")}: <https://${DOMAIN}/${l}/>**

## ${t("hDiff")}

${[1, 2, 3, 4, 5, 6, 7].map(n => `- **${t("f" + n)}.** ${t(`f${n}t`)}`).join("\n")}

## ${t("hGames")}

${GAMES[l].map(g => g.name).join(" · ")}

## ${t("hHow")}

1. ${t("h1")}
2. ${t("h2")}
3. ${t("h3")}

## ${t("rBuild")}

${t("build")}

\`\`\`sh
cargo test --workspace                      # ${t("rDoc").toLowerCase()}: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
\`\`\`

## ${t("hClean")}

${t("clean")}

${t("limits")}

## ${t("rDoc")}

- [docs/GHID.ro.md](docs/GHID.ro.md) — ${t("rGuide")}
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — ${t("rClean")}
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, ${DOMAIN}
- [CHANGELOG.md](CHANGELOG.md) — ${t("rChanges")}

## ${t("rLic")}

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · ${t("footer")}

${t("contact")}: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
`);
});

console.log(`site/: ${FULL_COUNT} limbi complete din ${LANGS.length} (${COMPLETE.join(", ") || "nicio limbă suplimentară"}), ${COUNT} jocuri în ${FAMILIES} familii, pagina de joc ${KB} KB, versiunea ${VERSION}`);
