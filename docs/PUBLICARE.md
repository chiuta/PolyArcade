# Publicare

Depozitul este pregătit pentru GitHub (`chiuta/PolyArcade`) și pentru GitHub Pages pe un subdomeniu al chiuta.ro.

## Ce se publică

| Ce | Unde | Cum se construiește |
| --- | --- | --- |
| Codul | `chiuta/PolyArcade`, ramura `main` | — |
| Pagina de prezentare, în 8 limbi | `/`, `/ro/`, `/en/`, … | `node tools/build-site.mjs` |
| Jocul, un singur fișier | `/play/` | `bash tools/build-web.sh` |
| README în 8 limbi | rădăcina depozitului | același `build-site.mjs`, din aceleași texte |

`site/` și `dist/` nu se țin pe ramura `main`: fluxul `.github/workflows/pages.yml` le construiește la fiecare `push` și pune site-ul pe ramura `gh-pages`, din care servește GitHub Pages.

## Starea publicării (11 decembrie 2026)

- Depozitul `chiuta/PolyArcade` este public, cu ramurile `main` (codul) și `gh-pages` (site-ul construit).
- GitHub Pages este pornit, cu sursa pe ramura `gh-pages`; domeniul propriu vine din fișierul `CNAME`.
- **Rămâne de făcut la furnizorul de DNS al chiuta.ro**: o înregistrare `CNAME` pentru `polyarcade` către `chiuta.github.io`. Până atunci adresa nu răspunde. După ce apare certificatul, bifează **Enforce HTTPS** în Settings → Pages.

Subdomeniul `polyarcade.chiuta.ro` este o presupunere, după modelul celorlalte aplicații. Dacă vrei altul, schimbă constanta `DOMAIN` din `tools/build-site.mjs` și rulează din nou scriptul: se actualizează paginile, fișierul `CNAME` și README-urile.

## La fiecare versiune

1. Schimbă `version` în `Cargo.toml`.
2. `cargo test --workspace && bash tools/build-web.sh && node tools/smoke-web.mjs && node tools/modem-test.mjs && node tools/fuzz-web.mjs`
3. `node tools/build-site.mjs` (reface README-urile cu versiunea și data noi).
4. Dacă s-a schimbat interfața: `python3 tools/site-shots.py` (reface capturile din `web/site/img`).
5. Adaugă versiunea în `CHANGELOG.md`, apoi `git commit` și `git push`.
6. Etichetează și publică: `git tag -a vX.Y.Z -m "…" && git push origin vX.Y.Z`, apoi crează ediția din notele din `CHANGELOG.md` (în `gh api repos/chiuta/PolyArcade/releases`, câmpul `body`).

## De verificat după prima publicare

- Pagina de joc se deschide și offline, salvată pe telefon.
- Locația (Partida locului), criptarea (Seiful) și camera (Turneul din sală) cer HTTPS: merg pe domeniul publicat, nu neapărat din fișierul local.
- Codurile QR conțin adresa de pe care e deschisă pagina; după publicare vor purta domeniul final.
- Cardul de pe chiuta.ro: PolyArcade ar intra la „Rust games”, lângă TurboCursa și PolyTabletop.

## Traduceri

Cele opt limbi de bază au textele în cod (`crates/core/src/i18n.rs`, `tools/build-site.mjs`). Celelalte stau în `i18n/<limbă>.tsv`, câte o linie `cheie <TAB> text`.

1. `python3 tools/i18n.py numbered` afișează toate textele în engleză, numerotate.
2. Traducerea se scrie într-un fișier cu linii `număr|text`, apoi `python3 tools/i18n.py import <limbă> <fișier>`.
3. `python3 tools/i18n.py status` arată câte chei are fiecare limbă. O limbă apare în aplicație, pe site și între README-uri abia când e completă.

Traducerile de până acum sunt făcute automat și nu au fost revăzute de vorbitori nativi.
