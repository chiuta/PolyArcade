// Probă adversară a modulului WebAssembly: fiecare export `pa_*` primește text ostil și argumente extreme.
// O panică în WASM e o capcană ireversibilă (modulul rămâne mort), deci nu are voie să apară niciuna.
import { readFile } from "node:fs/promises";
const bytes = await readFile(new URL("../dist/polyarcade_web.wasm", import.meta.url));
let seed = 99; const rnd = n => ((seed = (seed * 1103515245 + 12345) >>> 0) % n);
const enc = new TextEncoder();
const PIECES = ["PA1", "~", "\t", "\n", "c", "k", "t", "0", "-1", "99999999999999999999", "ro", "xx", "", " ", "é", "😀", "\u0000", "perechi-de-piese", "sarpele", "arheologul", "sudoku", "c0", "c255", "c4294967295", "kEnter", "ttt", "1e400", "NaN", "%", "{}", "..", "/", "a".repeat(300)];
const junk = () => Array.from({ length: rnd(12) }, () => PIECES[rnd(PIECES.length)]).join("");
const NUMS = [0, 1, 2, 3, 7, 255, 65535, 2 ** 31 - 1, 2 ** 32 - 1, -1, 1e9];
let bad = 0, calls = 0;
const fresh = async () => { const ex = (await WebAssembly.instantiate(bytes, {})).instance.exports; return ex; };
let ex = await fresh();
const send = s => { const b = enc.encode(s), p = ex.pa_in(b.length); new Uint8Array(ex.memory.buffer, p, b.length).set(b); };   // întâi alocarea: memoria poate crește
const names = Object.keys(ex).filter(k => k.startsWith("pa_") && !["pa_in", "pa_len"].includes(k));
// Exporturi care cer memorie proporțională cu un argument numeric ales de apelant (pagina îl alege mereu mic).
const HEAVY = new Set(["pa_portrait", "pa_wav", "pa_png", "pa_mandel", "pa_sheet"]);
for (let round = 0; round < 400; round++) {
  for (const name of names) {
    try {
      const f = ex[name]; send(junk());
      const args = Array.from({ length: f.length }, () => HEAVY.has(name) ? 1 + rnd(40) : NUMS[rnd(NUMS.length)]);
      calls++; f(...args.map(a => (a < 0 ? 0 : a)));
    } catch (e) {
      bad++; console.log("CAPCANĂ", name, String(e).slice(0, 80)); ex = await fresh();
    }
  }
  // o partidă reală între lovituri, ca stările interne să existe
  send("perechi-de-piese\tro"); try { ex.pa_new(round); } catch { }
}
console.log(`${calls} apeluri, ${bad} capcane`);
process.exit(bad ? 1 : 0);
