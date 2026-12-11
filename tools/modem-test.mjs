// Încercări ale modemului sonor, fără microfon: zgomot alb, volum mic, decalaj, deriva ceasului, gunoi.
import { createRequire } from "node:module";
const M = createRequire(import.meta.url)("../web/modem.js");
let bad = 0, seed = 12345; const rnd = () => ((seed = (seed * 1664525 + 1013904223) >>> 0) / 4294967296);
const gauss = () => Math.sqrt(-2 * Math.log(rnd() + 1e-12)) * Math.cos(2 * Math.PI * rnd());
const proof = "https://polyarcade.chiuta.ro/#p=" + encodeURIComponent("PA1~perechi-de-piese~759979~ro~c00c01c10c11c20c21c30c31") + "&n=" + encodeURIComponent("Ștefan ♪");
function check(name, ok) { console.log((ok ? "ok   " : "FAIL ") + name); if (!ok) bad++; }
function noisy(sig, snrDb, gain = 1, lead = 0) {
  const p = sig.reduce((a, v) => a + v * v, 0) / sig.length, sd = Math.sqrt(p / 10 ** (snrDb / 10)), out = new Float32Array(sig.length + lead);
  for (let i = 0; i < out.length; i++) out[i] = (i >= lead ? sig[i - lead] * gain : 0) + gauss() * sd; return out;
}
for (const sr of [44100, 48000]) {
  const s = M.encode(proof, sr);
  check(`${sr} Hz curat`, M.decode(s, sr) === proof);
  check(`${sr} Hz decalaj aleator 0,37 s`, M.decode(noisy(s, 60, 1, Math.round(0.37 * sr) + 17), sr) === proof);
  check(`${sr} Hz volum 5%`, M.decode(noisy(s, 40, 0.05), sr) === proof);
  for (const snr of [20, 10, 5]) check(`${sr} Hz zgomot alb ${snr} dB`, M.decode(noisy(s, snr), sr) === proof);
}
{ const sr = 44100, s = M.encode(proof, sr), r = 1.002, d = new Float32Array(Math.floor(s.length / r)); for (let i = 0; i < d.length; i++) d[i] = s[Math.floor(i * r)];
  check("deriva ceasului 0,2%", M.decode(d, sr) === proof); }
{ const sr = 44100, s = M.encode(proof, sr), x = noisy(s, 20); for (let i = 20000; i < 21500; i++) x[i] += 2 * Math.sin(i * 0.3);   // pocnet scurt în mijloc
  check("pocnet scurt: nu iese text greșit", [proof, null].includes(M.decode(x, sr))); }
{ const sr = 44100, x = new Float32Array(sr * 5); for (let i = 0; i < x.length; i++) x[i] = gauss() * 0.3;
  check("zgomot pur: nimic", M.decode(x, sr) === null); }
{ const sr = 44100, s = M.encode(proof, sr); check("tăiat la jumătate: nimic", M.decode(s.slice(0, s.length >> 1), sr) === null); }
{ const sr = 44100, s = M.encode("a".repeat(5), sr), t = M.encode("b".repeat(5), sr), j = new Float32Array(s.length + t.length); j.set(s); j.set(t, s.length);
  check("două mesaje la rând: primul", M.decode(j, sr) === "aaaaa"); }
{ // ascultare pe bucăți, ca în pagină: tamponul crește, căutarea reia de la primul cadru neterminat
  const sr = 44100, s = noisy(M.encode(proof, sr), 15, 1, 30000), chunk = 4096 * 33; let got = null, scanned = 0;
  for (let end = chunk; end <= s.length + chunk && !got; end += chunk) { const x = s.subarray(0, Math.min(end, s.length)), info = {}; got = M.decode(x, sr, scanned, info); scanned = info.resume !== null ? info.resume : Math.max(0, x.length - M.need(sr)); }
  check("ascultare pe bucăți", got === proof); }
{ // simboluri stricate pe rând: codul de corecție trebuie să le repare până la 8 octeți pe bloc
  const sr = 44100, text = proof, s = M.encode(text, sr), n = Math.round(0.05 * sr), pad = Math.round(0.3 * sr), x = s.slice();
  for (const sym of [30, 47, 66, 90, 121, 150]) for (let j = 0; j < n; j++) x[pad + sym * n + j] = Math.sin(j * 0.9) * 0.8;   // ton străin în loc de simbol
  check("6 simboluri stricate: reparate", M.decode(x, sr) === text);
  const y = s.slice(); for (let sym = 20; sym < 20 + 40; sym += 2) for (let j = 0; j < n; j++) y[pad + sym * n + j] = Math.sin(j * 0.9) * 0.8;
  check("prea multe stricate: respins, nu greșit", [null, text].includes(M.decode(y, sr))); }
{ // ecou de cameră: copii întârziate și mai slabe (30, 70 și 120 ms)
  const sr = 44100, s = M.encode(proof, sr), x = new Float32Array(s.length); for (let i = 0; i < x.length; i++) { x[i] = s[i]; for (const [d, g] of [[0.03, 0.35], [0.07, 0.25], [0.12, 0.15]]) { const j = i - Math.round(d * sr); if (j >= 0) x[i] += g * s[j]; } }
  check("ecou de cameră", M.decode(noisy(x, 15), sr) === proof); }
console.log(`durata: ${M.seconds(proof).toFixed(1)} s pentru ${proof.length} caractere`);
process.exit(bad ? 1 : 0);
