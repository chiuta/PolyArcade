# Istoricul versiunilor / Changelog

Toate versiunile de până acum, în ordine inversă. Fiecare a fost livrată cu testele trecând.

## 0.35.0

- Verificare manuală de versiune, numai la cererea ta: butonul „Caută versiune nouă” din subsolul jocului web citește `app.json` de pe polyarcade.chiuta.ro (nu reîncarcă pagina), iar `polyarcade check-update [--lang xx]` citește lista versiunilor de pe api.github.com prin `curl`. Nu se verifică nimic la pornire sau în fundal, nu se descarcă și nu se instalează nimic; serverul contactat vede adresa ta IP.
- Opt texte noi în toate cele 27 de limbi și o frază pe pagina de prezentare și în README care spune când se face o cerere în rețea.

## 0.34.0

- Dificultate în sămânță (continuarea ideii 40): biții 56–59 ai semințelor poartă un nivel 0–15 (`polyarcade_core::level`). Nivelul 0 lasă sămânța neschimbată, deci dovezile vechi se reiau identic. Harta continentelor aplică nivelul din gradul țintă; prima felie e șarpele (o piatră la fiecare trei niveluri, pasul mai scurt). Celelalte motoare nu citesc încă nivelul; `continents::LEVELLED` listează jocurile care îl citesc.
- Pagina web citește punctul de hartă și din semințe cu nivel (BigInt, peste limita de 2^53 a lui Number); probă nouă în `smoke-web` pentru trecerea semințelor mari prin WASM.

## 0.33.0

- Dovezi prin sunet (🔊 / 🎙, ideea 34): telefonul cântă dovada ca tonuri (modem MFSK cu 16 tonuri, cod Reed–Solomon și întrețesere), ecranul gazdă o ascultă cu microfonul prin AudioWorklet și o trece prin aceeași verificare ca un cod QR. Probat în Node (zgomot alb 5 dB, ecou, derivă 0,2 %, rafale) și în browser cu un microfon simulat; nu pe difuzoare și microfoane reale.
- Dificultate calibrată (ideea 40): harta continentelor caută până la 16 semințe vecine, iar la jocurile care nu se pierd (gradul lor e mereu 1) alege după lungimea soluției automate. Exemplul `calibrare` arată ce grade dă fiecare joc.
- Audit adversarial: adresa cu `%` rupt sau cu `#r=` ilizibil lăsa pagina goală; clasamentul accepta căi cu `..` și urma legături simbolice; politică de securitate a conținutului (CSP) în pagină; permisiuni minime în fluxurile CI. Teste ostile noi: jocuri, dovezi, exporturile WASM, modem.
- Patru texte noi de interfață și o carte nouă pe pagina de prezentare („Împreună, chiar și fără vorbe”), în toate cele 27 de limbi; README-urile, ghidul tehnic (docs/GHID.ro.md) și ghidul de publicare sunt la zi.

## 0.32.0

- Tăcerea (🤫, ideea 48): cooperare fără vorbe. Fiecare jucător vede doar jumătatea lui de tablă (stânga sau dreapta), nu poate apăsa în cealaltă și nu primește indicii; fac o mutare pe rând în aceeași dovadă, trecută prin cod QR sau link (`#r=…&r=3|4`). Merge la orice joc pe ture. Trei texte noi, în toate cele 27 de limbi.

## 0.31.0 — 2026-12-11

Ceasul care se joacă.

- ideea 50: jocul nou „Ceasul binar" (30 de jocuri): patru coloane de cifre codificate binar (HH:MM), sămânța este minutul zilei; butonul 🕰 din meniu îl pornește ca ceas de perete: automatul îl joacă, tabla ajunge să arate ora, iar la schimbarea minutului pornește altul; textul cu ora e ascuns, ca să înveți să citești punctele
- testat pe toate cele 1440 de minute ale zilei (indiciul rezolvă fiecare tablă, ora din informații coincide)
- nume și text de buton traduse în toate cele 27 de limbi (cu IA, nerevizuite de nativi)

## 0.30.0 — 2026-12-11

Clasamentul din depozit, Conjectura zilei și toate limbile.

