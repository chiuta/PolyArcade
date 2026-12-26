# PolyArcade

[Română](README.ro.md) · [English](README.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Une salle de jeux dans un seul fichier.** Gratuit · Hors ligne · Sans compte.

Version: 0.35.0 · Dernière mise à jour: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 jeux originaux, écrits de zéro en Rust, jouables dans le navigateur en 2D et 3D. Chaque partie laisse une preuve que chacun peut rejouer et vérifier — sans serveur, sans publicité, sans pistage.

Une nouvelle version n'est cherchée qu'à votre demande : le bouton « Rechercher une nouvelle version » du jeu (contacte polyarcade.chiuta.ro) ou polyarcade check-update dans le terminal (contacte api.github.com) ; le serveur contacté voit votre adresse IP.

**▶ Jouer dans le navigateur: <https://polyarcade.chiuta.ro/fr/>**

## Ce qu'il a de différent

- **Des preuves, pas des scores.** Une partie se résume à une courte chaîne : le jeu, la graine et les coups. Celui qui la reçoit la rejoue et voit exactement le même résultat. Un classement ainsi fait ne peut pas être triché et n'exige aucun compte.
- **Ensemble, sans internet.** Tournoi en salle, coopération à deux téléphones, relais, duel par lettres : tout passe par des codes QR et des liens. Un grand écran montre la partie, les téléphones la jouent, l'hôte vérifie chaque preuve.
- **Une analyse comme aux échecs.** Après la partie, vous voyez le coup où vous avez perdu, tous les coups annotés et des exercices tirés de vos propres erreurs, qui reviennent après quelques jours. Les joueurs automatiques qui font cela mesurent aussi la difficulté.
- **Les fractales sont le contenu.** La carte des niveaux est l'ensemble de Mandelbrot : chaque point est une partie, et les lieux qui portent un nom en mathématiques cachent des reliques. Scènes, routes et portrait de chaque partie sortent des mêmes formules, pas d'images dessinées.
- **Même sans écran.** Les jeux au tour par tour se jouent au son et au toucher : la grille est lue à voix haute, chaque case a son ton et sa vibration, et chaque partie devient un court morceau à écouter et à garder.
- **Écrivez votre propre joueur.** Dans l'Arène, vous ne jouez pas : vous écrivez quelques règles pour un automate, puis vous l'élevez par mutations. Dans l'Architecte, vous construisez des niveaux que l'automate perd. C'est de la programmation, présentée comme un jeu.
- **Ensemble, même sans paroles.** Deux joueurs peuvent partager un plateau sans se parler : chacun ne voit que sa moitié et ne peut rien dire que par ses coups (le Silence). La preuve d’une partie passe d’un téléphone à l’autre par code QR, lien ou même par le son, et l’écran d’une salle la vérifie de la même façon.

## Les jeux

Différences fractales · L'intrus du fractal · L'Architecte · La grille construite · Le jeu inventé · Échange de gemmes · L'équipe de la route · Sept colonnes · Paires de tuiles · Bulles en colonnes · Tableau fractal · Tableau en chiffres · Le serpent · La route fractale · Le gardien stellaire · Tours sur le chemin · Reversi · Reversi à deux · Chasse aux mots · Devinez le mot · Puissances de deux · Sudoku · Chaîne de jeux · Le Restaurateur · L'Archéologue · Horloge binaire · Éteignez les lumières · Tirs au but · Le jardin · Le marathon

## Pour commencer

1. Ouvrez la page de jeu. Rien ne s'installe, rien n'est demandé.
2. Choisissez un jeu et une graine, ou appuyez sur « Graine du jour » pour recevoir la partie que tout le monde a aujourd'hui.
3. Enregistrez la page de jeu sur votre téléphone ou une clé USB : elle marche sans internet, aussi longtemps que vous voulez.

## Compilation

Rust, sans aucune dépendance externe ; le pont vers le navigateur et le moteur 3D sont écrits à la main. Licence Apache-2.0.

```sh
cargo test --workspace                      # documentation: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room et honnêteté

PolyArcade est parti des genres d'un catalogue de jeux grand public, mais n'en contient rien : ni titre, ni histoire, ni niveau, ni image, ni ligne de code. Les jeux de référence n'ont été ni téléchargés, ni exécutés, ni désassemblés. Chaque règle est réécrite et couverte par des tests.

Ce qu'il n'est pas encore : il n'a pas encore été vérifié sur de vrais téléphones ; les vues sonore et tactile n'ont pas été essayées avec des personnes aveugles ; les traductions n'ont pas été relues par des locuteurs natifs ; la difficulté mesurée ne distingue les parties que pour une partie des jeux. Les graphismes sont générés, non dessinés.

## Documentation

- [docs/GHID.ro.md](docs/GHID.ro.md) — Le guide technique complet (en roumain) : chaque jeu et chaque fonction, avec ses limites
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — La règle clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historique des versions

## Licence

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Projet personnel indépendant · Fără Frontiere · trade-free

Questions et corrections: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
