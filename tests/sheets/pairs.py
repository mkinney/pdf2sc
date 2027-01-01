"""The same made-up sheet with its letters as text, as filled outlines and as single strokes (#492): both have to give the same sizes.

python3 -I tests/sheets/pairs.py --out target/pairs [--count 48] [--seed 0]    makes the sheets
python3 -I tests/sheets/pairs.py --judge <program> --out target/pairs          says how many sizes are the same; `program` is the example `sizes` of reader/
                                                                               --strict: ends with an error when fewer are the same than FEWEST
                                                                               says, or when a size differs without a mark of its own

Two kinds of pairs: the words in Helvetica beside the outlines of a typeface of tests/charts/fonts, and the letters of letters.py as a
font beside the same letters as filled shapes and as strokes. Nothing else on the two sheets differs. Original code, no packages.
"""

import argparse
import collections
import concurrent.futures
import json
import math
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import make  # noqa: E402

FACES = ("Arimo", "Questrial", "Cousine", "RoutedGothic", "PathwayGothicOne", "OldStandard", "CourierPrime", "StardosStencil")
NARROW = (1.0, 0.6, 0.8)  # many CAD programs write narrow letters
STYLES = ("tidy", "marks", "no-unit", "colour", "count", "zero-edge", "detail", "section")
TEXT = {"letters": "helvetica", "signs": "text", "block_letters": None}
OWN = {"letters": "font", "hand": None, "named": True, "own_table": True, "block_letters": None}
NEAR = 40.0  # points: the same size stands about at the same place; the words behind it can be a text of their own
FEWEST = {"outlines": 95.0, "filled": 95.0, "words": 95.0}  # percent of the sizes of the sheet with text (#492). Single strokes are not read yet
GENERAL = "DrawnLetters"  # the mark that each size of such a sheet has: it says nothing about this one


def jobs(count, first=0):
    """(name, part, style, seed, {form: what is not as in the style}) of each group of sheets."""
    parts = [p for p in make.PARTS if not make.PARTS[p]().items]
    for i in range(first, first + count):
        style = STYLES[i % len(STYLES)]
        start = (i * 5 + i // len(STYLES)) % len(parts)
        part = next(p for p in parts[start:] + parts if make.fits(p, style))
        if i % 4 == 3:
            forms = {"text": OWN, "filled": {**OWN, "letters": "filled"}, "lines": {**OWN, "letters": "lines"}}
        else:
            forms = {"text": TEXT, "outlines": {**TEXT, "letters": "outlines", "face": FACES[(i + i // 8) % len(FACES)], "narrow": NARROW[i // 8 % len(NARROW)]}}
        yield f"{i:03}-{part}-{style}", part, style, i, forms


def write(out, count, first=0):
    for name, part, style, seed, forms in jobs(count, first):
        for form, look in forms.items():
            try:
                made = make.sheet(part, style, seed, look)
            except ValueError:
                break  # no paper has room for it
            make.save(out, f"{name}.{form}", *made)


def same(a, b):
    """Do two sizes say the same? Their marks are another question."""
    one, other = a["value"], b["value"]
    near = one == other if None in (one, other) else math.isclose(one, other, rel_tol=1e-6)
    return near and (a["kind"], a["count"]) == (b["kind"], b["count"])


def is_marked(size):
    """Has it a mark of its own?"""
    return any(name != GENERAL for name, _ in size["doubts"]) or size["value"] is None


def compare(text, other):
    """[(what came of it, the size as text, the other one)] for each size of the sheet with text, and for each one that is only on the other."""
    left, out = list(other), []
    for s in text:
        near = [o for o in left if math.dist(s["at"], o["at"]) < NEAR]
        best = min(near, key=lambda o: (not same(s, o), math.dist(s["at"], o["at"])), default=None)
        if best:
            left.remove(best)
        what = "missing" if not best else "same" if same(s, best) else "marked" if is_marked(best) else "plain"
        out.append((what, s, best))
    return out + [("more" if is_marked(o) else "MORE", None, o) for o in left]


def read(program, path):
    """The sizes of a sheet, and whether each of them has a mark, be it the general one only."""
    said = subprocess.run([program, path], capture_output=True, text=True, check=True).stdout
    return json.loads(said).get("sizes") or []


def judge(program, out, loud=False):
    files = sorted(out.glob("*.pdf"))
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        said = dict(zip(files, pool.map(lambda p: read(program, p), files)))
    total = collections.defaultdict(collections.Counter)
    for path, sizes in said.items():
        name, form, _ = path.name.split(".")
        if form == "text":
            continue
        total[form]["unmarked"] += sum(not s["doubts"] for s in sizes)
        for what, a, b in compare(said[path.with_name(f"{name}.text.pdf")], sizes):
            total[form][what] += 1
            if loud and what != "same":
                print(path.name, what, *(f"{s['kind']} {s['count']}x {s['value']} {s['text']!r}" if s else "-" for s in (a, b)), sep=" | ")
    for form, n in total.items():
        of = n["same"] + n["missing"] + n["marked"] + n["plain"]
        print(f"{form}: {n['same']} of {of} sizes the same ({100 * n['same'] / of:.1f} %), {n['missing']} not read, {n['marked']} other with a mark of "
              f"their own, {n['plain']} other with the general mark only; only there: {n['more']} and {n['MORE']}; without any mark: {n['unmarked']}")
    return total


def faults(total):
    """What --strict does not let pass."""
    out = []
    for form, n in total.items():
        of = n["same"] + n["missing"] + n["marked"] + n["plain"]
        if 100 * n["same"] < FEWEST.get(form, 0) * of:
            out.append(f"{form}: fewer than {FEWEST[form]:.0f} % of the sizes are the same")
        if n["plain"] + n["MORE"] + n["unmarked"]:
            out.append(f"{form}: a size is another one and has no mark of its own, or a size has no mark at all")
    return out


def main():
    ask = argparse.ArgumentParser(description="Makes the same sheets with text and with drawn letters, and compares what is read.")
    ask.add_argument("--out", type=pathlib.Path, default=pathlib.Path("target/pairs"))
    ask.add_argument("--count", type=int, default=48)
    ask.add_argument("--seed", type=int, default=0, help="the number of the first pair")
    ask.add_argument("--judge", help="the program that prints the sizes of a PDF as JSON")
    ask.add_argument("--all", action="store_true", help="names each size that is not the same")
    ask.add_argument("--strict", action="store_true", help="with --judge: ends with an error when it is not good enough")
    said = ask.parse_args()
    if said.judge:
        wrong = faults(judge(said.judge, said.out, said.all))
        if said.strict and wrong:
            sys.exit("\n".join(wrong))
    else:
        write(said.out, said.count, said.seed)


if __name__ == "__main__":
    main()
