// Modem sonor: un text trece prin aer ca o secvență de tonuri (MFSK, 16 tonuri, 4 biți pe simbol).
// Funcții pure, fără DOM: se încorporează în pagină la construire și se testează în Node (tools/modem-test.mjs).
// Cadru: preambul (0,15 ×4) · lungime (2 octeți) · octeți UTF-8 · CRC-16. Un octet = două simboluri.
const Modem = (() => {
  const F0 = 1200, STEP = 150, SYM = 0.05, FADE = 0.005, PRE = 8;
  const freq = k => F0 + STEP * k;
  function crc16(bytes) { let c = 0xffff; for (const b of bytes) { c ^= b << 8; for (let i = 0; i < 8; i++) c = c & 0x8000 ? ((c << 1) ^ 0x1021) & 0xffff : (c << 1) & 0xffff; } return c; }
  // Cod Reed–Solomon peste GF(256): repară octeții stricați de zgomot (nsym octeți de paritate corectează nsym/2 octeți).
  const EXP = new Uint8Array(512), LOG = new Uint8Array(256);
  { let v = 1; for (let i = 0; i < 255; i++) { EXP[i] = v; LOG[v] = i; v <<= 1; if (v & 256) v ^= 0x11d; } for (let i = 255; i < 512; i++) EXP[i] = EXP[i - 255]; }
  const mul = (a, b) => (a && b ? EXP[LOG[a] + LOG[b]] : 0), div = (a, b) => (a ? EXP[(LOG[a] + 255 - LOG[b]) % 255] : 0);
  const polyMul = (p, q) => { const r = new Array(p.length + q.length - 1).fill(0); for (let i = 0; i < p.length; i++) for (let j = 0; j < q.length; j++) r[i + j] ^= mul(p[i], q[j]); return r; };
  const polyEval = (p, x) => { let y = p[0]; for (let i = 1; i < p.length; i++) y = mul(y, x) ^ p[i]; return y; };
  function rsEncode(data, nsym) {
    let g = [1]; for (let i = 0; i < nsym; i++) g = polyMul(g, [1, EXP[i]]);
    const out = data.concat(new Array(nsym).fill(0));
    for (let i = 0; i < data.length; i++) { const c = out[i]; if (c) for (let j = 1; j < g.length; j++) out[i + j] ^= mul(g[j], c); }
    return data.concat(out.slice(data.length));
  }
  // Întoarce octeții de date reparați sau null dacă bucata e prea stricată (Berlekamp–Massey, Chien, Forney).
  function rsDecode(msg, nsym) {
    msg = msg.slice(); const n = msg.length, S = [];
    let bad = false; for (let i = 0; i < nsym; i++) { const v = polyEval(msg, EXP[i]); S.push(v); if (v) bad = true; }
    if (!bad) return msg.slice(0, n - nsym);
    let C = [1], B = [1], L = 0, m = 1, b = 1;
    for (let k = 0; k < nsym; k++) {
      let d = S[k]; for (let i = 1; i <= L; i++) d ^= mul(C[i] || 0, S[k - i]);
      if (d === 0) { m++; continue; }
      const T = C.slice(), coef = div(d, b); while (C.length < B.length + m) C.push(0);
      for (let i = 0; i < B.length; i++) C[i + m] ^= mul(coef, B[i]);
      if (2 * L <= k) { L = k + 1 - L; B = T; b = d; m = 1; } else m++;
    }
    while (C.length && C[C.length - 1] === 0) C.pop();
    if (L * 2 > nsym || C.length - 1 !== L) return null;
    const ev = (p, x) => { let y = 0; for (let i = p.length - 1; i >= 0; i--) y = mul(y, x) ^ p[i]; return y; };   // polinom crescător
    const om = new Array(nsym).fill(0); for (let i = 0; i < nsym; i++) for (let j = 0; j < C.length && j <= i; j++) om[i] ^= mul(C[j], S[i - j]);
    const pos = []; for (let p = 0; p < n; p++) { const k = n - 1 - p; if (ev(C, EXP[(255 - k % 255) % 255]) === 0) pos.push(p); }
    if (pos.length !== L) return null;
    for (const p of pos) {
      const k = n - 1 - p, X = EXP[k % 255], Xi = EXP[(255 - k % 255) % 255];
      let dl = 0; for (let i = 1; i < C.length; i += 2) dl ^= mul(C[i], EXP[(LOG[Xi] * (i - 1)) % 255 || 0]);   // Λ'(Xi): doar termenii impari
      if (!dl) return null; msg[p] ^= div(mul(X, ev(om, Xi)), dl);
    }
    for (let i = 0; i < nsym; i++) if (polyEval(msg, EXP[i])) return null;
    return msg.slice(0, n - nsym);
  }
  const BLOCK = 60, PAR = 16, HPAR = 4;
  // Blocuri de mărimi aproape egale; octeții lor sunt trimiși întrețesut, ca o rafală de zgomot să se împartă între blocuri.
  const sizes = total => { const k = Math.max(1, Math.ceil(total / BLOCK)), base = Math.floor(total / k), extra = total % k; return Array.from({ length: k }, (_, i) => base + (i < extra ? 1 : 0)); };
  function frame(body) {
    const data = Array.from(body), c = crc16(data); data.push(c >> 8, c & 255);
    const head = rsEncode([data.length >> 8, data.length & 255], HPAR), blocks = []; let at = 0;
    for (const z of sizes(data.length)) { blocks.push(rsEncode(data.slice(at, at + z), PAR)); at += z; }
    const out = head.slice(), most = Math.max(...blocks.map(q => q.length));
    for (let i = 0; i < most; i++) for (const q of blocks) if (i < q.length) out.push(q[i]);
    return out;
  }
  function symbols(text) {
    const body = new TextEncoder().encode(text); if (body.length > 65535) throw new Error("prea lung");
    const bytes = frame(body);
    const out = []; for (let i = 0; i < PRE; i++) out.push(i % 2 ? 15 : 0);
    for (const b of bytes) out.push(b >> 4, b & 15); return out;
  }
  // Eșantioanele sunetului (Float32Array, amplitudine ≤ 0,8) pentru frecvența de eșantionare sr.
  function encode(text, sr) {
    const syms = symbols(text), n = Math.round(SYM * sr), fade = Math.round(FADE * sr), pad = Math.round(0.3 * sr), buf = new Float32Array(syms.length * n + 2 * pad);
    syms.forEach((k, i) => { const w = 2 * Math.PI * freq(k) / sr; for (let j = 0; j < n; j++) { const e = Math.min(1, j / fade, (n - 1 - j) / fade); buf[pad + i * n + j] = 0.8 * e * Math.sin(w * j); } });
    return buf;
  }
  // Energia unei frecvențe într-o fereastră (algoritmul Goertzel).
  function power(x, from, n, f, sr) { const w = 2 * Math.cos(2 * Math.PI * f / sr); let a = 0, b = 0; for (let i = from; i < from + n; i++) { const c = x[i] + w * a - b; b = a; a = c; } return a * a + b * b - w * a * b; }
  function best(x, from, n, sr) { let k = 0, m = -1, tot = 0; for (let i = 0; i < 16; i++) { const p = power(x, from, n, freq(i), sr); tot += p; if (p > m) { m = p; k = i; } } return { k, m, tot }; }
  // Caută un cadru valid în eșantioane; întoarce textul sau null.
  function decode(x, sr, from = 0, info = {}) {
    info.resume = null;
    const n = Math.round(SYM * sr), hop = Math.max(1, n >> 3), need = (PRE + 8) * n;
    for (let o = from; o + need < x.length; o += hop) {
      // sită ieftină: în prima fereastră tonul 0 trebuie să bată tonul 15, în a doua invers
      const p0 = power(x, o, n, freq(0), sr), p15 = power(x, o, n, freq(15), sr), q0 = power(x, o + n, n, freq(0), sr), q15 = power(x, o + n, n, freq(15), sr);
      if (p0 < 3 * p15 || q15 < 3 * q0 || p0 < 1 || q15 < 1) continue;
      // preambulul: primele două simboluri trebuie să fie tonurile 0 și 15, cu energie clară
      const a = best(x, o, n, sr), b = best(x, o + n, n, sr);
      if (a.k !== 0 || b.k !== 15 || a.m < 0.5 * a.tot || b.m < 0.5 * b.tot || a.tot < 1) continue;
      for (const d of [0, -hop, hop, -2 * hop, 2 * hop]) { const s = o + d; if (s < 0) continue; const r = read(x, s, n, sr); if (typeof r === "string") return r; if (r === 0 && info.resume === null) info.resume = o; }
    }
    return null;
  }
  function read(x, s, n, sr) {
    let cut = false; const sym = i => { const p = s + i * n; if (p + n > x.length) { cut = true; return -1; } return best(x, p, n, sr).k; };
    for (let i = 0; i < PRE; i++) if (sym(i) !== (i % 2 ? 15 : 0)) return cut ? 0 : null;
    const byte = i => { const h = sym(PRE + 2 * i), l = sym(PRE + 2 * i + 1); return h < 0 || l < 0 ? -1 : h << 4 | l; };
    const head = []; for (let i = 0; i < 2 + HPAR; i++) { const b = byte(i); if (b < 0) return 0; head.push(b); }
    const hd = rsDecode(head, HPAR); if (!hd) return null; const total = hd[0] << 8 | hd[1];
    const sz = sizes(total).map(z => z + PAR), blocks = sz.map(() => []), most = Math.max(...sz); let at = 2 + HPAR;
    for (let i = 0; i < most; i++) for (let k = 0; k < sz.length; k++) if (i < sz[k]) { const b = byte(at++); if (b < 0) return 0; blocks[k].push(b); }
    const data = []; for (const q of blocks) { const fixed = rsDecode(q, PAR); if (!fixed) return null; data.push(...fixed); }
    const c = data.splice(data.length - 2, 2); if (crc16(data) !== (c[0] << 8 | c[1])) return null;
    try { return new TextDecoder("utf-8", { fatal: true }).decode(Uint8Array.from(data)); } catch { return null; }
  }
  return { encode, decode, crc16, rsEncode, rsDecode, seconds: (text, sr) => (symbols(text).length * SYM), need: sr => (PRE + 8) * Math.round(SYM * sr) };
})();
if (typeof module !== "undefined") module.exports = Modem;
