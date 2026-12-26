# PolyArcade — ghid tehnic

Colecție de jocuri originale, scrise clean-room în Rust, care rulează identic pe desktop și în browser (WebAssembly). Modelul este PolyTabletop: un catalog, câte un motor pe familie de mecanici, fiecare joc o mașină de stări deterministă.

Harta genurilor vine din catalogul gametop.com. De acolo nu se preia nimic altceva: nici titluri, nici niveluri, nici grafică, nici cod. Vezi `catalog/`.

## Stare (v0.35.0)

| Familie | Motor | Jocuri jucabile |
| --- | --- | --- |
| F1 Scene | `engine-scenes` | Diferențe în fractal (două imagini Julia, șase diferențe); Intrusul din fractal (un desen făcut după o regulă — triunghiul lui Sierpinski, covorul, șirul Thue–Morse sau praful lui Cantor — cu cinci celule care o încalcă; trei greșeli permise) |
| F2 Grilă | `engine-grid` | Schimb de pietre (potrivire de trei, 1.500 de puncte în 20 de mutări); Arhitectul (colorezi o tablă 5×5 până când automatul lacom o pierde, deși are soluție; programul verifică amândouă condițiile) și Tabla construită (nivelul făcut de un arhitect, cu sămânța egală cu codul tablei); Jocul inventat (regulile sunt alese de program din piese — grilă, culori, mărimea grupului, gravitație, reumplere, țintă — și păstrate doar dacă un automat lacom câștigă, iar șase automate la întâmplare nu) |
| F3 Gestiune | `engine-crew` | Echipa de drum (muncitori, resurse, obstacole, limită de timp) |
| F4 Cărți | `engine-cards` | Șapte coloane |
| F5 Piese | `engine-tiles` | Perechi de piese (așezări generate, mereu rezolvabile) |
| F6 Bile | `engine-bubbles` | Bile pe coloane (tun pe coloane, tavan care coboară) |
| F7 Imagine | `engine-picture` | Tablou din cifre (nonogramă 8×8), Tablou fractal (Sierpinski, covor, Julia) |
| F9 Curse | `engine-race` | Drumul fractal (traseu din deplasarea punctului de mijloc) |
| F8 Arcade | `engine-arcade` | Șarpele (primul joc în timp real) |
| F10 Tir | `engine-shooter` | Paznicul stelar (shooter vertical, 40 de intruși) |
| F11 Apărare | `engine-defense` | Turnuri pe traseu (8 valuri, traseu generat) |
| F12 Masă | `engine-board` | Reversi împotriva calculatorului; Reversi în doi, prin linkuri |
| F13 Cuvinte | `engine-words` | Vânătoare de cuvinte, Ghicește cuvântul |
| F14 Logică | `engine-logic` | Puteri de doi, Sudoku (soluție unică), Stinge luminile, Restauratorul (o partidă câștigată de Stinge luminile sau Arheologul din care lipsesc una sau două mutări; cele știute se joacă singure și sunt marcate pe tablă); Arheologul (jocul de alunecare jucat invers: se dau tabla de la început și cea găsită, se reconstituie cele patru mutări) |
| F15 Sport | `engine-sport` | Lovituri de departajare (tragi și aperi, cinci serii, apoi moarte subită) |
| F16 Simulare | `engine-sim` | Grădina (două culturi, sezon de 105 zile) |

Toate cele șaisprezece familii au cel puțin un joc; `catalog/SUMAR.md` arată câte titluri din inventar cad în fiecare.

Limite cunoscute ale acestei versiuni:

- vederea 3D există doar în pagina web; aplicația de desktop are deocamdată doar terminalul, iar stratul `wgpu` din specificație nu este scris;
- în 3D există doar două forme, cutia rotunjită și elipsoidul; obiectele nu alunecă de la o celulă la alta, ci dispar și apar;
- fluiditatea 3D a fost verificată doar cu randare software, nu pe un telefon real;
- opt limbi sunt complete (română, engleză, franceză, italiană, spaniolă, portugheză, germană, maghiară); celelalte 19 din `LANGS` cad pe engleză. Traducerile nu au fost revizuite de vorbitori nativi;
- jocurile de cuvinte au liste doar în română și engleză, scurte și fără diacritice; în celelalte limbi folosesc lista engleză;
- Lovituri de departajare e singurul sport și nu are fizică de minge;
- Diferențe în fractal acoperă din familia scenelor doar varianta „găsește diferențele”, fără poveste, inventar și mini-jocuri;
- Drumul fractal are viteză constantă și niciun adversar;
- Echipa de drum are două resurse și două feluri de obstacole, fără clădiri;
- Grădina are două culturi și niciun eveniment (vreme, dăunători);
- Turnuri pe traseu are un singur tip de turn și un singur tip de inamic;
- Paznicul stelar are un singur tip de intrus, care coboară drept;
- Bile pe coloane trage drept în sus, pe coloană, nu sub unghi;
- Reversi are un adversar simplu, de un singur nivel;
- în terminal, Șarpele avansează un pas la fiecare linie introdusă;
- Schimb de pietre are un singur tip de nivel (țintă de scor), fără obstacole și bonusuri;
- Tablou din cifre acceptă orice desen care respectă cifrele; soluția nu este garantat unică;
- Șapte coloane împarte cărțile la întâmplare, fără garanția că partida se poate câștiga.

## Vederea 3D

Pagina web desenează toate jocurile în 3D, cu un renderer WebGL2 scris de mână, fără biblioteci: cutii cu muchii rotunjite, soare cu umbre moi, reflexia cerului, glife pe fața de sus, cameră orbitală și selecție prin rază. Jocurile nu știu nimic despre 3D; ele dau doar o înălțime opțională pe celulă (`View::lift`), folosită pentru straturile reale din Perechi de piese, relieful din Drumul fractal și turnurile din Turnuri pe traseu. Bilele, lămpile, bolovanii și discurile de Reversi sunt elipsoizi exacți, calculați pe fragment (raza intersectată cu elipsoidul, cu adâncime proprie și umbră corectă), fără plasă de triunghiuri. În jocurile pe ture, obiectele noi apar cu un mic salt, iar cele scoase se sparg în scântei. Diferențe în fractal își arată mulțimea Julia ca relief. Butonul 2D/3D comută înapoi la grila plată; `?mod=2d` pornește direct în 2D.

## Dovezi, sămânța zilei, fantomă

Fiindcă jocurile sunt deterministe, o partidă întreagă este jocul, sămânța și lista de intrări. `polyarcade_core::replay` o scrie ca text scurt, de forma `PA1~stinge-luminile~9~ro~c11c32c04`. Din aceeași înregistrare ies patru funcții:

- **dovada**: butonul 🔗 dă un link; cine îl deschide rejoacă partida și vede rezultatul calculat, nu declarat. În terminal: `polyarcade --verify 'PA1~…'`;
- **anularea** ultimei mutări (↶), în jocurile pe ture, și **reluarea** partidei întrerupte la redeschiderea paginii;
- **sămânța zilei** (☀): aceeași partidă pentru toată lumea, calculată din data UTC și din joc;
- **fantoma**: în jocurile în timp real, ultima cursă pe aceeași sămânță rulează alături de cea nouă; un link de provocare trimite fantoma altcuiva.

- **duelul prin corespondență**: în „Reversi în doi” fiecare jucător mută și trimite linkul 🔗 celuilalt, care continuă aceeași partidă;
- **maratonul**: cinci jocuri scurte la rând, alese de sămânță, cu o singură dovadă pentru toată proba; se câștigă cu trei etape din cinci.

Nimic din toate acestea nu folosește un server.

## Portretul și partitura partidei

La sfârșitul unei partide, pagina arată **portretul** ei: o imagine Julia aleasă în întregime de octeții dovezii (`polyarcade_core::fractal::portrait`). Aceeași partidă dă mereu aceeași imagine, iar o singură mutare schimbată dă alta. Portretele se strâng într-o galerie; un clic pe unul reîncarcă partida.

Fiecare intrare este și o **notă**, într-o gamă pentatonică aleasă de sămânță: coloana dă treapta, rândul dă registrul. Butonul ♪ cântă toată partida, iar partitura se poate salva ca WAV. Sunetul e sintetizat pe loc; proiectul nu conține nicio înregistrare.

## Vederea sonoră și acvariul

