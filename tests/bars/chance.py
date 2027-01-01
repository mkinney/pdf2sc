"""Bars in files whose ends are off by chance (#78): how many are another part without a word, how far off is the worst, and how many
straight ones get a needless row about a slant? Goes through the code of the importer, without SolidCraft.

cargo test -p pdf2sc-importer --lib --no-run                                       prints the path of the program
python3 -I tests/bars/chance.py <that program> <empty folder> [--draws 8] [--first 0] [--main <the same program of main>]
        [--only "0.05off"]    those whose name has this pattern, to look for the worst with many draws

A name says all: hollow-4mm-0.1pt-0.01off-3 is the third draw of a bar of 4 mm whose right side is hollow by 0.1 points of the paper,
in a file whose ends are off by up to 0.01 points. The name is the seed. All parts are made up. The judge knows the volume by school
arithmetic and shares no code with the reader. Original code.
"""

import argparse
import collections
import concurrent.futures
import math
import os
import pathlib
import random
import re
import subprocess
import sys

sys.dont_write_bytecode = True
sys.path.append(str(pathlib.Path(__file__).resolve().parent))
import slants  # noqa: E402
from slants import make, pen  # noqa: E402

WORKERS = 4
WIDE = (1, 1.5, 3, 4, 12)  # mm
OFF = (0, 0.005, 0.01, 0.02, 0.05)  # points
# The slants of each kind, in points. "five": the leaning side in five pieces. "corner": with a round corner below that side.
LEANS = (0, 0.06, 0.1, 0.14, 0.25)
KINDS = {"lean": LEANS, "five": LEANS, "hollow": (0.1, 0.14, 0.25, 0.4), "corner": LEANS, "round": (0,)}
FOUND = re.compile(r"^(\S+)\.pdf: (?:PART (\S+) mm3, .*?; (Guesses \{.*)|(NO PART.*))$")
# What the report says as a guess, when it is there. That nothing is hidden is said about nearly each bar and is no mark.
MARK = re.compile(r"\b(?:several|unit|plate|straight|loose|heights): Some|\b(?:measured|middle|equal|signs|chamfers): [1-9]|\bend: true")


def names(first, draws):
    return [f"{kind}-{wide:g}mm-{slant:g}pt-{off:g}off-{i}" for kind, its in KINDS.items() for wide in WIDE for slant in its for off in OFF
            for i in range(first, first + draws)]


def bar(name):
    """(the sheet, its volume in mm3)"""
    kind, wide, slant, off, _ = name.split("-")
    w, by, off = float(wide[:-2]), float(slant[:-2]) / pen.MM, float(off[:-3])
    leans = [(0, 0), (w, 0), (w - by, w), (0, w)]
    points = None if kind == "round" else [(0, 0), (w, 0), (w, w), (0, w)] if kind == "hollow" or not by else leans
    shares = {"five": slants.shares("5"), "hollow": slants.shares("20round")}.get(kind)
    side = [*leans[:2], *((w - by * aside, w * t) for t, aside in shares), (w if kind == "hollow" else w - by, w), (0, w)] if shares else None
    sheet, truth = make.drawn(points, w, "mm", "1to1", "lean", name, side)
    volume = truth["volume_mm3"]
    if kind == "corner":
        r, k = w / 4, sheet.unit
        # The end view is drawn again: its four edges are the last ones.
        edges = [i for i, line in enumerate(sheet.out) if line.startswith("1.0 w")][-4:]
        for i in reversed(edges):
            del sheet.out[i]
        sheet.edge([(w, r), (w - by, w), (0, w), (0, 0), (w - r, 0)])
        x, y = sheet.at(w - r, r)
        sheet.arc(x, y, r * k, 270, 360)
        sheet.leader(w - r, r, r, 315, 14, f"R{r:g}", r, kind="radius")
        volume = truth["box_mm"][0] * (w * w - by * (w - r) / 2 - (1 - math.pi / 4) * r * r)
    if off:
        slants.shaken(sheet, off, random.Random(name))
    return sheet, volume


