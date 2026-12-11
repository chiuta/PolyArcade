//! Textele PolyArcade, într-un singur tabel.
//!
//! Jocurile nu conțin text: linia lor de informații este un șablon cu chei între
//! acolade, de exemplu `{score}: 120  ·  {h_gems}`. Platforma îl redă cu `render`
//! în limba aleasă. Opt limbi sunt complete; celelalte din `LANGS` cad pe engleză.

/// Limbile cu toate textele traduse, în ordinea coloanelor din tabel.
pub const FULL: [&str; 8] = ["ro", "en", "fr", "it", "es", "pt", "de", "hu"];

const T: &[(&str, [&str; 8])] = &[
    // ------------------------------------------------------------ interfață
    ("won", ["Ai câștigat!", "You won!", "Gagné !", "Hai vinto!", "¡Has ganado!", "Ganhaste!", "Gewonnen!", "Nyertél!"]),
    ("lost", ["Partidă pierdută.", "Game over.", "Partie perdue.", "Partita persa.", "Partida perdida.", "Jogo perdido.", "Spiel verloren.", "Vesztettél."]),
    ("over", ["Partidă încheiată.", "Game finished.", "Partie terminée.", "Partita finita.", "Partida terminada.", "Jogo terminado.", "Spiel beendet.", "A játék véget ért."]),
    ("hint", ["Indiciu", "Hint", "Indice", "Suggerimento", "Pista", "Dica", "Tipp", "Tipp"]),
    ("no_hint", ["Jocul acesta nu are indicii acum.", "This game has no hint right now.", "Ce jeu n'a pas d'indice pour l'instant.", "Questo gioco non ha suggerimenti ora.", "Este juego no tiene pistas ahora.", "Este jogo não tem dicas agora.", "Dieses Spiel hat gerade keinen Tipp.", "Ehhez a játékhoz most nincs tipp."]),
    ("to_move", ["la mutare", "to move", "au trait", "al tratto", "mueve", "joga", "am Zug", "lép"]),
    ("winner", ["câștigă", "wins", "gagne", "vince", "gana", "vence", "gewinnt", "nyer"]),
    ("duel_help", ["mută, apoi trimite linkul 🔗 adversarului", "move, then send the 🔗 link to your opponent", "jouez, puis envoyez le lien 🔗 à l'adversaire", "muovi, poi invia il link 🔗 all'avversario", "mueve y envía el enlace 🔗 a tu rival", "joga e envia a ligação 🔗 ao adversário", "ziehe, dann sende den 🔗-Link an den Gegner", "lépj, majd küldd el a 🔗 linket az ellenfélnek"]),
    ("stage", ["Etapa", "Stage", "Étape", "Tappa", "Etapa", "Etapa", "Etappe", "Szakasz"]),
    ("stages_won", ["etape câștigate", "stages won", "étapes gagnées", "tappe vinte", "etapas ganadas", "etapas ganhas", "gewonnene Etappen", "megnyert szakaszok"]),
    ("next_stage", ["clic pentru etapa următoare", "click for the next stage", "cliquez pour l'étape suivante", "clic per la tappa successiva", "clic para la siguiente etapa", "clique para a etapa seguinte", "Klick für die nächste Etappe", "kattints a következő szakaszhoz"]),
    ("portrait", ["Portretul partidei", "Portrait of the game", "Portrait de la partie", "Ritratto della partita", "Retrato de la partida", "Retrato do jogo", "Porträt der Partie", "A játszma portréja"]),
    ("portrait_help", ["Imaginea iese din mutările tale: aceeași partidă dă mereu același portret.", "The picture comes from your moves: the same game always gives the same portrait.", "L'image vient de vos coups : la même partie donne toujours le même portrait.", "L'immagine nasce dalle tue mosse: la stessa partita dà sempre lo stesso ritratto.", "La imagen sale de tus jugadas: la misma partida da siempre el mismo retrato.", "A imagem vem das tuas jogadas: o mesmo jogo dá sempre o mesmo retrato.", "Das Bild entsteht aus deinen Zügen: dieselbe Partie ergibt immer dasselbe Porträt.", "A kép a lépéseidből születik: ugyanaz a játszma mindig ugyanazt a portrét adja."]),
    ("listen", ["Ascultă partida", "Listen to the game", "Écouter la partie", "Ascolta la partita", "Escuchar la partida", "Ouvir o jogo", "Partie anhören", "Játszma meghallgatása"]),
    ("save_image", ["Salvează imaginea", "Save the picture", "Enregistrer l'image", "Salva l'immagine", "Guardar la imagen", "Guardar a imagem", "Bild speichern", "Kép mentése"]),
    ("save_sound", ["Salvează muzica (WAV)", "Save the music (WAV)", "Enregistrer la musique (WAV)", "Salva la musica (WAV)", "Guardar la música (WAV)", "Guardar a música (WAV)", "Musik speichern (WAV)", "Zene mentése (WAV)"]),
    ("sound", ["Sunet", "Sound", "Son", "Suono", "Sonido", "Som", "Ton", "Hang"]),
    ("gallery", ["Galerie", "Gallery", "Galerie", "Galleria", "Galería", "Galeria", "Galerie", "Galéria"]),
    ("aquarium", ["Acvariu: jocurile se joacă singure", "Aquarium: the games play themselves", "Aquarium : les jeux se jouent tout seuls", "Acquario: i giochi si giocano da soli", "Acuario: los juegos se juegan solos", "Aquário: os jogos jogam-se sozinhos", "Aquarium: Die Spiele spielen sich selbst", "Akvárium: a játékok maguktól játszanak"]),
    ("audio_mode", ["Mod audio: joc fără ecran", "Audio mode: play without the screen", "Mode audio : jouer sans écran", "Modalità audio: giocare senza schermo", "Modo audio: jugar sin pantalla", "Modo áudio: jogar sem ecrã", "Audiomodus: Spielen ohne Bildschirm", "Hangmód: játék képernyő nélkül"]),
    ("audio_help", ["Alt+săgeți mută cursorul · Alt+Enter apasă · Alt+R ascultă rândul · Alt+S spune starea", "Alt+arrows move the cursor · Alt+Enter presses · Alt+R plays the row · Alt+S reads the status", "Alt+flèches déplacent le curseur · Alt+Entrée appuie · Alt+R joue la ligne · Alt+S lit l'état", "Alt+frecce spostano il cursore · Alt+Invio preme · Alt+R suona la riga · Alt+S legge lo stato", "Alt+flechas mueven el cursor · Alt+Intro pulsa · Alt+R toca la fila · Alt+S lee el estado", "Alt+setas movem o cursor · Alt+Enter prime · Alt+R toca a linha · Alt+S lê o estado", "Alt+Pfeile bewegen den Cursor · Alt+Eingabe drückt · Alt+R spielt die Zeile · Alt+S liest den Stand", "Alt+nyilak mozgatják a kurzort · Alt+Enter megnyom · Alt+R lejátssza a sort · Alt+S felolvassa az állást"]),
    ("row", ["rândul", "row", "ligne", "riga", "fila", "linha", "Zeile", "sor"]),
    ("col", ["coloana", "column", "colonne", "colonna", "columna", "coluna", "Spalte", "oszlop"]),
    ("empty", ["gol", "empty", "vide", "vuoto", "vacío", "vazio", "leer", "üres"]),
    ("selected", ["selectat", "selected", "sélectionné", "selezionato", "seleccionado", "selecionado", "ausgewählt", "kijelölve"]),
    ("raised", ["înălțime", "height", "hauteur", "altezza", "altura", "altura", "Höhe", "magasság"]),
    ("grade", ["Grad", "Grade", "Degré", "Grado", "Grado", "Grau", "Grad", "Fokozat"]),
    ("turning", ["Punctul de cotitură: mutarea", "Turning point: move", "Tournant : coup", "Punto di svolta: mossa", "Punto de inflexión: jugada", "Ponto de viragem: jogada", "Wendepunkt: Zug", "Fordulópont: lépés"]),
    ("chance_fell", ["șansa de câștig a scăzut de la", "your winning chance fell from", "vos chances de gagner sont passées de", "la probabilità di vincere è scesa da", "tu probabilidad de ganar bajó de", "a tua hipótese de ganhar caiu de", "deine Gewinnchance fiel von", "a nyerési esélyed ennyiről esett:"]),
    ("to", ["la", "to", "à", "a", "a", "para", "auf", "→"]),
    ("retry_here", ["Reia de aici", "Retry from here", "Reprendre ici", "Riprova da qui", "Reintentar desde aquí", "Tentar daqui", "Von hier neu versuchen", "Újra innen"]),
    ("map", ["Harta: mulțimea Mandelbrot", "The map: the Mandelbrot set", "La carte : l'ensemble de Mandelbrot", "La mappa: l'insieme di Mandelbrot", "El mapa: el conjunto de Mandelbrot", "O mapa: o conjunto de Mandelbrot", "Die Karte: die Mandelbrot-Menge", "A térkép: a Mandelbrot-halmaz"]),
    ("map_help", ["Atinge un punct: el este nivelul. Butonul + mărește în jurul ultimului punct ales.", "Tap a point: it is the level. The + button zooms in around the last point you chose.", "Touchez un point : c'est le niveau. Le bouton + zoome autour du dernier point choisi.", "Tocca un punto: è il livello. Il pulsante + ingrandisce attorno all'ultimo punto scelto.", "Toca un punto: es el nivel. El botón + amplía alrededor del último punto elegido.", "Toca num ponto: é o nível. O botão + amplia em torno do último ponto escolhido.", "Tippe auf einen Punkt: Er ist das Level. Die Taste + zoomt um den zuletzt gewählten Punkt.", "Érints meg egy pontot: az a pálya. A + gomb az utoljára választott pont köré nagyít."]),
    ("intruders_left", ["Intruși rămași", "Intruders left", "Intrus restants", "Intrusi rimasti", "Intrusos restantes", "Intrusos restantes", "Verbleibende Eindringlinge", "Hátralévő betolakodók"]),
    ("h_intruder", ["desenul urmează o regulă; clic pe celulele care o încalcă", "the picture follows a rule; click the cells that break it", "le dessin suit une règle ; cliquez sur les cases qui l'enfreignent", "il disegno segue una regola; clic sulle caselle che la violano", "el dibujo sigue una regla; clic en las casillas que la rompen", "o desenho segue uma regra; clique nas casas que a quebram", "das Bild folgt einer Regel; klicke auf die Felder, die sie brechen", "a rajz egy szabályt követ; kattints a szabályt megszegő mezőkre"]),
    ("notes", ["Partida adnotată", "Annotated game", "Partie annotée", "Partita annotata", "Partida anotada", "Jogo anotado", "Kommentierte Partie", "Elemzett játszma"]),
    ("notes_key", ["?? gafă · ? greșeală · ! mutare bună · = mutarea indiciului · cifrele: șansa de câștig înainte → după", "?? blunder · ? mistake · ! good move · = the hint's move · numbers: winning chance before → after", "?? gaffe · ? erreur · ! bon coup · = le coup de l'indice · chiffres : chances de gain avant → après", "?? svista · ? errore · ! buona mossa · = la mossa del suggerimento · numeri: probabilità di vittoria prima → dopo", "?? pifia · ? error · ! buena jugada · = la jugada de la pista · números: probabilidad de ganar antes → después", "?? gafe · ? erro · ! boa jogada · = a jogada da dica · números: hipótese de ganhar antes → depois", "?? Patzer · ? Fehler · ! guter Zug · = der Zug des Tipps · Zahlen: Gewinnchance vorher → nachher", "?? baklövés · ? hiba · ! jó lépés · = a tipp lépése · számok: nyerési esély előtte → utána"]),
    ("your_chance", ["șansa ta", "your chance", "vos chances", "la tua probabilità", "tu probabilidad", "a tua hipótese", "deine Chance", "az esélyed"]),
    ("playing", ["În joc", "Playing", "En cours", "In gioco", "En juego", "Em jogo", "Läuft", "Játékban"]),
    ("choose", ["Alege un joc", "Choose a game", "Choisissez un jeu", "Scegli un gioco", "Elige un juego", "Escolhe um jogo", "Wähle ein Spiel", "Válassz játékot"]),
    ("seed", ["Sămânță", "Seed", "Graine", "Seme", "Semilla", "Semente", "Startwert", "Kezdőérték"]),
    ("new", ["Partidă nouă", "New game", "Nouvelle partie", "Nuova partita", "Nueva partida", "Novo jogo", "Neues Spiel", "Új játék"]),
    ("help_term", [
        "Comenzi: «x y» = clic pe celulă · o tastă/cuvânt = comandă · q = ieșire",
        "Commands: \"x y\" = click a cell · a key/word = command · q = quit",
        "Commandes : « x y » = clic sur une case · une touche/un mot = commande · q = quitter",
        "Comandi: «x y» = clic su una casella · un tasto/parola = comando · q = esci",
        "Órdenes: «x y» = clic en una casilla · una tecla/palabra = orden · q = salir",
        "Comandos: «x y» = clique numa casa · uma tecla/palavra = comando · q = sair",
        "Befehle: „x y“ = Klick auf ein Feld · Taste/Wort = Befehl · q = Ende",
        "Parancsok: „x y” = kattintás a mezőre · billentyű/szó = parancs · q = kilépés",
    ]),
    ("help_3d", [
        "În 3D: trage pentru a roti, rotița sau două degete pentru apropiere, atingere scurtă pentru a juca.",
        "In 3D: drag to rotate, wheel or two fingers to zoom, short tap to play.",
        "En 3D : glissez pour tourner, molette ou deux doigts pour zoomer, appui bref pour jouer.",
        "In 3D: trascina per ruotare, rotella o due dita per lo zoom, tocco breve per giocare.",
        "En 3D: arrastra para girar, rueda o dos dedos para acercar, toque breve para jugar.",
        "Em 3D: arrasta para rodar, roda ou dois dedos para aproximar, toque breve para jogar.",
        "In 3D: ziehen zum Drehen, Mausrad oder zwei Finger zum Zoomen, kurz tippen zum Spielen.",
        "3D-ben: húzással forgatás, görgővel vagy két ujjal nagyítás, rövid érintéssel játék.",
    ]),
    ("undo", ["Anulează ultima mutare", "Undo the last move", "Annuler le dernier coup", "Annulla l'ultima mossa", "Deshacer la última jugada", "Anular a última jogada", "Letzten Zug zurücknehmen", "Utolsó lépés visszavonása"]),
    ("daily", ["Sămânța zilei", "Seed of the day", "Graine du jour", "Seme del giorno", "Semilla del día", "Semente do dia", "Startwert des Tages", "A nap kezdőértéke"]),
    ("proof", ["Copiază dovada partidei", "Copy the game proof", "Copier la preuve de la partie", "Copia la prova della partita", "Copiar la prueba de la partida", "Copiar a prova do jogo", "Spielbeweis kopieren", "Játékbizonyíték másolása"]),
    ("proof_copied", ["Dovada a fost copiată: oricine o deschide poate rejuca și verifica partida.", "Proof copied: anyone who opens it can replay and verify the game.", "Preuve copiée : quiconque l'ouvre peut rejouer et vérifier la partie.", "Prova copiata: chiunque la apra può rigiocare e verificare la partita.", "Prueba copiada: quien la abra puede repetir y verificar la partida.", "Prova copiada: quem a abrir pode repetir e verificar o jogo.", "Beweis kopiert: Wer ihn öffnet, kann das Spiel nachspielen und prüfen.", "Bizonyíték másolva: aki megnyitja, újrajátszhatja és ellenőrizheti a játékot."]),
    ("proof_ok", ["Dovadă verificată prin rejucare", "Proof verified by replay", "Preuve vérifiée par rejeu", "Prova verificata rigiocando", "Prueba verificada por repetición", "Prova verificada por repetição", "Beweis durch Nachspielen geprüft", "Bizonyíték újrajátszással ellenőrizve"]),
    ("proof_bad", ["Dovadă invalidă", "Invalid proof", "Preuve invalide", "Prova non valida", "Prueba no válida", "Prova inválida", "Ungültiger Beweis", "Érvénytelen bizonyíték"]),
    ("ghost", ["Fantoma", "Ghost", "Fantôme", "Fantasma", "Fantasma", "Fantasma", "Geist", "Szellem"]),
    ("resumed", ["Partidă reluată de unde ai rămas.", "Game resumed where you left off.", "Partie reprise là où vous l'aviez laissée.", "Partita ripresa da dove eri rimasto.", "Partida reanudada donde la dejaste.", "Jogo retomado onde ficaste.", "Spiel dort fortgesetzt, wo du aufgehört hast.", "A játék ott folytatódik, ahol abbahagytad."]),
    // ------------------------------------------------------------ etichete
    ("score", ["Scor", "Score", "Score", "Punteggio", "Puntos", "Pontos", "Punkte", "Pontszám"]),
    ("moves", ["Mutări", "Moves", "Coups", "Mosse", "Movimientos", "Jogadas", "Züge", "Lépések"]),
    ("moves_left", ["mutări rămase", "moves left", "coups restants", "mosse rimaste", "movimientos restantes", "jogadas restantes", "Züge übrig", "hátralévő lépések"]),
    ("tiles_left", ["Piese rămase", "Tiles left", "Tuiles restantes", "Tessere rimaste", "Fichas restantes", "Peças restantes", "Steine übrig", "Hátralévő lapok"]),
    ("to_find", ["De găsit", "To find", "À trouver", "Da trovare", "Por encontrar", "Por encontrar", "Zu finden", "Keresendő"]),
    ("mistakes", ["Greșeli", "Mistakes", "Erreurs", "Errori", "Errores", "Erros", "Fehler", "Hibák"]),
    ("length", ["Lungime", "Length", "Longueur", "Lunghezza", "Longitud", "Comprimento", "Länge", "Hossz"]),
    ("you", ["Tu", "You", "Vous", "Tu", "Tú", "Tu", "Du", "Te"]),
    ("computer", ["calculator", "computer", "ordinateur", "computer", "ordenador", "computador", "Computer", "számítógép"]),
    ("opponent", ["adversar", "opponent", "adversaire", "avversario", "rival", "adversário", "Gegner", "ellenfél"]),
    ("draw", ["egalitate", "draw", "match nul", "pareggio", "empate", "empate", "Unentschieden", "döntetlen"]),
    ("finished", ["partidă încheiată", "game finished", "partie terminée", "partita finita", "partida terminada", "jogo terminado", "Spiel beendet", "a játék véget ért"]),
    ("gold", ["Aur", "Gold", "Or", "Oro", "Oro", "Ouro", "Gold", "Arany"]),
    ("lives", ["vieți", "lives", "vies", "vite", "vidas", "vidas", "Leben", "életek"]),
    ("wave", ["val", "wave", "vague", "ondata", "oleada", "vaga", "Welle", "hullám"]),
    ("downed", ["Doborâți", "Downed", "Abattus", "Abbattuti", "Derribados", "Abatidos", "Abgeschossen", "Lelőve"]),
    ("food", ["hrană", "food", "nourriture", "cibo", "comida", "comida", "Nahrung", "élelem"]),
    ("wood", ["lemn", "wood", "bois", "legno", "madera", "madeira", "Holz", "fa"]),
    ("workers", ["muncitori liberi", "free workers", "ouvriers libres", "operai liberi", "obreros libres", "trabalhadores livres", "freie Arbeiter", "szabad munkások"]),
    ("time", ["timp", "time", "temps", "tempo", "tiempo", "tempo", "Zeit", "idő"]),
    ("coins", ["Monede", "Coins", "Pièces", "Monete", "Monedas", "Moedas", "Münzen", "Érmék"]),
    ("days_left", ["zile rămase", "days left", "jours restants", "giorni rimasti", "días restantes", "dias restantes", "Tage übrig", "hátralévő napok"]),
    ("diffs_left", ["Diferențe rămase", "Differences left", "Différences restantes", "Differenze rimaste", "Diferencias restantes", "Diferenças restantes", "Unterschiede übrig", "Hátralévő különbségek"]),
    ("distance", ["Distanță", "Distance", "Distance", "Distanza", "Distancia", "Distância", "Strecke", "Távolság"]),
    ("kicks", ["lovituri", "kicks", "tirs", "tiri", "tiros", "remates", "Schüsse", "lövések"]),
    ("ceiling_in", ["lovituri până coboară tavanul", "shots until the ceiling drops", "tirs avant la descente du plafond", "tiri prima che scenda il soffitto", "tiros hasta que baje el techo", "tiros até o teto descer", "Schüsse, bis die Decke sinkt", "lövés a plafon süllyedéséig"]),
    ("reserve", ["rânduri de rezervă", "rows in reserve", "rangées en réserve", "file di riserva", "filas de reserva", "filas de reserva", "Reihen in Reserve", "tartalék sorok"]),
    ("ceiling_stopped", ["tavanul nu mai coboară", "the ceiling has stopped", "le plafond ne descend plus", "il soffitto non scende più", "el techo ya no baja", "o teto já não desce", "die Decke sinkt nicht mehr", "a plafon már nem süllyed"]),
    // ------------------------------------------------------------ indicații
    ("h_arrows", ["săgeți: stânga, dreapta, sus, jos", "arrows: left, right, up, down", "flèches : gauche, droite, haut, bas", "frecce: sinistra, destra, su, giù", "flechas: izquierda, derecha, arriba, abajo", "setas: esquerda, direita, cima, baixo", "Pfeile: links, rechts, oben, unten", "nyilak: balra, jobbra, fel, le"]),
    ("h_sudoku", ["Clic pe o celulă, apoi 1–9 (0 șterge)", "Click a cell, then 1–9 (0 clears)", "Cliquez sur une case, puis 1–9 (0 efface)", "Clic su una casella, poi 1–9 (0 cancella)", "Clic en una casilla y luego 1–9 (0 borra)", "Clique numa casa e depois 1–9 (0 apaga)", "Feld anklicken, dann 1–9 (0 löscht)", "Kattints egy mezőre, majd 1–9 (0 töröl)"]),
    ("h_lights", ["stinge toate luminile", "switch off every light", "éteignez toutes les lumières", "spegni tutte le luci", "apaga todas las luces", "apaga todas as luzes", "schalte alle Lichter aus", "kapcsold le az összes lámpát"]),
    ("h_cards", ["clic pe sursă, apoi pe destinație; al doilea clic pe aceeași carte o urcă", "click the source, then the destination; a second click on the same card sends it up", "cliquez sur la source, puis la destination ; un second clic sur la même carte la monte", "clic sull'origine, poi sulla destinazione; un secondo clic sulla stessa carta la manda su", "clic en el origen y luego en el destino; un segundo clic en la misma carta la sube", "clique na origem e depois no destino; um segundo clique na mesma carta envia-a para cima", "erst Quelle, dann Ziel anklicken; ein zweiter Klick auf dieselbe Karte legt sie ab", "kattints a forrásra, majd a célra; ugyanarra a lapra másodszor kattintva felkerül"]),
    ("h_tiles", ["potrivește două piese libere identice", "match two identical free tiles", "associez deux tuiles libres identiques", "abbina due tessere libere uguali", "empareja dos fichas libres iguales", "junta duas peças livres iguais", "finde zwei gleiche freie Steine", "párosíts két egyforma szabad lapot"]),
    ("h_words", ["clic pe prima și pe ultima literă", "click the first and the last letter", "cliquez sur la première et la dernière lettre", "clic sulla prima e sull'ultima lettera", "clic en la primera y la última letra", "clique na primeira e na última letra", "ersten und letzten Buchstaben anklicken", "kattints az első és az utolsó betűre"]),
    ("h_letter", ["tastează o literă", "type a letter", "tapez une lettre", "digita una lettera", "escribe una letra", "escreve uma letra", "tippe einen Buchstaben", "írj be egy betűt"]),
    ("h_gems", ["schimbă două pietre vecine", "swap two neighbouring gems", "échangez deux gemmes voisines", "scambia due gemme vicine", "intercambia dos gemas vecinas", "troca duas gemas vizinhas", "tausche zwei benachbarte Steine", "cserélj fel két szomszédos követ"]),
    ("h_picture", ["Clic: plin → marcat gol → șters. Cifrele arată grupurile pline din rând și coloană.", "Click: filled → marked empty → cleared. The numbers give the filled groups in each row and column.", "Clic : plein → marqué vide → effacé. Les chiffres donnent les groupes pleins de chaque ligne et colonne.", "Clic: pieno → segnato vuoto → cancellato. I numeri indicano i gruppi pieni di ogni riga e colonna.", "Clic: lleno → marcado vacío → borrado. Los números indican los grupos llenos de cada fila y columna.", "Clique: cheio → marcado vazio → apagado. Os números indicam os grupos cheios de cada linha e coluna.", "Klick: gefüllt → als leer markiert → gelöscht. Die Zahlen nennen die gefüllten Gruppen je Zeile und Spalte.", "Kattintás: teli → üresnek jelölt → törölt. A számok a sorok és oszlopok teli csoportjait adják meg."]),
    ("h_column", ["clic pe o coloană", "click a column", "cliquez sur une colonne", "clic su una colonna", "clic en una columna", "clique numa coluna", "Spalte anklicken", "kattints egy oszlopra"]),
    ("h_snake", ["săgeți sau clic în direcția dorită", "arrows, or click in the direction you want", "flèches, ou clic dans la direction voulue", "frecce, o clic nella direzione voluta", "flechas, o clic en la dirección deseada", "setas, ou clique na direção desejada", "Pfeile oder Klick in die gewünschte Richtung", "nyilak, vagy kattints a kívánt irányba"]),
    ("h_reversi", ["mută pe un pătrat marcat", "play on a marked square", "jouez sur une case marquée", "gioca su una casella segnata", "juega en una casilla marcada", "joga numa casa marcada", "setze auf ein markiertes Feld", "lépj egy megjelölt mezőre"]),
    ("h_tower", ["clic în afara traseului: turn", "click off the trail: tower", "clic hors du chemin : tour", "clic fuori dal percorso: torre", "clic fuera del camino: torre", "clique fora do caminho: torre", "Klick neben dem Weg: Turm", "kattints az úton kívül: torony"]),
    ("h_lane", ["săgeți sau clic pe coloană", "arrows, or click a column", "flèches, ou clic sur une colonne", "frecce, o clic su una colonna", "flechas, o clic en una columna", "setas, ou clique numa coluna", "Pfeile oder Klick auf eine Spalte", "nyilak, vagy kattints egy oszlopra"]),
    ("h_crew", ["clic pe o grămadă sau pe un obstacol", "click a pile or an obstacle", "cliquez sur un tas ou un obstacle", "clic su un mucchio o un ostacolo", "clic en un montón o un obstáculo", "clique num monte ou num obstáculo", "Haufen oder Hindernis anklicken", "kattints egy halomra vagy akadályra"]),
    ("h_garden", ["jos alegi cultura; clic pe strat: semeni sau culegi", "pick the crop below; click a bed to sow or harvest", "choisissez la culture en bas ; cliquez sur une parcelle pour semer ou récolter", "scegli la coltura in basso; clic su un'aiuola per seminare o raccogliere", "elige el cultivo abajo; clic en un bancal para sembrar o cosechar", "escolhe a cultura em baixo; clique num canteiro para semear ou colher", "unten die Pflanze wählen; Beet anklicken zum Säen oder Ernten", "lent válassz növényt; ágyásra kattintva vetsz vagy aratsz"]),
    ("h_diff", ["clic pe o celulă care diferă între cele două imagini", "click a cell that differs between the two pictures", "cliquez sur une case qui diffère entre les deux images", "clic su una casella diversa tra le due immagini", "clic en una casilla que difiera entre las dos imágenes", "clique numa casa que difira entre as duas imagens", "klicke auf ein Feld, das sich in den beiden Bildern unterscheidet", "kattints egy mezőre, amely eltér a két képen"]),
    ("n_shoot", ["tragi: alege o zonă", "your shot: pick a zone", "à vous de tirer : choisissez une zone", "tiri tu: scegli una zona", "tiras tú: elige una zona", "rematas tu: escolhe uma zona", "du schießt: wähle eine Zone", "te lősz: válassz zónát"]),
    ("n_keep", ["aperi: alege unde plonjezi", "you keep: pick where to dive", "vous gardez : choisissez où plonger", "pari tu: scegli dove tuffarti", "paras tú: elige adónde lanzarte", "defendes tu: escolhe para onde saltar", "du hältst: wähle, wohin du springst", "te védesz: válaszd ki, hová vetődsz"]),
    ("t_goal", ["Gol!", "Goal!", "But !", "Gol!", "¡Gol!", "Golo!", "Tor!", "Gól!"]),
    ("t_saved", ["Portarul a apărat.", "The keeper saved it.", "Le gardien a arrêté le tir.", "Il portiere ha parato.", "El portero lo ha parado.", "O guarda-redes defendeu.", "Der Torwart hat gehalten.", "A kapus védett."]),
    ("t_over", ["Peste bară.", "Over the bar.", "Au-dessus de la barre.", "Sopra la traversa.", "Por encima del larguero.", "Por cima da barra.", "Über die Latte.", "A léc fölé."]),
    ("t_conceded", ["Ai primit gol.", "You conceded.", "Vous avez encaissé un but.", "Hai subito gol.", "Has encajado un gol.", "Sofreste um golo.", "Du hast ein Tor kassiert.", "Gólt kaptál."]),
    ("t_you_saved", ["Ai apărat!", "You saved it!", "Vous l'avez arrêté !", "Hai parato!", "¡Lo has parado!", "Defendeste!", "Gehalten!", "Védtél!"]),
    ("t_they_over", ["Adversarul a tras peste bară.", "The opponent shot over the bar.", "L'adversaire a tiré au-dessus.", "L'avversario ha tirato alto.", "El rival ha tirado por encima.", "O adversário rematou por cima.", "Der Gegner schoss drüber.", "Az ellenfél fölé lőtt."]),
];

