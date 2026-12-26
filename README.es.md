# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Un salón de juegos en un solo archivo.** Gratis · Sin conexión · Sin cuenta.

Versión: 0.35.0 · Última actualización: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 juegos originales, escritos desde cero en Rust, jugables en el navegador en 2D y 3D. Cada partida deja una prueba que cualquiera puede repetir y verificar — sin servidor, sin anuncios, sin rastreo.

La versión nueva solo se busca cuando tú lo pides: el botón «Buscar nueva versión» del juego (contacta con polyarcade.chiuta.ro) o polyarcade check-update en el terminal (contacta con api.github.com); el servidor contactado ve tu dirección IP.

**▶ Jugar en el navegador: <https://polyarcade.chiuta.ro/es/>**

## Lo que tiene de distinto

- **Pruebas, no puntuaciones.** Una partida se resume en una cadena corta: el juego, la semilla y los movimientos. Quien la recibe la repite y ve exactamente el mismo resultado. Una clasificación así no admite trampas ni exige cuenta.
- **Juntos, sin internet.** Torneo en una sala, cooperación con dos teléfonos, relevos, duelo por cartas: todo viaja por códigos QR y enlaces. Una pantalla grande muestra la partida, los teléfonos la juegan y el anfitrión verifica cada prueba.
- **Análisis como en ajedrez.** Tras la partida ves el movimiento donde perdiste, todos los movimientos con sus signos y ejercicios hechos con tus propios errores, que vuelven días después. Los jugadores automáticos que lo hacen son los mismos que miden la dificultad.
- **Los fractales son el contenido.** El mapa de niveles es el conjunto de Mandelbrot: cada punto es una partida y los lugares con nombre en matemáticas esconden reliquias. Escenas, caminos y el retrato de cada partida salen de las mismas fórmulas, no de imágenes dibujadas.
- **También sin pantalla.** Los juegos por turnos se pueden jugar con sonido y tacto: el tablero se lee en voz alta, cada casilla tiene su tono y su vibración, y cada partida se convierte en una pieza breve que puedes escuchar y guardar.
- **Escribe tu propio jugador.** En la Arena no juegas: escribes unas reglas para un autómata y luego lo crías con mutaciones. En el Arquitecto construyes niveles que el autómata pierde. Es programación, presentada como juego.
- **Juntos, incluso sin palabras.** Dos jugadores pueden compartir un tablero sin hablar: cada uno ve solo su mitad y solo puede decir algo con sus jugadas (el Silencio). La prueba de una partida pasa de un teléfono a otro por código QR, enlace o incluso por sonido, y la pantalla de una sala la verifica igual.

## Los juegos

Diferencias en el fractal · El intruso del fractal · El Arquitecto · El tablero construido · El juego inventado · Cambio de gemas · La cuadrilla del camino · Siete columnas · Parejas de fichas · Burbujas en columna · Cuadro fractal · Cuadro en cifras · La serpiente · El camino fractal · El guardián estelar · Torres en el camino · Reversi · Reversi para dos · Caza de palabras · Adivina la palabra · Potencias de dos · Sudoku · Cadena de juegos · El Restaurador · El Arqueólogo · Reloj binario · Apaga las luces · Tanda de penaltis · El huerto · El maratón

## Cómo empezar

1. Abre la página de juego. No se instala nada ni se pide nada.
2. Elige un juego y una semilla, o pulsa «Semilla del día» para recibir la partida que hoy tiene todo el mundo.
3. Guarda la página de juego en el teléfono o en una memoria USB: funciona sin internet todo el tiempo que quieras.

## Compilación

Rust, sin ninguna dependencia externa; el puente con el navegador y el renderizador 3D están escritos a mano. Licencia Apache-2.0.

```sh
cargo test --workspace                      # documentación: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room y honestidad

PolyArcade partió de los géneros de un catálogo de juegos casuales, pero no contiene nada de él: ningún título, historia, nivel, imagen ni línea de código. Los juegos de referencia no se descargaron, ejecutaron ni desensamblaron. Cada regla está escrita de nuevo y cubierta por pruebas.

Lo que aún no es: aún no se ha verificado en teléfonos reales; las vistas por sonido y tacto no se han probado con usuarios ciegos; las traducciones no han sido revisadas por hablantes nativos; la dificultad medida solo distingue las partidas en parte de los juegos. Los gráficos son generados, no dibujados.

## Documentación

- [docs/GHID.ro.md](docs/GHID.ro.md) — La guía técnica completa (en rumano): cada juego y función, con sus límites
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — La regla clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Historial de versiones

## Licencia

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Proyecto personal independiente · Fără Frontiere · trade-free

Preguntas y correcciones: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
