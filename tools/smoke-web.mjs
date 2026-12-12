// Probă a modulului WebAssembly, fără browser: node tools/smoke-web.mjs
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const bytes = await readFile(new URL("../dist/polyarcade_web.wasm", import.meta.url));
const ex = (await WebAssembly.instantiate(bytes, {})).instance.exports;
const enc = new TextEncoder(), dec = new TextDecoder();
const out = ptr => dec.decode(new Uint8Array(ex.memory.buffer, ptr, ex.pa_len()));
const send = s => { const b = enc.encode(s), p = ex.pa_in(b.length); new Uint8Array(ex.memory.buffer, p, b.length).set(b); };   // întâi alocarea: memoria poate crește

const games = out(ex.pa_catalog()).trim().split("\n").map(l => l.split("\t")[0]);
assert.ok(games.length >= 30);
for (const id of games) {
  send(`${id}\tro`);
  assert.equal(ex.pa_new(42), 1, id);
  const first = out(ex.pa_view());
  const [w, h, status] = first.split("\n")[0].split("\t");
  assert.equal(status, "playing", id);
  assert.equal(first.trimEnd().split("\n").length, 2 + w * h, id);
  send(`${id}\tro`); ex.pa_new(42);
  assert.equal(out(ex.pa_view()), first, `${id}: aceeași sămânță, aceeași partidă`);
  for (let i = 0; i < 200; i++) { ex.pa_click(i % 9, (i * 7) % 11); send("left"); ex.pa_key(); ex.pa_tick(); }
  out(ex.pa_view());
  console.log("ok", id, `${w}x${h}`);
}
send("inexistent\tro");
assert.equal(ex.pa_new(1), 0);
// O partidă câștigată cap-coadă: sudoku nu se poate ghici, dar „stinge luminile” are 2^25 stări;
// aici verificăm doar că o mutare schimbă vederea.
send("stinge-luminile\tro"); ex.pa_new(5);
const before = out(ex.pa_view()); ex.pa_click(2, 2);
assert.notEqual(out(ex.pa_view()), before);
// Dovadă: o partidă înregistrată se reîncarcă în exact aceeași stare, iar anularea scoate o mutare.
send("stinge-luminile\tro"); ex.pa_new(9);
ex.pa_click(1, 1); ex.pa_click(3, 2); ex.pa_click(0, 4);
const proof = out(ex.pa_proof()), state = out(ex.pa_view());
assert.equal(proof, "PA1~stinge-luminile~9~ro~c11c32c04");
send("sudoku\ten"); ex.pa_new(1);
send(proof); assert.equal(ex.pa_load(), 1);
assert.equal(out(ex.pa_view()), state);
assert.equal(ex.pa_undo(), 1);
assert.equal(out(ex.pa_proof()), "PA1~stinge-luminile~9~ro~c11c32");
send("PA1~stinge-luminile~9~ro~c1"); assert.equal(ex.pa_load(), 0);
// Sămânța zilei: aceeași pentru aceeași zi, alta a doua zi.
// Conjectura zilei: aceeași pe toată lumea, fără contraexemplu în eșantion, cu contraexemplu la o limită ruptă.
send("20800\t40\t20"); const cj = out(ex.pa_conjecture()).split("\t"); send("20800\t40\t20"); assert.equal(out(ex.pa_conjecture()), cj.join("\t"));
assert.ok(games.includes(cj[0]) && +cj[1] > 0 && cj[2] === "-1", "conjectura zilei: " + cj);
send("sudoku"); const d1 = ex.pa_daily(20798); send("sudoku"); assert.equal(ex.pa_daily(20798), d1);
send("sudoku"); assert.notEqual(ex.pa_daily(20799), d1);
// Fantomă: o cursă înregistrată rulează alături de una nouă, pas cu pas.
send("drumul-fractal\tro"); ex.pa_new(4);
for (let i = 0; i < 30; i++) { if (i === 5) { send("left"); ex.pa_key(); } ex.pa_tick(); }
const run = out(ex.pa_proof()), carAfter30 = out(ex.pa_view());
send("drumul-fractal\tro"); ex.pa_new(4);
assert.equal(out(ex.pa_ghost_view()), "");
send(run); assert.equal(ex.pa_ghost(), 1);
for (let i = 0; i < 30; i++) ex.pa_tick();
assert.equal(out(ex.pa_ghost_view()), carAfter30, "fantoma ajunge exact unde a ajuns cursa înregistrată");
send("drumul-fractal\tro"); ex.pa_new(5); send(run); assert.equal(ex.pa_ghost(), 0, "fantoma altei semințe e refuzată");
// Indicii: urmate până la capăt, sting tabla; nu apar în dovadă.
send("stinge-luminile\tro"); ex.pa_new(12);
let guard = 0;
for (let h = ex.pa_hint(); h; h = ex.pa_hint()) { ex.pa_click(h & 255, (h >> 8) & 255); assert.ok(++guard < 60); }
assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "won");
assert.equal(out(ex.pa_proof()).split("~")[4].length, guard * 3);
// Duel: doi oameni mută pe rând prin aceeași dovadă; finalul e neutru.
send("reversi-duel\tro"); ex.pa_new(1); ex.pa_click(2, 3);
const afterBlack = out(ex.pa_proof()); send(afterBlack); assert.equal(ex.pa_load(), 1);
const h2 = ex.pa_hint(); ex.pa_click(h2 & 255, (h2 >> 8) & 255);
assert.equal(out(ex.pa_proof()).split("~")[4].length, 6);
assert.match(out(ex.pa_view()).split("\n")[1], /● la mutare/);
// Portret: aceeași dovadă, aceiași pixeli; altă dovadă, altă imagine.
const pix = text => { send(text); const at = ex.pa_portrait(32); return Buffer.from(new Uint8Array(ex.memory.buffer, at, 32 * 32 * 4)).toString("hex"); };
assert.equal(ex.pa_len ? pix(afterBlack) : "", pix(afterBlack));
assert.notEqual(pix(afterBlack), pix(afterBlack + "c00"));
assert.equal(pix(afterBlack).length, 32 * 32 * 8);
// Semințe mari (de pe hartă), grad și punct de cotitură.
const mapSeed = 2 ** 40 + 330000 * 2 ** 20 + 550000;
send(`diferente-in-fractal\tro\t${mapSeed}`); assert.equal(ex.pa_new(0), 1);
assert.equal(out(ex.pa_proof()), `PA1~diferente-in-fractal~${mapSeed}~ro~`);
const g1 = ex.pa_grade(); assert.ok(g1 >= 1 && g1 <= 10); assert.equal(ex.pa_grade(), g1);
send("sudoku\tro\t4"); ex.pa_new(0); assert.equal(ex.pa_grade(), 0);
send(`diferente-in-fractal\tro\t${mapSeed}`); ex.pa_new(0);
assert.equal(out(ex.pa_turning()), "", "o partidă în curs nu are punct de cotitură");
const cells = out(ex.pa_view()).trimEnd().split("\n").slice(2), W = 17;
const same = []; for (let i = 0; i < 8 * W && same.length < 3; i++) { const x = i % W, y = Math.floor(i / W); if (x < 8 && cells[i] === cells[y * W + x + 9]) same.push([x, y]); }
same.forEach(([x, y]) => ex.pa_click(x, y));
assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "lost");
const turn = out(ex.pa_turning()).split("\t").map(Number);
assert.equal(turn.length, 6); assert.equal(turn[3], 0); assert.ok(turn[2] >= 50);
const notes = out(ex.pa_annotate()).trim().split("\n").map(l => l.split("\t"));
assert.equal(notes.length, 3); assert.equal(notes[2][4], "??"); assert.equal(notes[2][3], "0");
const endedProof = out(ex.pa_proof()); ex.pa_click(0, 0); ex.pa_click(1, 0);
assert.equal(out(ex.pa_proof()), endedProof, "după sfârșit nu se mai înregistrează mutări");
assert.equal(ex.pa_rewind(turn[0]), 1);
assert.equal(out(ex.pa_annotate()), "", "o partidă în curs nu se adnotează");
assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "playing");
send("-0.6\t0\t1.5"); const mapAt = ex.pa_map(40); assert.equal(ex.pa_len(), 40 * 40 * 4); assert.ok(mapAt > 0);
// „De ce merge”: celulele marcate la Stinge luminile, apăsate toate, sting tabla.
send("stinge-luminile\tro\t9"); ex.pa_new();
let [whyText, whyCells] = out(ex.pa_why()).split("\n");
assert.ok(whyText.startsWith("Două apăsări")); assert.ok(whyCells.length > 2);
for (const c of whyCells.split(" ")) { const [x, y] = c.split(",").map(Number); ex.pa_click(x, y); }
assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "won");
send("sarpele\tro\t9"); ex.pa_new(); assert.equal(out(ex.pa_why()), "", "jocurile fără explicație dau un răspuns gol");
// Arheologul: patru mutări după indicii dezgroapă tabla; explicația e tradusă.
send("arheologul\thu\t9"); ex.pa_new(); assert.ok(out(ex.pa_why()).startsWith("Egy lépés"));
for (let n = 0; n < 4; n++) { const h = ex.pa_hint(); assert.ok(h, "există indiciu"); ex.pa_click(h & 255, (h >> 8) & 255); }
assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "won");
// Compozitorul: mutările după indiciu sunt „1”, cele greșite „2”; relicvele sunt șase.
{
send("stinge-luminile\tro\t9"); ex.pa_new(); const hh = ex.pa_hint(); ex.pa_click(hh & 255, (hh >> 8) & 255);
const h2 = ex.pa_hint(), off = ((h2 & 255) + 1) % 5; ex.pa_click(off, (h2 >> 8) & 255); ex.pa_click(off, (h2 >> 8) & 255);
send(out(ex.pa_proof())); const har = out(ex.pa_harmony()); assert.equal(har.length, 6); assert.equal(har[0], "1"); assert.equal(har[2], "2");
send("PA1~sarpele~9~ro~aLaR");
assert.ok(/^(0\d){2}$/.test(out(ex.pa_harmony())), "tastele nu se compară cu indiciul");
assert.equal(out(ex.pa_relics()).trim().split("\n").length, 6);
}
{ // Verificarea unei dovezi nu atinge partida curentă.
  send("arheologul\tro\t9"); ex.pa_new(); for (let n = 0; n < 4; n++) { const h = ex.pa_hint(); ex.pa_click(h & 255, (h >> 8) & 255); }
  const won = out(ex.pa_proof()); send("sarpele\tro\t1"); ex.pa_new(); const before = out(ex.pa_view());
  send(won); assert.equal(out(ex.pa_verify()), "won\t4"); assert.equal(out(ex.pa_view()), before);
  send("PA1~arheologul~9~ro~"); assert.equal(out(ex.pa_verify()), "playing\t0"); send("prostii"); assert.equal(out(ex.pa_verify()), "");
}
{ // Tăierea unei dovezi: starea de dinaintea unei mutări, doar dacă partida mai e în joc acolo.
  send("arheologul\tro\t9"); ex.pa_new(); for (let n = 0; n < 4; n++) { const h = ex.pa_hint(); ex.pa_click(h & 255, (h >> 8) & 255); }
  const full = out(ex.pa_proof()); send(full + "\t2"); const cut = out(ex.pa_cut()); assert.ok(cut && full.startsWith(cut) && cut.length < full.length);
  send(cut); assert.equal(out(ex.pa_verify()), "playing\t2");
  send(full + "\t4"); assert.equal(out(ex.pa_cut()), "", "o partidă încheiată nu e exercițiu"); send(full + "\t9"); assert.equal(out(ex.pa_cut()), "");
}
{ // Cooperare: ghidul vede doar marginile cu cifre și nu poate apăsa; pilotul vede doar grila.
  send("tablou-din-cifre\tro\t4"); ex.pa_new(); const whole = out(ex.pa_view()).split("\n"), w = +whole[0].split("\t")[0];
  assert.equal(ex.pa_role(1), 1); const guide = out(ex.pa_view()).split("\n"); assert.equal(guide.length, whole.length);
  assert.equal(guide[2 + 1], whole[2 + 1], "cifrele rămân"); assert.equal(guide[2 + w + 1], "0\t0\t0\t", "grila e ascunsă");
  const p0 = out(ex.pa_proof()); ex.pa_click(1, 1); assert.equal(out(ex.pa_proof()), p0, "ghidul nu apasă");
  ex.pa_role(2); const pilot = out(ex.pa_view()).split("\n"); assert.equal(pilot[2 + 1], "0\t0\t0\t"); assert.equal(pilot[2 + w + 1], whole[2 + w + 1]);
  ex.pa_click(1, 1); assert.notEqual(out(ex.pa_proof()), p0, "pilotul joacă");
  send("sarpele\tro\t4"); ex.pa_new(); assert.equal(ex.pa_role(1), 0, "jocurile fără roluri refuză"); ex.pa_role(0);
  // Arena: un program bun câștigă, dovada lui se verifică, unul greșit spune linia.
  send("stinge-luminile\tro\t7\nhint"); const [ok, proof, status, moves] = out(ex.pa_arena()).split("\t");
  assert.equal(ok, "ok"); assert.equal(status, "won"); send(proof); assert.equal(out(ex.pa_verify()), `won\t${moves}`);
  send("stinge-luminile\tro\t7\nhint\nsari"); assert.equal(out(ex.pa_arena()), "err\t2");
}
{ // Continentele: locul alege lumea, frontiera alege ținta; jocul inventat se câștigă după indicii.
  const at = (re, im) => { send(`${re}\t${im}\tro`); return out(ex.pa_continent()).split("\t"); };
  const calm = at(0, 0), wild = at(-0.75, 0.03), far = at(-1.6, 0);
  assert.equal(calm[0], "0"); assert.equal(far[0], "2"); assert.ok(+calm[3] < +wild[3]); assert.deepEqual(at(-0.75, 0.03), wild);
  assert.ok(games.some(g => g.startsWith(wild[1] + "\t") || g.includes(wild[1])), "jocul ales e în catalog");
  send(`${wild[1]}\tro\t${wild[2]}`); assert.equal(ex.pa_new(), 1);
  send("jocul-inventat\tro\t5"); ex.pa_new(); let n = 0; for (let h; (h = ex.pa_hint()) && n < 200; n++) ex.pa_click(h & 255, (h >> 8) & 255);
  assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "won"); assert.ok(out(ex.pa_why()).length > 40);
}
{ // Provocare, sămânța locului, Restauratorul.
  send("stinge-luminile\tro\t4"); ex.pa_new(); const c0 = out(ex.pa_challenge()).split("\t"); assert.equal(c0.length, 3); assert.equal(c0[2], "0");
  send("sarpele\tro\t4"); ex.pa_new(); assert.equal(out(ex.pa_challenge()), "");
  send("sudoku"); const here = ex.pa_place(8886, 5220, 20000); send("sudoku"); assert.equal(ex.pa_place(8886, 5220, 20000), here);
  send("sudoku"); assert.notEqual(ex.pa_place(8887, 5220, 20000), here); send("sudoku"); assert.notEqual(ex.pa_place(-8886, 5220, 20000), here);
  send("restauratorul\tro\t6"); ex.pa_new(); assert.ok(out(ex.pa_view()).split("\n")[1].includes("?"));
  let n = 0; for (let h; (h = ex.pa_hint()) && n < 9; n++) ex.pa_click(h & 255, (h >> 8) & 255);
  assert.ok(n >= 1 && n <= 2); assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "won");
}
{ // Gradul unei partide oarecare, fără să atingă partida curentă.
  send("stinge-luminile\tro\t9"); ex.pa_new(); const mine = ex.pa_grade(), before = out(ex.pa_proof());
  send("stinge-luminile\tro\t9"); assert.equal(ex.pa_grade_of(), mine); send("arheologul\tro\t3"); assert.ok(ex.pa_grade_of() >= 1);
  send("nimic\tro\t3"); assert.equal(ex.pa_grade_of(), 0); assert.equal(out(ex.pa_proof()), before);
}
{ // Seiful: soluția apare doar după câștig și e aceeași pentru oricine câștigă aceeași sămânță, pe orice drum.
  const solve = order => { send("intrusul-din-fractal\tro\t6"); ex.pa_new(); assert.equal(out(ex.pa_secret()), ""); const cells = [];
    for (let h, n = 0; (h = ex.pa_hint()) && n < 20; n++) { cells.push(h); ex.pa_click(h & 255, (h >> 8) & 255); } return [out(ex.pa_secret()), cells, order]; };
  const [a, cells] = solve(); assert.ok(a.length >= 64 && a.includes("1"));
  send("intrusul-din-fractal\tro\t6"); ex.pa_new(); for (const h of [...cells].reverse()) ex.pa_click(h & 255, (h >> 8) & 255);
  assert.equal(out(ex.pa_secret()), a, "alt drum, aceeași cheie");
  send("intrusul-din-fractal\tro\t7"); ex.pa_new(); for (let h, n = 0; (h = ex.pa_hint()) && n < 20; n++) ex.pa_click(h & 255, (h >> 8) & 255); assert.notEqual(out(ex.pa_secret()), a);
  send("stinge-luminile\tro\t6"); ex.pa_new(); for (let h, n = 0; (h = ex.pa_hint()) && n < 30; n++) ex.pa_click(h & 255, (h >> 8) & 255); assert.equal(out(ex.pa_secret()), "", "jocurile fără soluție unică nu au cheie");
}
{ // Crescătoria: patru urmași valizi; tabla construită: codul 0 (o singură culoare) se golește dintr-un clic.
  send("stinge-luminile\tro\t7\t1\nhint 60%\nrandom"); const kids = out(ex.pa_breed()).trim().split("\n").map(l => l.split("\t"));
  assert.equal(kids.length, 4); for (const k of kids) { assert.ok(["won", "lost", "playing"].includes(k[0])); send(`stinge-luminile\tro\t7\n${k[2].split(" | ").join("\n")}`); assert.ok(out(ex.pa_arena()).startsWith("ok")); }
  send("stinge-luminile\tro\t7\t1\nzbor"); assert.equal(out(ex.pa_breed()), "err\t1");
  send("tabla-construita\tro\t0"); ex.pa_new(); ex.pa_click(2, 2); assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "won");
  send("arhitectul\tro\t0"); ex.pa_new(); assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "playing"); assert.equal(ex.pa_hint(), 0);
}
{ // Lanțul: sămânța poartă compoziția, iar cine urmează indiciile trece prin toate etapele.
  const pool = out(ex.pa_chain_pool()).split("\n"); assert.equal(pool.length, 8);
  send(`lant\tro\t${5 * 1024 + (8 << 6) + (1 << 3) + 0}`); ex.pa_new(); assert.ok(out(ex.pa_view()).split("\n")[1].includes("1/2"));
  let n = 0, sawSecond = false; for (let h; (h = ex.pa_hint()) && n < 300; n++) { ex.pa_click(h & 255, (h >> 8) & 255); sawSecond ||= out(ex.pa_view()).split("\n")[1].includes("2/2"); }
  assert.ok(sawSecond); assert.equal(out(ex.pa_view()).split("\n")[0].split("\t")[2], "won");
}
console.log("de ce merge și arheologul: corect");
console.log("semințe de pe hartă, grad, punct de cotitură și hartă: corect");
console.log("dovadă, anulare, sămânța zilei, fantomă, indicii și duel: corect");
console.log("modulul web răspunde corect");

// Dificultatea trăiește în biții 56–59 ai semințelor: ca text trece întreagă, peste limita de 2^53 a lui Number.
{
  const hard = (15n << 56n) | 12345n;
  send(`sarpele\tro\t${hard}`); assert.equal(ex.pa_new(0), 1);
  const view = out(ex.pa_view());
  assert.ok(view.includes("▲"), "nivelul 15 are pietre");
  const proof = out(ex.pa_proof());
  assert.ok(proof.includes(`~${hard}~`), "proba păstrează sămânța întreagă");
  send(proof); assert.equal(ex.pa_load(), 1);
  assert.equal(out(ex.pa_view()), view, "proba cu nivel se reia identic");
  send(`sarpele\tro\t12345`); ex.pa_new(0);
  assert.ok(!out(ex.pa_view()).includes("▲"), "nivelul 0 nu are pietre");
  console.log("ok nivel în sămânță");
}
