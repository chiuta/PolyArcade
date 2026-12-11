# Recorduri

Fiecare record este un fișier `records/<joc>/<sămânță>/<nume>.proof` cu o singură dovadă (`PA1~…`, din meniul jocului, „Partajează").

**Cum bați un record:** joci aceeași sămânță (`?joc=<joc>&seed=<sămânță>` sau sămânța zilei), câștigi cu mai puține intrări decât cel mai bun record, copiezi dovada într-un fișier nou cu numele tău și deschizi un pull request.

**Cine hotărăște:** programul. Verificarea rejoacă fiecare dovadă de la zero și respinge fișierul dacă calea nu se potrivește cu dovada sau dacă partida nu se termină cu victorie. Nu contează cine a trimis-o.

Doar fișierele `*.proof` contează; restul (cum e acest README) sunt ignorate.

Local: `cargo run -p polyarcade -- --board records` tipărește clasamentul. `--record <joc> <sămânță>` tipărește dovada jucătorului automat, ca punct de plecare de bătut.

Numărul de intrări numără și pașii de timp, deci la jocurile cu ceas un record rapid înseamnă și mai puțin timp. Dovezile din acest director sunt ale jucătorului automat, nu ale unor oameni.
