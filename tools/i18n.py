"""Traducerile în limbile suplimentare (i18n/<limbă>.tsv).

  python3 tools/i18n.py export          scrie i18n/_en.tsv: toate cheile, cu textul englezesc, în ordinea canonică
  python3 tools/i18n.py numbered        afișează aceeași listă numerotată, pentru tradus
  python3 tools/i18n.py import LIMBĂ F  citește F (linii «număr|text») și scrie i18n/LIMBĂ.tsv, după ce verifică
  python3 tools/i18n.py status          câte chei are fiecare limbă

Verificările la import: fiecare număr o singură dată, niciun text gol, aceleași locuri de umplut ({n}, {loc}…),
aceleași cifre, săgeți și semne speciale ca în engleză, și același fel de sfârșit (două puncte, punct).
"""
import pathlib, re, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
EXTRA = ["uk", "rmy", "tr", "crh", "ru", "sr", "sk", "bg", "hr", "el", "yi", "cs", "pl", "hy", "rue", "sq", "mk", "eo", "la"]

def source():
    rows = [l.split("\t", 1) for l in subprocess.run(["cargo", "run", "-q", "-p", "polyarcade", "--", "--i18n-source"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.splitlines() if "\t" in l]
    site = (ROOT / "tools" / "build-site.mjs").read_text()
    block = site[site.index("const T = {"):site.index("\n};", site.index("const T = {"))]
    for key, body in re.findall(r"^  ([A-Za-z0-9]+): \[(.*)\],$", block, re.M):
        texts = [bytes(t, "utf-8").decode("unicode_escape").encode("latin-1").decode("utf-8") if "\\" in t else t for t in re.findall(r'"((?:[^"\\]|\\.)*)"', body)]
        rows.append([f"site.{key}", texts[1]])
    return rows

SPECIAL = "0123456789←→↑↓↻✓✗?!·%«»🔒🔓"
def shape(text):
    return (sorted(re.findall(r"\{[a-z]+\}", text)), sorted(c for c in text if c in "0123456789←→↑↓↻✓✗·%🔒🔓"), text.rstrip()[-1:] if text.rstrip()[-1:] in ":." else "")

def main():
    cmd = sys.argv[1] if len(sys.argv) > 1 else "status"
    rows = source()
    if cmd == "export":
        (ROOT / "i18n" / "_en.tsv").write_text("".join(f"{k}\t{t}\n" for k, t in rows)); print(len(rows), "chei")
    elif cmd == "numbered":
        for n, (k, t) in enumerate(rows): print(f"{n}|{t}")
    elif cmd == "import":
        lang, path = sys.argv[2], sys.argv[3]; assert lang in EXTRA, lang
        got, problems = {}, []
        for line in pathlib.Path(path).read_text().splitlines():
            if not line.strip(): continue
            n, _, text = line.partition("|"); n = int(n); text = text.strip()
            if n in got: problems.append(f"{n}: de două ori")
            got[n] = text
        for n, (k, en) in enumerate(rows):
            if n not in got or not got[n]: problems.append(f"{n} ({k}): lipsește"); continue
            if shape(got[n]) != shape(en): problems.append(f"{n} ({k}): formă diferită — {shape(en)} / {shape(got[n])}")
        extra_n = [n for n in got if n >= len(rows)]
        if extra_n: problems.append(f"numere în plus: {extra_n}")
        if problems:
            print(f"{lang}: {len(problems)} probleme"); print("\n".join(problems[:25])); sys.exit(1)
        (ROOT / "i18n" / f"{lang}.tsv").write_text("".join(f"{k}\t{got[n]}\n" for n, (k, _) in enumerate(rows)))
        print(f"{lang}: {len(rows)} chei scrise")
    else:
        for lang in EXTRA:
            f = ROOT / "i18n" / f"{lang}.tsv"; have = {l.split("\t")[0] for l in f.read_text().splitlines() if "\t" in l} if f.exists() else set()
            print(f"{lang}: {len(have & {k for k, _ in rows})}/{len(rows)}")

main()