**Modul audio** (👂) este a patra vedere, pe lângă terminal, 2D și 3D, pentru joc fără ecran. Alt+săgeți mută un cursor pe grilă; fiecare celulă e descrisă într-o regiune `aria-live` (pentru cititoarele de ecran) și rostită prin sinteza vocală a browserului, iar un ton îi dă felul prin înălțime și locul prin stânga–dreapta. Alt+Enter apasă celula, Alt+R cântă și citește rândul, Alt+S spune starea. Schimbările liniei de informații se anunță singure în jocurile pe ture.

**Acvariul** (🐠) lasă jocurile să se joace singure, după indicii, unul după altul, cu camera 3D plimbându-se și cu mutările drept muzică.

## Gradul, punctul de cotitură și harta

`polyarcade_catalog::analysis` măsoară partidele cu un jucător automat care urmează indiciile și, din când în când, greșește.

- **Gradul** (1–10) al unei semințe vine din 12 partide automate cu tot mai multe greșeli: cu cât automatul mai câștigă, cu atât partida e mai iertătoare. E determinist și apare lângă linia de informații. Paisprezece jocuri au grad; la cele în care indiciile duc mereu la victorie gradul este mereu 1, deci spune ceva doar la jocurile cu risc (Bile pe coloane, Schimb de pietre, Turnuri pe traseu, Reversi, Drumul fractal).
- **Punctul de cotitură**: după o partidă pierdută, pagina arată mutarea la care șansa de câștig, estimată prin continuări automate, a scăzut cel mai mult, și oferă reluarea partidei dinaintea ei, cu indiciul de atunci.
- **Partida adnotată** (📝, după sfârșit): cel mult 30 de mutări răspândite egal, fiecare cu șansa de câștig dinainte și de după și cu un semn (`??` pierdere de cel puțin 50 de puncte, `?` de cel puțin 25, `!` câștig de cel puțin 25, `=` mutarea este chiar indiciul). Un clic pe o mutare întoarce partida acolo. Șansele sunt estimări din opt continuări automate, deci aproximative.
- **Șansa ta**: lângă grad, pagina arată șansa ta de a câștiga partida aceea. Vine dintr-un nivel pe fiecare joc, pe aceeași scară cu gradul, ținut doar în browser și corectat după fiecare partidă jucată fără indicii, fără reluări și în afara acvariului.
- După sfârșitul unei partide nu se mai înregistrează nicio intrare: dovada se oprește la ultima mutare.
- **De ce merge** (❓): matematica din spatele jocului, pe tabla curentă, în cele opt limbi. La Stinge luminile marchează celulele care mai trebuie apăsate (și se actualizează după fiecare apăsare); la Sudoku, indiciile de neînlocuit; la Intrusul din fractal spune regula desenului; la Diferențe în fractal, de unde vine mulțimea Julia. Celelalte jocuri nu au încă o explicație. Deschiderea ei contează ca ajutor pentru „Șansa ta”.
- **Relicve**: harta are șase locuri cu nume (centrul cardioidei, centrul bulbului de perioadă 2, gâtul de la −0,75, punctul Misiurewicz *i*, vârful antenei, centrul bulbului de perioadă 3). Cine alege un punct aproape de unul îl descoperă și citește ce e special acolo; afirmațiile din texte sunt verificate de testul `relics_are_what_their_texts_say`.
- **Compozitorul**: în jocurile cu indicii, cât de plină e tabla alege acordul (dominantă, subdominantă, tonică), o mutare care e chiar indiciul cântă o notă din acord, iar una care se abate cântă o secundă mică sau un triton peste fundamentală. Partitura și fișierul WAV folosesc aceleași voci (`pa_harmony`). Tastele și jocurile fără indicii păstrează nota pentatonică.
- **Turneul din sală** (🏟): ecranul gazdă arată codul QR al partidei (`#s=joc~sămânță`); participanții o joacă pe telefon, apasă ▦ după sfârșit și arată codul dovezii lor, cu nume. Gazda rejoacă fiecare dovadă (`pa_verify`) și ține clasamentul local: câștigătorii întâi, apoi cele mai puține mutări. Scanarea cu camera folosește `BarcodeDetector`, care lipsește din unele browsere; acolo se lipește linkul dovezii. Codificatorul QR e scris de mână (`qrMatrix`); `node tools/qr-check.mjs && python3 tools/qr-reference.py` îl compară modul cu modul cu biblioteca `qrcode`, pentru toate cele 40 de versiuni.
- **Antrenamentul țintit** (🎯): fiecare punct de cotitură cu indiciu devine un exercițiu, păstrat ca dovadă tăiată la acel punct (`pa_cut`). Revine după o zi; un răspuns bun (mutarea indiciului) dublează intervalul — 2, 4, 8, 16 zile —, unul greșit îl readuce la o zi, iar după cinci reușite la rând exercițiul dispare. Totul stă în browser.
- **Duetul**: după o partidă, lipești dovada unui prieten pentru aceeași sămânță. Pagina o rejoacă, arată mutarea la care v-ați despărțit, cântă cele două partituri împreună (tu în stânga, prietenul în dreapta) și te poate întoarce la despărțire. Cele două partide nu sunt încă redate vizual una lângă alta.
- **Atingere și vibrații** (✋, în vederea 2D): degetul plimbat pe tablă primește la fiecare celulă o vibrație după felul ei (goală, simplă, cu text, marcată) și tonul ei; dubla atingere apasă. Unde browserul nu are `navigator.vibrate` (de pildă pe iPhone) rămân doar tonurile.
- **Cooperare pe două telefoane** (🤝): aceeași sămânță, două roluri. Ghidul vede doar indiciile și nu poate apăsa nimic; pilotul joacă fără să le vadă; se vorbește cu voce. Ghidul primește un cod QR care deschide pe telefonul partenerului aceeași partidă, în rolul de pilot (`#s=joc~sămânță&r=2`). Merge la Tablou din cifre, Tablou fractal și Arheologul (`Game::split`); nu e nevoie de rețea, fiindcă ghidul vede doar lucruri care nu se schimbă.
- **Arena automatelor** (🤖): scrii reguli, câte una pe linie, iar automatul joacă partida zilei; la fiecare pas se execută prima regulă care se aplică. Acțiuni: `hint [P%]`, `random`, `key K`, `cell X Y`; condiții: `until N:`, `after N:`, `every N:` (și formele românești `indiciu`, `intamplare`, `tasta`, `celula`, `pana`, `dupa`, `la`). Rezultatul e o dovadă obișnuită, încărcată pe tablă, deci se poate adnota, trimite sau înscrie în Turneul din sală. Clasamentul programelor încercate se ține local. Limbajul e în `catalog::arena`.
- **Continentele** (bifa de sub hartă, pornită implicit): locul punctului alege lumea — cardioida și estul: logică; bulbul de perioadă 2: potriviri și mese; antena: timp real; nordul și sudul: imagini și cuvinte — și, în ea, jocul. Apropierea de frontieră alege gradul țintă (2, 4, 6 sau 9), iar dintre șase semințe vecine cu punctul se ia cea cu gradul măsurat cel mai apropiat (`catalog::continents`). Limită: gradele măsurate ale multor jocuri stau într-un interval îngust, așa că ținta e adesea ratată cu mult; motoarele nu primesc încă parametri de dificultate. Fără bifă, harta alege doar sămânța, ca înainte.
- **Provocarea**: fiecare partidă pe ture are o constrângere în plus, aceeași pentru toți cei cu aceeași sămânță — fără clicuri pe o coloană, număr par de mutări, coloanele clicurilor în palindrom sau niciodată două clicuri la rând pe același rând. Se verifică doar din dovadă (`extras::challenge`) și apare cu ✓ sau ✗ la sfârșit. Nu e garantat că fiecare provocare se poate îndeplini.
- **Partida locului** (📍): sămânța se calculează pe telefon din celula geografică (latitudine și longitudine × 200, rotunjite) și din zi, deci cei aflați azi în aceeași zonă de aproximativ 500 m primesc aceeași partidă. Locația nu e trimisă nicăieri. Browserele dau locația doar paginilor servite prin HTTPS sau de pe `localhost`.
- **Interfața**: bara ține doar ce se folosește în timpul unei partide (joc nou, indiciu, anulare, 2D/3D); restul funcțiilor stau în meniul ☰, fiecare cu nume, în limba paginii.
- **Sămânța din cuvinte** (câmpul din meniu): orice text devine o sămânță (FNV-1a pe 32 de biți peste textul trecut în litere mici, cu spațiile strânse), deci același nume sau vers dă mereu aceeași partidă. Diacriticele contează.
- **Duelul echitabil** (⚖): dintre zece partide ale zilei, fiecare telefon o alege pe cea cu gradul cel mai aproape de nivelul jucătorului lui. Are sens doar la jocurile ale căror grade diferă de la o sămânță la alta (Bile pe coloane, Turnuri pe traseu, Reversi, Paznicul stelar, Jocul inventat, Diferențe în fractal); la celelalte pagina spune că toate partidele au același grad.
- **Mozaicul evenimentului** (🖼, în Turneul din sală): portretele fractale ale dovezilor primite, cu numele jucătorilor, într-un singur afiș care se poate salva ca PNG.
- **Limită cunoscută a gradului**: la opt jocuri (între care Stinge luminile, Arheologul, Perechi de piese și tablourile) gradul măsurat este 1 pentru orice sămânță, iar șase jocuri nu au grad deloc. Gradul desparte semințele doar la aproximativ o treime din catalog.
- **Foaia tipărită** (🖨): tabla de la începutul partidei, în negru pe alb, cu un cod QR care deschide aceeași sămânță pe telefon. La tipar se vede doar foaia. Gândită pentru Sudoku și tablourile din cifre; merge la orice joc, dar la multe nu are sens pe hârtie.
- **Cartea de deschideri** (📖): din partidele tale terminate fără indicii, primele una și două mutări, de câte ori le-ai jucat și cât de des ai câștigat după ele. Se ține în browser, pe fiecare joc.
- **Seiful** (🔐): după ce câștigi o partidă de Sudoku sau de Intrusul din fractal, poți încuia un mesaj cu ea. Cheia AES-GCM se scoate cu SHA-256 din soluția unică a partidei (`Game::secret`), deci linkul sau codul QR se deschide doar pentru cine câștigă aceeași partidă. Soluția se poate afla și cu indicii, deci seiful e o joacă, nu o protecție. Cere un browser care oferă `crypto.subtle` pe pagina respectivă.
- **Crescătoria de automate** (🧬, în Arenă): patru urmași ai programului din casetă, fiecare cu una până la trei mutații (o regulă schimbată, adăugată, scoasă sau mutată) și cu rezultatul lui pe partida zilei; apeși pe cel pe care îl păstrezi (`arena::mutate`, `arena::litter`). Limită: regula `hint` este un oracol, așa că selecția ajunge repede la ea; evoluția ar fi interesantă abia cu un limbaj fără indiciu.
- **Arhitectul**: când tabla ta e o capcană reușită, apare „Joacă nivelul construit”, care o deschide ca Tabla construită; codul ei e o sămânță obișnuită, deci se trimite prin link sau cod QR. Limită: capcanele sunt dese pe 5×5 — în verificare, recolorări la întâmplare au dat una din nouă clicuri — deci provocarea e mai ușoară decât sună.
- **Lanț de jocuri** (⛓): alegi două sau trei jocuri pe ture dintr-o listă de opt și le joci la rând. Fiecare etapă are un buget de mutări — de o dată și jumătate câte face cine urmează indiciile —, iar ce economisești într-o etapă se adaugă la următoarea; fără buget, lanțul e pierdut. Compoziția stă în sămânță (`catalog::chain`), deci un lanț se trimite ca orice partidă. Resursa comună e doar numărul de mutări: jocurile nu își trimit încă piese sau aur unul altuia.
- **Povestea partidei** (📜, după sfârșit): o povestire scurtă făcută din partidă — mutările bune, cele proaste și sfârșitul aleg frazele, celula apăsată alege locul și obiectul; aceeași dovadă dă aceeași poveste. **Gramatica din pagină este o mostră**, în română și engleză (celelalte limbi cad pe engleză). Ca să pui frazele tale, înlocuiește listele din constanta `STORY` din `web/index.html`: `open`, `calm`, `good`, `bad`, `won`, `lost`, plus `loc` și `obj` pentru locuri și obiecte; `{loc}` și `{obj}` sunt locurile de umplut.
- **Ștafeta** (🏃): o partidă jucată de mai mulți. După trei mutări tabla se blochează și apare un cod QR (`#r=dovadă`); următorul jucător îl scanează și continuă aceeași partidă pe telefonul lui. O partidă foarte lungă nu mai încape într-un cod.
- **Tăcerea** (🤫): cooperare fără vorbe, la orice joc pe ture. Fiecare dintre cei doi vede doar jumătatea lui de tablă (rolul 3 coloanele din stânga, rolul 4 pe cele din dreapta; coloana din mijloc, dacă există, o văd amândoi), nu poate apăsa în cealaltă jumătate și nu primește indicii. Mută pe rând câte o dată în aceeași dovadă, trecută prin cod QR sau link (`#r=dovadă&r=3|4`); singurul mod de a-i spune ceva partenerului este mutarea. Mascarea se face în Rust (`role_text`, `in_half`), deci pagina nu poate afișa ce nu i s-a dat.
- **Dovezi prin sunet** (🔊 / 🎙, în turneul din sală): `web/modem.js` cântă linkul dovezii ca tonuri, fără cameră. Modemul are 16 tonuri (1.200–3.450 Hz, câte 4 biți pe simbol, 50 ms pe simbol), un preambul, un antet cu lungimea, blocuri Reed–Solomon peste GF(256) (16 octeți de paritate la cel mult 60 de octeți de date, deci până la 8 octeți stricați pe bloc), octeții blocurilor trimiși întrețesut ca o rafală de zgomot să se împartă între blocuri, și un CRC-16 la sfârșit. Ecranul gazdă ascultă cu microfonul printr-un `AudioWorklet` (în afara firului principal, ca pagina ocupată să nu piardă fragmente) și caută preambulul cu filtre Goertzel; apoi trece textul prin aceeași verificare ca un cod QR (`hallTake`). O dovadă ia cam 15–40 de secunde. `node tools/modem-test.mjs` o probează fără microfon: zgomot alb, ecou, derivă de 0,2 %, volum mic, pocnete, rafale, ascultare pe bucăți. Nu a fost încercat cu difuzoare și microfoane reale.
- **Conjectura zilei** (∄): în fiecare zi, o afirmație de felul „orice partidă la jocul X se câștigă în cel mult N mutări”; fiecare apăsare caută 150 de semințe în plus și, dacă găsește un contraexemplu, îl deschide. `--conjecture` din terminal și `pa_conjecture` din WASM fac aceeași căutare.
- **Clasamentul prin dovezi** (`records/`): fiecare record e un fișier `records/<joc>/<sămânță>/<nume>.proof`; `cargo run -p polyarcade -- --board records` rejoacă toate dovezile, respinge căile cu `..`, căile absolute și legăturile simbolice și afișează cel mai bun record pe joc și sămânță. Fluxul `records` din GitHub face asta la fiecare propunere.
- **Ceasul binar** (🕰, jocul al 30-lea): o grilă 4×4 cu cifrele orei în binar; sămânța e minutul zilei. În acvariu, un joc terminat rămâne pe ecran până se schimbă minutul.
- **Fosila** (🦴): cele trei celule pe care le apeși cel mai des la un joc, adunate din partidele tale terminate, sunt marcate pe tablă; provocarea e să câștigi fără ele, verificată din lista de mutări. Are sens la jocurile cu tablă fixă; nu schimbă regulile jocului, doar adaugă o condiție.
- **Vederea stereoscopică** (👓): scena 3D redată de două ori, alăturat (stânga | dreapta), din doi ochi depărtați pe orizontală, pentru ochelari sau un suport de telefon. Un clic în oricare jumătate țintește aceeași scenă. Fără corecție de lentile și fără urmărirea capului.
- **Harta** (🗺) este mulțimea Mandelbrot: fiecare punct atins devine sămânța partidei (`fractal::map_seed`), iar în Diferențe în fractal este chiar constanta Julia a scenei. Punctele jucate rămân pe hartă, colorate după rezultat.

