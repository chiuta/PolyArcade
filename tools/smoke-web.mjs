// Probă a modulului WebAssembly, fără browser: node tools/smoke-web.mjs
import { readFile } from "node:fs/promises";
import assert from "node:assert/strict";

const bytes = await readFile(new URL("../dist/polyarcade_web.wasm", import.meta.url));
const ex = (await WebAssembly.instantiate(bytes, {})).instance.exports;
const enc = new TextEncoder(), dec = new TextDecoder();
const out = ptr => dec.decode(new Uint8Array(ex.memory.buffer, ptr, ex.pa_len()));
const send = s => { const b = enc.encode(s); new Uint8Array(ex.memory.buffer, ex.pa_in(b.length), b.length).set(b); };

const games = out(ex.pa_catalog()).trim().split("\n").map(l => l.split("\t")[0]);
assert.ok(games.length >= 19);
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
console.log("modulul web răspunde corect");
