// Probă a modulului WebAssembly, fără browser: node tools/smoke-web.mjs
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const bytes = await readFile(new URL("../dist/polyarcade_web.wasm", import.meta.url));
const ex = (await WebAssembly.instantiate(bytes, {})).instance.exports;
const enc = new TextEncoder(), dec = new TextDecoder();
const out = ptr => dec.decode(new Uint8Array(ex.memory.buffer, ptr, ex.pa_len()));
const send = s => { const b = enc.encode(s); new Uint8Array(ex.memory.buffer, ex.pa_in(b.length), b.length).set(b); };

const games = out(ex.pa_catalog()).trim().split("\n").map(l => l.split("\t")[0]);
assert.ok(games.length >= 22);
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
console.log("dovadă, anulare, sămânța zilei, fantomă, indicii și duel: corect");
console.log("modulul web răspunde corect");