**Calibrarea dificultății.** `continents::pick` caută până la 16 semințe vecine pentru punctul de pe hartă. Dacă gradele lor variază, o alege pe cea mai apropiată de țintă; la jocurile care nu se pot pierde (gradul lor e mereu 1) ordonează semințele după lungimea soluției automate. `cargo run --release -p polyarcade-catalog --example calibrare` arată ce grade dă fiecare joc: unele nu ating niciodată gradele 2 sau 9. De aceea sămânța poartă și un nivel 0–15 (biții 56–59, `polyarcade_core::level::{of, with, base}`; nivelul 0 = jocul de până acum, deci dovezile vechi rămân valabile). Un motor îl citește în `new(seed)`; harta îl aplică jocurilor din `continents::LEVELLED`. Deocamdată doar șarpele îl folosește (pietre și pas mai scurt); restul motoarelor rămân de făcut, unul câte unul.

## Indicii

Butonul 💡 arată o celulă pe care merită făcut clic. Șaisprezece jocuri dau indicii; în cele trei în timp real indiciul e un pilot (urmat la fiecare pas, termină toate cele 20 de trasee încercate din Drumul fractal). Dintre ele, treisprezece dau indicii (`Game::hint`); la șapte dintre ele un test verifică faptul că, urmate de la început până la capăt, indiciile câștigă partida. Indiciile nu intră în dovadă, fiindcă nu schimbă partida.

