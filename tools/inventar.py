#!/usr/bin/env python3
"""T0: construiește catalog/inventar.csv din listele de titluri citite de pe gametop.com.

Titlurile sunt doar referință pentru acoperirea genurilor. Nu se refolosesc ca nume
de jocuri și nu se preia nimic din jocurile respective.
"""
import csv
import pathlib
import re
from collections import Counter, OrderedDict

ROOT = pathlib.Path(__file__).resolve().parent.parent
SRC = ROOT / "catalog" / "sursa"

# Familia implicită a fiecărei categorii gametop, în ordinea priorității.
CATEGORY_FAMILY = OrderedDict([
    ("nonograms", "F7"), ("mahjong", "F5"), ("bubble-shooter", "F6"), ("tower-defense", "F11"),
    ("board", "F12"), ("solitaire", "F4"), ("match3", "F2"), ("time-management", "F3"),
    ("hidden-objects", "F1"), ("racing", "F9"), ("action", "F10"), ("arcade", "F8"), ("puzzle", "F14"),
])

# Cuvinte din titlu care arată mecanica mai sigur decât categoria.
TITLE_RULES = [
    (r"solitaire|pokitaire|card", "F4"),
    (r"mahjong|-jong", "F5"),
    (r"bubble|pearls|marble (duel|puzzle)|aqua pop", "F6"),
    (r"mosaics|griddlers|jigsaw|paint by numbers|pixel art|polygon art|coloring|fill and cross|world riddles|hidden riddles", "F7"),
    (r"defense|defenders", "F11"),
    (r"chess|checkers|dominoes|backgammon|ludo|poker", "F12"),
    (r"sudoku", "F14"),
]

FAMILY_NAME = {
    "F1": "Scene", "F2": "Grilă", "F3": "Gestiune", "F4": "Cărți", "F5": "Piese", "F6": "Bile",
    "F7": "Imagine", "F8": "Arcade", "F9": "Curse", "F10": "Tir", "F11": "Apărare", "F12": "Masă",
    "F13": "Cuvinte", "F14": "Logică", "F15": "Sport", "F16": "Simulare",
}

# Jocuri online cu server: în afara proiectului.
EXCLUDED = {
    "World of Tanks", "World of Warships", "Hero Wars", "Raid: Shadow Legends", "War Legends", "Gunrox",
    "My Free Farm 2", "My Little Farmies", "Zoo 2: Animal Park", "Dinosaur Park: Primeval Zoo",
}

# Familii cu motor scris deja în această tranșă.
BUILT = {"F1", "F9", "F15", "F2", "F3", "F16", "F4", "F5", "F6", "F7", "F8", "F10", "F11", "F12", "F13", "F14"}


def read_sources():
    titles = OrderedDict()
    for path in sorted(SRC.glob("*.txt")):
        category = path.stem
        for line in path.read_text(encoding="utf-8").splitlines():
            line = line.strip()
            if not line:
                continue
            if line.startswith("#"):
                category = line[1:].strip()
                continue
            titles.setdefault(line, [])
            if category not in titles[line]:
                titles[line].append(category)
    return titles


def classify(title, categories):
    low = title.lower()
    for pattern, family in TITLE_RULES:
        if re.search(pattern, low):
            return family
    for category, family in CATEGORY_FAMILY.items():
        if category in categories:
            return family
    return "?"


def main():
    titles = read_sources()
    rows, per_family, per_category = [], Counter(), Counter()
    for title, categories in titles.items():
        family = classify(title, categories)
        if title in EXCLUDED:
            state = "exclus: joc online cu server"
        elif family in BUILT:
            state = "familie începută"
        else:
            state = "în plan"
        rows.append([title, " | ".join(categories), family, FAMILY_NAME.get(family, ""), state])
        per_family[family] += 1
        for c in categories:
            per_category[c] += 1
    rows.sort(key=lambda r: (int(r[2][1:]) if r[2] != "?" else 99, r[0].lower()))

    out = ROOT / "catalog" / "inventar.csv"
    with out.open("w", newline="", encoding="utf-8") as f:
        w = csv.writer(f)
        w.writerow(["titlu_gametop", "categorii_gametop", "familie", "motor", "stare"])
        w.writerows(rows)

    lines = ["# Inventar T0 — sumar", "",
             f"Titluri unice citite din catalogul descărcabil: **{len(rows)}**.", "",
             "| Familie | Motor | Titluri | Stare |", "| --- | --- | ---: | --- |"]
    for fam in sorted(per_family, key=lambda f: int(f[1:]) if f != "?" else 99):
        lines.append(f"| {fam} | {FAMILY_NAME.get(fam, '')} | {per_family[fam]} | {'familie începută' if fam in BUILT else 'în plan'} |")
    lines += ["", "| Categorie gametop | Titluri citite |", "| --- | ---: |"]
    for cat, n in sorted(per_category.items(), key=lambda kv: -kv[1]):
        lines.append(f"| {cat} | {n} |")
    lines += ["", f"Excluse (jocuri online cu server): {sum(1 for r in rows if r[4].startswith('exclus'))}.", ""]
    (ROOT / "catalog" / "SUMAR.md").write_text("\n".join(lines), encoding="utf-8")
    print("\n".join(lines))


if __name__ == "__main__":
    main()