fn column(lang: &str) -> usize {
    FULL.iter().position(|&l| l == lang).unwrap_or(1) // limbă necunoscută: engleză
}

/// Textul cheii în limba dată, dacă cheia există.
pub fn tr(lang: &str, key: &str) -> Option<&'static str> {
    T.iter().find(|(k, _)| *k == key).map(|(_, row)| row[column(lang)])
}

/// Înlocuiește fiecare `{cheie}` din șablon cu textul ei. Cheile necunoscute rămân neschimbate.
pub fn render(lang: &str, template: &str) -> String {
    let mut out = String::with_capacity(template.len() + 32);
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        let tail = &rest[open + 1..];
        match tail.find('}').and_then(|close| tr(lang, &tail[..close]).map(|text| (close, text))) {
            Some((close, text)) => {
                out.push_str(text);
                rest = &tail[close + 1..];
            }
            None => {
                out.push('{');
                rest = tail;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn table_is_complete_and_keys_are_unique() {
        let mut keys: Vec<&str> = T.iter().map(|(k, _)| *k).collect();
        let n = keys.len();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), n, "chei duplicate");
        for (key, row) in T {
            for (i, text) in row.iter().enumerate() {
                assert!(!text.trim().is_empty(), "{key} lipsește în {}", FULL[i]);
                assert!(!text.contains('{') && !text.contains('}'), "{key} în {}", FULL[i]);
            }
        }
    }

    #[test]
    fn render_replaces_known_keys_only() {
        assert_eq!(render("ro", "{score}: 120  ·  {h_gems}"), "Scor: 120  ·  schimbă două pietre vecine");
        assert_eq!(render("de", "{score}: 120"), "Punkte: 120");
        assert_eq!(render("xx", "{score}"), "Score"); // limbă necunoscută → engleză
        assert_eq!(render("ro", "{nu_exista} {score} {"), "{nu_exista} Scor {");
        assert_eq!(render("hu", "fără chei ● ♣"), "fără chei ● ♣");
    }
}