- ideea 32, Clasament prin pull request: fișiere `records/<joc>/<sămânță>/<nume>.proof`; `polyarcade --board records` rejoacă fiecare dovadă și respinge falsurile (cale care nu se potrivește cu dovada, partidă necâștigată); un flux CI (`records.yml`) rulează verificarea la fiecare pull request și scrie clasamentul în rezumat; `--record <joc> <sămânță>` tipărește dovada jucătorului automat
- ideea 37, Conjectura zilei: în fiecare zi, „pe orice sămânță, jucătorul automat câștigă în cel mult N intrări" pentru un joc din 13; N e maximul pe primele 40 de semințe; butonul ∄ din meniu caută mai departe (150 de semințe la fiecare apăsare) și, dacă găsește un contraexemplu, îl încarcă; „niciun contraexemplu" nu dovedește afirmația; `--conjecture [zi]` în terminal
- limbile: încă 13 limbi complete (24 din 27 ale portofoliului); toate sunt traduceri făcute cu IA, nerevizuite de vorbitori nativi; yi și la urmează
- 110 teste Rust, testul modulului web

## 0.29.0 — 2026-12-11

Limbi suplimentare.

- traducerile stau în `i18n/<limbă>.tsv` (aplicație, nume de jocuri, pagină de prezentare, README) și se importă cu `tools/i18n.py`, care verifică locurile de umplut, cifrele și semnele
- trei limbi noi, complete: Polski, Українська, Русский (11 din cele 27 ale portofoliului chiuta.ro: cele opt de bază și limbile minorităților naționale, plus esperanto și latină); aplicația, site-ul și README-urile arată doar limbile complete
- o cheie netradusă cade pe engleză

## 0.28.0 — 2026-12-11

Pregătire pentru publicare.

- pagină de prezentare în 8 limbi (`tools/build-site.mjs`), cu demonstrație vie și capturi din aplicație
- README în 8 limbi, ghid tehnic mutat în `docs/GHID.ro.md`, `docs/CLEAN-ROOM.md`, `docs/PUBLICARE.md`
- flux GitHub Pages; parametrii `?joc=`, `?samanta=` și `?vitrina=1` în pagina de joc

## 0.27.0 — 2026-12-11

Ștafeta, fosila, vederea stereoscopică.

