# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Bir dosyada bütün bir arkada.** Bedava · İnternetsiz · Hesapsız.

Versiya: 0.35.0 · Soñki yañıruv: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

30 orijinal oyun, Rust tilinde sıfırdan yazılğan, brauzerde 2D ve 3D olaraq oynala. Er oyun er kes qaytadan oynap tekşire bilecek bir isbat qaldıra — serversiz, reklamsız, taqipsiz.

Yañı versiya tek siz istegende qıdırıla: oyundaki «Yañı versiyanı teşker» dögmesi (polyarcade.chiuta.ro ile bağlanır) ya da terminalde polyarcade check-update (api.github.com ile bağlanır); server IP adresiñizni köre.

**▶ Brauzerde oynañız: <https://polyarcade.chiuta.ro/crh/>**

## Başqalarında olmağan nesi bar

- **Esap degil, isbat.** Oyun qısqa bir satırğa sığa: oyun, seed ve yürüşler. Onı alğan kişi qaytadan oynay ve tam aynı neticeni köre. Böyle qurulğan reytingni aldatmaq mümkün degil, hesap da kerekmey.
- **Beraber, internetsiz.** Oda turniri, eki telefonlı ko-op, estafeta, mektüpler ile duel: er şey QR kodları ve bağlantılar vastasınen kete. Büyük ekran oyunnı köstere, telefonlar onı oynay, ev saibi ise er isbatnı tekşire.
- **Şahmattaki kibi taliliy.** Oyundan soñ ğayıp etken yürüşiñizni, işaretinen er yürüşni ve künler keçken soñ qaytqan, öz hatalarıñızdan yapılğan meşqlerni köresiz. Bunı yapqan avtomat oyuncılar qıyınlıqnı ölçegenlerniñ özüdir.
- **Fraktallar — mündericeniñ özü.** Seviyeler haritası Mandelbrot küllesidir: er noqta bir oyundır, riyaziyatta adı olğan yerler ise yadikârlıqlar saqlay. Sahnalar, yollar ve er oyunnıñ portreti çizilgen resimlerden degil, aynı formulalardan kele.
- **Ekransız da.** Nevbetli oyunlar ses ve toqunuv ile oynala bile: tahta sesli oqula, er hücreniñ öz tonı ve titremesi bar, er oyun ise diñlep saqlamaq mümkün olğan qısqa bir eserge çevirile.
- **Öz oyuncıñıznı yazıñız.** Arenada siz oynamaysız: avtomat içün bir qaç qaide yazasız, soñra onı mutatsiyalar ile yetiştiresiz. Mimarda avtomat ğayıp etken seviyeler qurasız. Bu — oyun kibi kösterilgen programmalavdır.
- **Beraber, hatta sözsüz.** Eki oyuncı laf etmeden bir tahtanı paylaşa bile: er biri tek öz yarısını köre ve bir şey tek öz ğamlelerinen ayta bile (Sükût). Oyunnıñ isbatı bir telefondan digerine QR kodu, bağlantı yaki hatta ses ile keçe, zal ekranı ise onı aynı şekilde tekşere.

## Oyunlar

Fraktal Farqlar · Fraktal Yabancı · Mimar · Qurulğan Tahta · Uydurılğan Oyun · Cevher Deñiştirüv · Yol Brigadası · Yedi Sütun · Taş Çiftleri · Sütun Köpükleri · Fraktal Resim · Sayılardan Resim · Yılan · Fraktal Yol · Yıldız Qaravulı · Yoldaki Qulleler · Reversi · Eki Kişilik Reversi · Söz Avı · Sözni Tap · Ekiniñ Dereceleri · Sudoku · Oyunlar zıncırı · Restavrator · Arheolog · Ekilik saat · Çıraqlarnı Söndür · Penaltiler · Bağça · Marafon

## Nasıl başlamalı

1. Oyun sayfasını açıñız. İç bir şey qurulmay ve iç bir şey soralmay.
2. Oyun ve seed saylañız, yaki bugün er keste olğan oyunnı almaq içün "Künniñ seed’i" dögmesine basıñız.
3. Oyun sayfasını telefonıñızğa yaki USB fleşkağa saqlañız: istegeniñiz qadar internetsiz çalışa.

## Quruv

Rust, iç bir tış bağlılıqsız; brauzer köpüri ve 3D renderer qolnen yazılğan. Apache-2.0 litsenziyası.

```sh
cargo test --workspace                      # vesiqalar: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Clean-room ve namuslılıq

PolyArcade bir casual oyunlar katalogınıñ janrlarından başladı, amma ondan iç bir şey taşımay: ne serleva, ne ikâye, ne seviye, ne resim, ne de kod satırı. Örnek oyunlar iç bir vaqıt yüklenmedi, çalıştırılmadı ve dizassembler etilmedi. Er qaide yañıdan yazılğan ve testler ile qaplanğan.

Daa ne degil: kerçek telefonlarda daa tekşerilmedi; ses ve toqunuv körünişleri kör qullanıcılar ile deñelmedi; tercimeler ana tili olğan kişiler tarafından közden keçirilmedi; ölçengen qıyınlıq oyunlarnı katalognıñ tek bir qısmında ayıra. Grafika çizilmegen, generatsiya etilgen.

## Vesiqalar

- [docs/GHID.ro.md](docs/GHID.ro.md) — Tam tehnik qullanma (romence): er oyun ve fonksiya, öz sıñırlarınen
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Clean-room qaidesi
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Versiyalar tarihı

## Litsenziya

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Mustaqil şahsiy layiha · Fără Frontiere · trade-free

Sualler ve tüzetüvler: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
