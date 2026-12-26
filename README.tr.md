# PolyArcade

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Romani čhib](README.rmy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Русский](README.ru.md) · [Српски](README.sr.md) · [Slovenčina](README.sk.md) · [Български](README.bg.md) · [Hrvatski](README.hr.md) · [Ελληνικά](README.el.md) · [ייִדיש](README.yi.md) · [Čeština](README.cs.md) · [Polski](README.pl.md) · [Հայերեն](README.hy.md) · [Русиньскый язык](README.rue.md) · [Shqip](README.sq.md) · [Македонски](README.mk.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

**Tek dosyada bir oyun salonu.** Ücretsiz · Çevrimdışı · Hesapsız.

Sürüm: 0.35.0 · Son güncelleme: 2026-12-26

![PolyArcade](web/site/img/joc-3d.webp)

Rust ile sıfırdan yazılmış, tarayıcıda 2D ve 3D oynanabilen 30 özgün oyun. Her oyun, herkesin yeniden oynayıp doğrulayabileceği bir kanıt bırakır — sunucu yok, reklam yok, izleme yok.

Yeni sürüm yalnızca siz isteyince aranır: oyundaki «Yeni sürüm ara» düğmesi (polyarcade.chiuta.ro ile bağlantı kurar) ya da uçbirimde polyarcade check-update (api.github.com ile bağlantı kurar); sunucu IP adresinizi görür.

**▶ Tarayıcıda oyna: <https://polyarcade.chiuta.ro/tr/>**

## Başkalarında olmayan neleri var

- **Skor değil, kanıt.** Bir oyun kısa bir dizeye indirgenir: oyun, tohum ve hamleler. Onu alan yeniden oynar ve tıpatıp aynı sonucu görür. Bu şekilde kurulan bir sıralamada hile yapılamaz ve hesap gerekmez.
- **İnternetsiz birlikte.** Oda turnuvası, iki telefonlu iş birliği, bayrak yarışı, harflerle düello: her şey QR kodları ve bağlantılarla taşınır. Büyük ekran oyunu gösterir, telefonlar oynar, ev sahibi her kanıtı doğrular.
- **Satranç tarzı analiz.** Bir oyundan sonra kaybettiğiniz hamleyi, her hamlenin notunu ve kendi hatalarınızdan üretilip günler sonra geri gelen alıştırmaları görürsünüz. Bunu yapan otomatik oyuncular, zorluğu ölçenlerle aynıdır.
- **İçerik fraktallardır.** Seviye haritası Mandelbrot kümesidir: her nokta bir oyundur ve matematikte adı olan yerler kalıntılar saklar. Sahneler, yollar ve her oyunun portresi çizilmiş resimlerden değil, aynı formüllerden gelir.
- **Ekran olmadan bile.** Sıra tabanlı oyunlar ses ve dokunmayla oynanabilir: tahta sesli okunur, her hücrenin kendi sesi ve titreşimi vardır ve her oyun dinleyip kaydedebileceğiniz kısa bir parçaya dönüşür.
- **Kendi oyuncunuzu yazın.** Arena'da oynamazsınız: bir otomat için birkaç kural yazar, sonra onu mutasyonlarla geliştirirsiniz. Mimar'da otomatın kaybettiği seviyeler kurarsınız. Bu, oyun olarak sunulan programlamadır.
- **Birlikte, sözsüz bile.** İki oyuncu konuşmadan tek bir tahtayı paylaşabilir: her biri yalnızca kendi yarısını görür ve ancak kendi hamleleriyle bir şey söyleyebilir (Sessizlik). Bir oyunun kanıtı bir telefondan diğerine QR kodu, bağlantı ya da hatta ses yoluyla geçer ve salondaki bir ekran da onu aynı şekilde doğrular.

## Oyunlar

Fraktal Farklar · Fraktal Davetsiz Misafir · Mimar · Kurulan Tahta · Uydurulan Oyun · Mücevher Takası · Yol Ekibi · Yedi Sütun · Taş Çiftleri · Sütun Balonları · Fraktal Resim · Sayılarla Resim · Yılan · Fraktal Yol · Yıldız Bekçisi · Patikadaki Kuleler · Reversi · İki Kişilik Reversi · Sözcük Avı · Sözcüğü Tahmin Et · İkinin Kuvvetleri · Sudoku · Oyun zinciri · Restoratör · Arkeolog · İkili Saat · Işıklar Sönsün · Penaltı Atışları · Bahçe · Maraton

## Nasıl başlanır

1. Oyun sayfasını açın. Hiçbir şey kurulmaz ve hiçbir şey istenmez.
2. Bir oyun ve bir tohum seçin veya bugün herkesin oynadığı oyunu almak için "Günün tohumu"na basın.
3. Oyun sayfasını telefonunuza veya bir USB belleğe kaydedin: istediğiniz kadar internetsiz çalışır.

## Derleme

Rust, harici bağımlılık olmadan; tarayıcı köprüsü ve 3D oluşturucu elle yazılmıştır. Apache-2.0 lisansı.

```sh
cargo test --workspace                      # belgeler: docs/
cargo run -p polyarcade -- --list      # terminal
cargo run -p polyarcade -- check-update
bash tools/build-web.sh                     # dist/index.html
node tools/build-site.mjs                   # site/ + README.*.md
```

## Temiz oda ve dürüstlük

PolyArcade bir hafif oyunlar kataloğunun türlerinden yola çıktı ama ondan hiçbir şey içermez: ne başlık, ne hikâye, ne seviye, ne resim, ne de tek satır kod. Referans oyunlar hiçbir zaman indirilmedi, çalıştırılmadı veya sökülmedi. Her kural yeniden yazıldı ve testlerle kapsandı.

Henüz olmadığı şeyler: gerçek telefonlarda henüz doğrulanmadı; ses ve dokunma görünümleri görme engelli kullanıcılarla denenmedi; çeviriler anadili konuşanlarca gözden geçirilmedi; ölçülen zorluk, kataloğun yalnızca bir bölümünde oyunları birbirinden ayırır. Grafikler çizilmedi, üretildi.

## Belgeler

- [docs/GHID.ro.md](docs/GHID.ro.md) — Tam teknik kılavuz (Romence): her oyun ve özellik, sınırlarıyla
- [docs/CLEAN-ROOM.md](docs/CLEAN-ROOM.md) — Temiz oda kuralı
- [docs/PUBLICARE.md](docs/PUBLICARE.md) — GitHub Pages, polyarcade.chiuta.ro
- [CHANGELOG.md](CHANGELOG.md) — Sürüm geçmişi

## Lisans

Apache-2.0 · © 2026 Alexandru-Ionuț Chiuță (Alexio) · Bağımsız kişisel bir proje · Fără Frontiere · trade-free

Sorular ve düzeltmeler: alexio@trom.tf · [chiuta.ro](https://chiuta.ro) · [Buy Me a Coffee](https://buymeacoffee.com/echo.of.the.strings)
