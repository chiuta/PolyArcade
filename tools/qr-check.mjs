// Scoate codificatorul QR din pagină și scrie matricele pentru texte de toate mărimile (câte una pe versiune).
// Compararea cu o bibliotecă de referință se face separat: `python3 tools/qr-reference.py` (cere `qrcode`).
import { readFileSync, writeFileSync } from "node:fs";
const html = readFileSync(new URL("../web/index.html", import.meta.url), "utf8");
const src = html.slice(html.indexOf("// <qr>"), html.indexOf("// </qr>"));
const qrMatrix = new Function(src + "; return qrMatrix;")();
const CAP = [17,32,53,78,106,134,154,192,230,271,321,367,425,458,520,586,644,718,792,858,929,1003,1091,1171,1273,1367,1465,1528,1628,1732,1840,1952,2068,2188,2303,2431,2563,2699,2809,2953];
const alphabet = "PA1~arheologul~42~ro~c55c85c65c75 https://exemplu.ro/#p=ăîșț ";
const cases = CAP.map((cap, i) => { let s = `v${i + 1}:`; while (new TextEncoder().encode(s + alphabet[s.length % alphabet.length]).length <= cap) s += alphabet[s.length % alphabet.length];
  const m = qrMatrix(s); if (!m || m.length !== (i + 1) * 4 + 17) throw new Error(`versiunea ${i + 1}: mărime greșită`); return { text: s, rows: m.map(r => r.map(d => d ? 1 : 0).join("")) }; });
if (qrMatrix("x".repeat(2954)) !== null) throw new Error("un text prea lung trebuie refuzat");
writeFileSync(process.argv[2] || "/tmp/qr-cases.json", JSON.stringify(cases));
console.log(`coduri QR: ${cases.length} versiuni generate, mărimi corecte`);