## Traduceri

Niciun motor nu conține text. Linia de informații a unui joc este un șablon cu chei, de exemplu `{score}: 120  ·  {h_gems}`, pe care platforma îl redă cu `polyarcade_core::i18n::render`. Toate textele stau într-un singur tabel, `crates/core/src/i18n.rs`, iar numele jocurilor în `crates/catalog`. Un test joacă la întâmplare toate jocurile și verifică, în fiecare stare întâlnită, că linia se traduce complet în toate cele opt limbi. O limbă nouă înseamnă o coloană în plus în cele două tabele.

## Versiuni noi

Nimic nu caută singur o versiune nouă. Butonul „Caută versiune nouă” din subsolul paginii citește `https://polyarcade.chiuta.ro/app.json` (scris de `tools/build-site.mjs`), compară versiunile (semver) și arată rezultatul, fără să reîncarce pagina. În terminal, `polyarcade check-update` citește lansările (sau, fără lansări, etichetele) de pe `api.github.com` prin `curl`. În ambele cazuri serverul contactat vede adresa IP.

## Fractali

`polyarcade_core::fractal` generează conținut fără nicio imagine desenată de mână: mulțimi Julia pentru scene și tablouri, triunghiul și covorul lui Sierpinski pentru tablouri, deplasarea punctului de mijloc pentru trasee. Se folosesc doar adunări și înmulțiri, deci rezultatul e identic pe desktop și în WebAssembly.