def through(program, folders):
    """name -> (volume or None, the guesses or the reason)"""
    def one(folder):
        told = subprocess.run([program, "what_a_folder", "--ignored", "--nocapture"], env={**os.environ, "PLAIN_SHEETS": str(folder)},
                              capture_output=True, text=True, check=True, timeout=900)
        # The first line stands behind the name of the test.
        lines = (line.split(" ... ")[-1] for line in told.stdout.splitlines())
        return [m for m in map(FOUND.match, lines) if m]

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        found = [m for its in pool.map(one, folders) for m in its]
    return {m[1]: (float(m[2]), m[3]) if m[2] else (None, m[4]) for m in found}


def count(found, truth):
    """The table, and the bars that are another part without a mark."""
    rows, silent = collections.defaultdict(collections.Counter), {}
    for name, (volume, told) in found.items():
        kind, _, slant, off, _ = name.split("-")
        row = rows[off, "straight" if slant == "0pt" else "aslant"]
        row["all"] += 1
        row["question"] += volume is None
        wrong = volume is not None and abs(volume / truth[name] - 1) > slants.SILENT
        if wrong and not MARK.search(told):
            silent[name] = volume / truth[name] - 1
            row["silent"] += 1
        row["needless"] += slant == "0pt" and "straight: Some" in told
    out = ["| ends off by | side | bars | question | wrong, without a word | needless row |", "|---|---|---|---|---|---|"]
    out += [f"| {off[:-3]} | {side} | {n['all']} | {n['question']} | {n['silent']} | {n['needless'] if side == 'straight' else ''} |"
            for (off, side), n in sorted(rows.items())]
    return "\n".join(out), silent


def main():
    ask = argparse.ArgumentParser(description="Counts bars in files that are off by chance.")
    ask.add_argument("program", type=pathlib.Path)
    ask.add_argument("scratch", type=pathlib.Path)
    ask.add_argument("--draws", type=int, default=8)
    ask.add_argument("--first", type=int, default=0)
    ask.add_argument("--main", type=pathlib.Path)
    ask.add_argument("--only", default="")
    said = ask.parse_args()
    folders = [said.scratch.resolve() / str(i) for i in range(WORKERS)]
    truth = {}
    for folder in folders:
        folder.mkdir(parents=True)
    for i, name in enumerate(n for n in names(said.first, said.draws) if re.search(said.only, n)):
        sheet, truth[name] = bar(name)
        (folders[i % WORKERS] / f"{name}.pdf").write_bytes(sheet.pdf())
    found = {what: through(program.resolve(), folders) for what, program in (("here", said.program), ("main", said.main)) if program}
    for what, its in found.items():
        assert its.keys() == truth.keys(), f"{what}: {len(its)} of {len(truth)} bars were judged"
        table, silent = count(its, truth)
        needless = sum("-0pt-" in n and "straight: Some" in told for n, (_, told) in its.items())
        print(f"\n{what}: {len(its)} bars, {len(silent)} wrong without a word, {needless} of {sum('-0pt-' in n for n in its)} straight ones with a needless row\n{table}")
        for name, by in sorted(silent.items(), key=lambda a: -abs(a[1]))[:12]:
            print(f"  {name}: {100 * by:+.2f} %")
    if said.main:
        here, there = found["here"], found["main"]
        asks = [n for n in truth if here[n][0] is None and there[n][0] is not None]
        other = [n for n in truth if here[n][0] is not None and here[n][0] != there[n][0]]
        old = count(there, truth)[1]
        new = [n for n in count(here, truth)[1] if n not in old]
        print(f"\nagainst main: {len(asks)} new questions, {len(other)} other parts, {len(new)} new wrong ones without a word", *asks, *other, *new, sep="\n  ")


if __name__ == "__main__":
    main()