- ștafetă: trei mutări, apoi cod QR cu dovada pentru următorul jucător (#r=)
- fosila: celulele cele mai apăsate devin o condiție de ocolit, verificată din dovadă
- render stereo alăturat, cu țintire din ochiul jumătății apăsate

## 0.26.0 — 2026-12-11

Lanț de jocuri și povestea partidei.

- catalog::chain: două-trei jocuri la rând, cu buget de mutări dus de la o etapă la alta; compoziția în sămânță
- povestea din dovadă: gramatică-mostră (ro, en) din care fiecare partidă încheiată scoate o povestire
- pagina: compunerea lanțului în meniu, butonul 📜 după sfârșit

## 0.25.0 — 2026-12-11

Arhitectul, Tabla construită, Crescătoria de automate.

- engine-grid::build: editor de niveluri verificat (lacomul pierde, soluția există), nivel jucabil din cod
- arena: print, mutate, litter; pa_breed și panoul de generații
- pagina: butonul de joc al nivelului construit

## 0.24.0 — 2026-12-11

Foaia tipărită, cartea de deschideri, seiful.

- foaie de tipărit cu cod QR pentru aceeași sămânță; la tipar se vede doar foaia
- cartea de deschideri din partidele proprii, ținută în browser
- Game::secret și pa_secret: mesaj cifrat cu cheia scoasă din soluția unică a unei partide câștigate

## 0.23.0 — 2026-12-11

Meniu cu nume, sămânța din cuvinte, duel echitabil, mozaic.

- bara ține doar joc nou, indiciu, anulare și 2D/3D; restul funcțiilor stau în meniul ☰, cu etichete
- sămânța din cuvinte (FNV-1a pe text), duelul echitabil (pa_grade_of), mozaicul evenimentului în sală
- README: limita cunoscută a gradului măsurat

## 0.22.0 — 2026-12-11

Provocări, partida locului, Restauratorul.

- catalog::extras: constrângeri verificate din dovadă, sămânța locului, jocul Restauratorul
- pa_challenge, pa_place; pagina: linia provocării și butonul 📍
- semințele întoarse de modul sunt citite fără semn (o sămânță a zilei putea ieși negativă)

## 0.21.0 — 2026-12-11

Jocul inventat și Continentele.

- engine-grid::invent: reguli alese din piese și cernute cu un automat lacom și șase la întâmplare
- catalog::continents și pa_continent: lumea după locul de pe hartă, gradul țintă după apropierea de frontieră
- pagina: bifa Continente pe hartă, explicația „De ce merge” a jocului inventat

## 0.20.0 — 2026-12-11

Cooperare pe două telefoane și Arena automatelor.

- Game::split, pa_role: vederi pe roluri (ghid / pilot) pentru tablourile din cifre și Arheologul; cod QR pentru partener
- catalog::arena: limbaj de reguli pentru automate, rulare deterministă, dovadă verificabilă; pa_arena
- pagina: panourile 🤝 și 🤖, clasament local al programelor

## 0.19.0 — 2026-12-11

Antrenament țintit, duet, atingere și vibrații.

- pa_cut și exerciții din punctele de cotitură, cu repetiție spațiată ținută în browser
- duet: două dovezi ale aceleiași partide, mutarea despărțirii, două voci, reluare de acolo
- vederea prin atingere în 2D: vibrație și ton pe fel de celulă, dublă atingere pentru apăsare
- o singură cale de apăsare (press) pentru 2D, 3D și atingere

## 0.18.0 — 2026-12-11

Relicve, Compozitorul, Turneul din sală.

- fractal::RELICS și pa_relics: șase locuri cu nume pe hartă, cu texte verificate prin test
- pa_harmony: acord după cât de plină e tabla, consonanță după indiciu; folosit live, în partitură și în WAV
- turneu local prin coduri QR: codificator scris de mână (versiunile 1–40, nivel L), pa_verify, linkuri #s= și &n=
- tools/qr-check.mjs și qr-reference.py: comparație cu o bibliotecă de referință

## 0.17.0 — 2026-12-11

Arheologul și „De ce merge”.

- engine-logic: Arheologul, jocul de alunecare jucat invers (patru mutări de reconstituit, indiciu prin căutare completă)
- Game::why și pa_why: explicația matematică a jocului, cu celule marcate pe tabla curentă, în opt limbi
- pagina: butonul ❓, marcaje în 2D și 3D, recalculate după fiecare mutare

## 0.16.0 — 2026-12-11

Partida adnotată, șansa ta, Intrusul din fractal.

- analysis::annotate și pa_annotate: mutări cu semn și șansă înainte/după; clic pe o mutare reia partida de acolo
- „Șansa ta”: nivel pe joc ținut în browser, corectat după partidele jucate fără ajutor
- engine-scenes: Intrusul din fractal (Sierpinski, covor, Thue–Morse, Cantor)
- sesiunea web nu mai înregistrează intrări după sfârșitul partidei

## 0.15.0 — 2026-12-11

Gradul partidei, punctul de cotitură, harta Mandelbrot.

- catalog::analysis: jucător automat cu greșeli; grad 1–10 pe sămânță; punctul de
- core::fractal: imaginea mulțimii Mandelbrot și semințe care poartă un punct al planului
- scene: semințele de pe hartă își folosesc propria mulțime Julia
- web: grad lângă linia de informații, panou de cotitură, hartă cu puncte vizitate;

## 0.14.0 — 2026-12-11

Vederea sonoră și acvariul.

- web: mod audio cu cursor din tastatură, descrieri aria-live și rostite, tonuri cu
- web: acvariu în care jocurile se joacă singure după indicii, cu cameră care se rotește
- indicii-pilot în Drumul fractal, Paznicul stelar și Șarpele

## 0.13.0 — 2026-12-11

Portretul fractal și partitura partidei.

- core::fractal::portrait: imagine Julia determinată de octeții dovezii
- web: panou de final cu portret, galerie de portrete care reîncarcă partidele,

## 0.12.0 — 2026-12-11

Indicii, duel prin corespondență, maraton.

- core: Game::hint și starea neutră de final Status::Over
- indicii în 13 jocuri; la șapte, un test arată că urmate până la capăt câștigă
- Reversi în doi: doi oameni mută pe rând prin aceeași dovadă, trimisă ca link
- Maratonul: cinci etape alese de sămânță, o singură dovadă, trei din cinci pentru victorie
- web: buton de indiciu cu marcaj în 2D și 3D, ceas care se adaptează la etapă

## 0.11.0 — 2026-12-11

Dovezi de partidă, anulare, reluare, sămânța zilei, fantomă.

- core::replay: înregistrarea intrărilor și forma lor text, compactă
- catalog: Proof (joc, sămânță, limbă, intrări) cu rejucare, daily_seed
- web: link de dovadă verificat prin rejucare, anulare, reluarea partidei întrerupte,
- terminal: --verify
- probă web extinsă: dovadă, anulare, sămânța zilei, fantomă

## 0.10.0 — 2026-12-09

Texte scoase din motoare și traduse în opt limbi.

- core::i18n: un singur tabel de texte și redarea șabloanelor cu chei
- toate cele 20 de jocuri își dau linia de informații ca șablon, fără text propriu
- nume de jocuri, interfață și mesaje în ro, en, fr, it, es, pt, de, hu
- test care joacă la întâmplare și verifică traducerea completă a fiecărei stări
- terminal: --list ține cont de --lang indiferent de ordinea argumentelor

## 0.9.0 — 2026-12-09

Forme, animații și relief fractal în vederea 3D.

- elipsoizi exacți pe fragment (bile, lămpi, bolovani, discuri de Reversi), cu adâncime
- obiectele noi apar cu salt, cele scoase se sparg în scântei (jocurile pe ture)
- Diferențe în fractal: mulțimea Julia ca relief în 3D

## 0.8.0 — 2026-12-09

Vedere 3D pentru toate jocurile.

- web: renderer WebGL2 scris de mână (cutii rotunjite instanțiate, umbre moi din hartă
- core: înălțime opțională pe celulă (View::lift), ignorată de vederea 2D
- straturi reale în Perechi de piese, relief fractal în Drumul fractal, turnuri înalte

## 0.7.0 — 2026-12-09

F15 Lovituri de departajare; toate cele 16 familii au un joc.

- engine-sport: poartă cu 5×3 zone, portar cu rază în cruce, colțuri de sus riscante,
- catalog: 20 de jocuri pe 16 motoare

## 0.6.0 — 2026-12-09

Fractali ca sursă de conținut; F1, F9 și un al doilea joc F7.

- core::fractal: mulțimi Julia, triunghiul și covorul lui Sierpinski, deplasarea
- engine-scenes: Diferențe în fractal (două imagini Julia, șase diferențe)
- engine-race: Drumul fractal (traseu cu cotituri la mai multe scări, bolovani)
- engine-picture: Tablou fractal (nonograme din Sierpinski, covor și Julia)
- catalog: 19 jocuri pe 15 motoare

## 0.5.0 — 2026-12-09

F3 Echipa de drum și F16 Grădina.

- engine-crew: gestiunea timpului cu doi muncitori, lemn și hrană, obstacole pe un
- engine-sim: grădină cu două culturi, ofilire și sezon limitat
- catalog: 16 jocuri pe 13 motoare

## 0.4.0 — 2026-12-09

F10 Paznicul stelar și F11 Turnuri pe traseu.

- engine-shooter: shooter vertical pe grilă, tir automat, intruși tot mai deși
- engine-defense: traseu generat din sămânță, turnuri cumpărate cu aur, 8 valuri
- dificultatea ambelor jocuri reglată prin măsurare cu jucători automați
- catalog: 14 jocuri pe 11 motoare

## 0.3.0 — 2026-12-09

F6 Bile pe coloane, F8 Șarpele, F12 Reversi.

- core: pas de timp opțional (tick, tick_ms) pentru jocurile în timp real
- engine-bubbles: tun pe coloane, grupuri de trei, bile orfane care cad, tavan cu rezervă
- engine-arcade: șarpele, cu țintă de lungime 30
- engine-board: Reversi împotriva calculatorului
- catalog: 12 jocuri pe 9 motoare; web și terminal rulează pașii de timp

## 0.2.0 — 2026-12-09

F2 Schimb de pietre și F7 Tablou din cifre.

- engine-grid: potrivire de trei cu căderi în lanț, table fără șiruri inițiale
- engine-picture: nonogramă 8×8, câștig la orice desen care respectă cifrele
- catalog: 9 jocuri; inventarul marchează F2 și F7 ca familii începute

## 0.1.0 — 2026-12-09

Nucleu, patru motoare, lansator de terminal, modul WebAssembly, inventar T0.

- core: contractul Game, generator determinist, vedere pe grilă
- F4 Șapte coloane, F5 Perechi de piese, F13 Vânătoare de cuvinte și Ghicește cuvântul,
- app-term și app-web (fără dependențe externe), pagină unică offline
- catalog/: 1135 de titluri de referință clasificate pe familii de motor