## Rulare

```sh
cargo test --workspace                 # toate testele
cargo run -p polyarcade                # lansatorul de terminal
cargo run -p polyarcade -- sudoku --seed 42 --lang ro
cargo run -p polyarcade -- --list
cargo run -p polyarcade -- check-update --lang ro   # doar la cerere: există o versiune nouă?

rustup target add wasm32-unknown-unknown
bash tools/build-web.sh                # dist/index.html, pagină unică, offline
node tools/smoke-web.mjs               # probă a modulului web
node tools/modem-test.mjs              # modemul sonor, fără microfon
node tools/fuzz-web.mjs                # fiecare export pa_* cu text ostil
cargo test --release -p polyarcade-catalog --test fuzz --test fuzz_proof   # intrări ostile pe jocuri și dovezi
```

Aceeași sămânță dă aceeași partidă pe toate platformele.

## Verificări ostile

Teste care încearcă să strice, nu să confirme: `crates/catalog/tests/fuzz.rs` (clicuri extreme, taste ciudate și semințe limită pe toate jocurile, cu vederea verificată la fiecare pas), `fuzz_proof.rs` (text ostil ca dovadă, dovezi reluate identic, clasament cu înregistrări falsificate), `tools/fuzz-web.mjs` (toate exporturile WebAssembly) și `tools/modem-test.mjs`. Rulate și în modul debug, au prins depășiri aritmetice la clicuri uriașe în trei motoare. Pagina are și o politică de securitate a conținutului (CSP) și nu folosește `innerHTML`.

## Structură

```
crates/core           contractul Game, generatorul determinist, vederea pe grilă, texte
crates/engine-*       câte un motor pe familie, fără dependențe între ele
crates/catalog        lista jocurilor și fabrica de partide
crates/app-term       lansatorul de terminal (binarul `polyarcade`)
crates/app-web        modulul WebAssembly, fără wasm-bindgen
web/index.html        interfața de browser
catalog/              inventarul T0: titluri de referință, clasificate pe familii
tools/                construcția web, proba web, generatorul de inventar
```

Un joc nou implementează `polyarcade_core::Game` (vedere, clic, tastă, stare, opțional `tick` pentru timp real) și primește o intrare în `crates/catalog`. Nu există dependențe externe.

## Licență

Apache-2.0.
