# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · **Português** · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Um salão de jogos num único ficheiro.** Grátis · Offline · Sem conta.

Versão: 0.35.0 · Última atualização: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 jogos originais, escritos de raiz em Rust, jogáveis no navegador em 2D e 3D. Cada partida deixa uma prova que qualquer pessoa pode repetir e verificar — sem servidor, sem anúncios, sem rastreio.

Só se procura uma versão nova a teu pedido: o botão «Procurar nova versão» no jogo (contacta polyarcade.chiuta.ro) ou polyarcade check-update no terminal (contacta api.github.com); o servidor contactado vê o teu endereço IP.

**▶ Jogar no navegador: <https://polyarcade.chiuta.ro/pt/>**

## O que tem de diferente

- **Provas, não pontuações.** Uma partida resume-se a uma cadeia curta: o jogo, a semente e as jogadas. Quem a recebe repete-a e vê exatamente o mesmo resultado. Uma classificação assim não admite batota nem exige conta.
- **Juntos, sem internet.** Torneio numa sala, cooperação em dois telemóveis, estafeta, duelo por cartas: tudo passa por códigos QR e ligações. Um ecrã grande mostra a partida, os telemóveis jogam-na e o anfitrião verifica cada prova.
- **Análise como no xadrez.** Depois da partida vês a jogada em que perdeste, todas as jogadas com os seus sinais e exercícios feitos dos teus próprios erros, que voltam dias depois. Os jogadores automáticos que o fazem são os mesmos que medem a dificuldade.
- **Os fractais são o conteúdo.** O mapa de níveis é o conjunto de Mandelbrot: cada ponto é uma partida e os lugares com nome na matemática escondem relíquias. Cenas, estradas e o retrato de cada partida saem das mesmas fórmulas, não de imagens desenhadas.
- **Também sem ecrã.** Os jogos por turnos podem jogar-se com som e toque: o tabuleiro é lido em voz alta, cada casa tem o seu tom e a sua vibração, e cada partida torna-se uma peça curta para ouvir e guardar.
- **Escreve o teu próprio jogador.** Na Arena não jogas: escreves algumas regras para um autómato e depois crias-o por mutações. No Arquiteto constróis níveis que o autómato perde. É programação, apresentada como jogo.
- **Juntos, até sem palavras.** Dois jogadores podem partilhar um tabuleiro sem falar: cada um vê só a sua metade e só pode dizer algo com as suas jogadas (o Silêncio). A prova de uma partida passa de um telemóvel para outro por código QR, ligação ou até por som, e o ecrã de uma sala verifica-a da mesma maneira.

## Os jogos

Diferenças no fractal · O intruso do fractal · O Arquiteto · O tabuleiro construído · O jogo inventado · Troca de gemas · A equipa da estrada · Sete colunas · Pares de peças · Bolhas em coluna · Quadro fractal · Quadro em números · A serpente · A estrada fractal · O guardião estelar · Torres no caminho · Reversi · Reversi a dois · Caça-palavras · Adivinha a palavra · Potências de dois · Sudoku · Cadeia de jogos · O Restaurador · O Arqueólogo · Relógio binário · Apaga as luzes · Grandes penalidades · A horta · A maratona

## Como começar

1. Abre a página de jogo. Nada se instala e nada é pedido.
2. Escolhe um jogo e uma semente, ou carrega em «Semente do dia» para receberes a partida que hoje todos têm.
3. Guarda a página de jogo no telemóvel ou numa pen: funciona sem internet, pelo tempo que quiseres.

## Compilação

Rust, sem nenhuma dependência externa; a ponte para o navegador e o renderizador 3D são escritos à mão. Licença Apache-2.0.

```sh
cargo test --workspace                      # documentação: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room e honestidade

O PolyArcade partiu dos géneros de um catálogo de jogos casuais, mas não contém nada dele: nenhum título, história, nível, imagem ou linha de código. Os jogos de referência não foram descarregados, executados nem desmontados. Cada regra foi escrita de novo e coberta por testes.

O que ainda não é: ainda não foi verificado em telemóveis reais; as vistas por som e toque não foram experimentadas com utilizadores cegos; as traduções não foram revistas por falantes nativos; a dificuldade medida só distingue as partidas em parte dos jogos. Os gráficos são gerados, não desenhados.

## Documentação

- [docs/GHID.ro.md](docs/GHID.ro.md) — O guia técnico completo (em romeno): cada jogo e função, com os seus limites
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — A regra clean-room
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Histórico de versões

## Licença

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Projeto pessoal independente · Fără Frontiere · trade-free

Perguntas e correções: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
