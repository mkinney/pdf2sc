"""The letters slice and the picture reader of reader/src/scan on the same pictures (#309): which one reads more numbers right, and
which one is wrong without a doubt?

    cargo build --release -p pdf2sc-letters --example compare                        first
    python3 -I slices/02-letters/tests/compare.py [--sets clean,lines,...]           the public sets, below
    python3 -I slices/02-letters/tests/compare.py --folder DIR [--dpi 150,200]       the PDFs of a folder, counts only, no names
    ... --sizes         in place of the texts: the sizes that the rules make of the picture reader's texts
    ... --drawn         the holes and lines of the drawing that are left, and numbers with a doubt where no text stands (left.py)
    ... --parts FOLDER  the whole parts that SolidCraft builds with this package of the importer (left.py)
    ... --pairs         what each reader made of the same number, side by side
    ... --program FILE  the example `compare` of another commit, for a count before a change and after it

The sets: `clean`, `lines`, `hand`: made-up sheets of tests/sheets, painted by pdftoppm at 100, 150, 200 and 300 dots to the inch.
`beside`: clean ones with a small hole and an edge that stand beside a number like a sign of it (left.py).
`screenshot`, `scan`, `old-scan`, `blueprint`: made-up sheets that are pictures, as they are. `real`: the ten scans of
tests/old-us-sheets, whose texts were typed by hand; what is not certain there is left out. In a folder the answer is what the PDF
itself names on its first page (pdftotext); folders with the name `engines` or that begin with a point are not entered.

Only texts with a digit count. The numbers of a text are its runs of digits with their point; a comma is a point. RIGHT: they stand
in the reader's text at this place, in this order, with nothing between them. MARKED: a doubt is at one of the texts there, or a
sign that could not be read. MISSED: no digit at this place. LOST POINT: wrong, and right when no point counts. INVENTED: a text
with a digit, without a doubt, where no text stands (not for a folder and `real`: their truth has not each text).
`today` is the picture reader as it stands in the checkout: with what it takes from the slice where it says nothing itself.
It shares no code with a reader. Original code, no packages; it needs pdftoppm, pdftotext and pdfimages (poppler).
"""

import argparse
import concurrent.futures
import json
import pathlib
import re
import subprocess
import sys
import xml.etree.ElementTree

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import left  # noqa: E402

ROOT = HERE.parents[2]
READ = ROOT / "target/release/examples/compare"
OUT = ROOT / "target/letters/compare"
PLACES = {"program": READ, "out": OUT}
PAINTED = {"clean": "tidy", "lines": "lines", "hand": "hand", "beside": "tidy"}
PICTURES = ("screenshot", "scan", "old-scan", "blueprint")
KINDS = ("right", "right, marked", "wrong, marked", "WRONG", "missed", "refused")
HEIGHTS = (0, 12, 16, 20, 28, 1000)


def numbers(text):
    return [n.replace(",", ".") for n in re.findall(r"[.,]?\d+(?:[.,]\d+)*", text)]


def flat(text):
    return [text] if isinstance(text, str) else [cell for row in text for cell in flat(row)]


def ran(*call):
    return subprocess.run([str(c) for c in call], capture_output=True, check=True).stdout


def placed(box, m):
    """A box of the labels as a box of the picture."""
    a, b, c, d, e, f = m
    at = [(a * x + c * y + e, b * x + d * y + f) for x in (box[0], box[2]) for y in (box[1], box[3])]
    return [min(p[0] for p in at), min(p[1] for p in at), max(p[0] for p in at), max(p[1] for p in at)]


def scale(dpi):
    return [dpi / 72, 0, 0, dpi / 72, 0, 0]


def painted(pdf, dpi, stem):
    ran("pdftoppm", "-r", dpi, "-f", 1, "-l", 1, "-gray", "-singlefile", "-png", pdf, stem)
    return stem.with_name(stem.name + ".png")


def labelled(path, m):
    """The texts of a made-up sheet with a digit. A note of several rows is a truth for each row, with the box of the whole note."""
    labels = json.loads(path.with_suffix(".labels.json").read_text(encoding="utf-8"))
    if "picture" in labels and not m:
        m = labels["picture"]["matrix"]
    out = [{"text": s["text"], "box": placed(s["box"], m), "one": True} for s in labels["sizes"] if s.get("text") and not s.get("lost")]
    for o in labels["others"]:
        rows = flat(o["text"]) if o.get("text") else []
        out += [{"text": t, "box": placed(o["box"], m), "one": len(rows) == 1} for t in rows]
    return out


def made(name, seeds, dpis):
    """(where it is, its truth, its set) of each made-up sheet of a set."""
    sys.path.insert(0, str(ROOT / "tests/sheets"))
    import make
    folder = PLACES["out"] / name
    folder.mkdir(parents=True, exist_ok=True)
    style = PAINTED.get(name, name)
    for part in (p for p in make.PARTS if make.fits(p, style)):
        for seed in range(seeds):
            path = left.write(make, folder, part, style, seed, name == "beside")
            if not path:
                continue
            if name in PAINTED:
                for dpi in dpis:
                    yield painted(path, dpi, folder / f"{path.stem}-{dpi}"), labelled(path, scale(dpi)), f"{name} {dpi}", path
            elif path.suffix == ".png":
                yield path, labelled(path, None), name, path
            else:
                ran("pdfimages", "-png", path, folder / path.stem)
                yield folder / f"{path.stem}-000.png", labelled(path, None), name, path


def real():
    for path in sorted((ROOT / "tests/old-us-sheets").glob("*/truth.json")):
        entries = json.loads(path.read_text(encoding="utf-8"))["entries"]
        yield path.with_name("scan.png"), [{"text": e["text"], "box": e["box"], "one": True} for e in entries if e["sure"] != "no"], "real", None


def named(folder, dpis):
    """The PDFs of a folder whose first page names its numbers: painted, with these as the truth."""
    out = PLACES["out"] / "folder"
    out.mkdir(parents=True, exist_ok=True)
    files = [p for p in sorted(pathlib.Path(folder).rglob("*.pdf")) if not any(d == "engines" or d.startswith(".") for d in p.relative_to(folder).parts[:-1])]
    for k, path in enumerate(files):
        found = ran("pdftotext", "-bbox", "-f", 1, "-l", 1, path, "-")
        root = xml.etree.ElementTree.fromstring(re.sub(rb"[\x00-\x08\x0b\x0c\x0e-\x1f]", b"", found))
        words = [e for e in root.iter() if e.tag.endswith("word") and e.text]
        words = [(e.text, [float(e.get(n)) for n in ("xMin", "yMin", "xMax", "yMax")]) for e in words]
        if len(words) < 5:
            continue
        for dpi in dpis:
            truth = [{"text": text, "box": placed(box, scale(dpi)), "one": True, "loose": True} for text, box in words]
            yield painted(path, dpi, out / f"{k}-{dpi}"), truth, f"folder {dpi}", path


def over(a, b):
    """The part of the smaller box that lies in the other one."""
    wide, high = (min(a[k + 2], b[k + 2]) - max(a[k], b[k]) for k in (0, 1))
    small = min((c[2] - c[0]) * (c[3] - c[1]) for c in (a, b))
    return wide * high / small if wide > 0 and high > 0 and small > 0 else 0


def within(wanted, got):
    return any(got[i:i + len(wanted)] == wanted for i in range(len(got) - len(wanted) + 1))


def judged(truth, answer):
    """(what came of this text, was a point lost)."""
    if answer["refused"]:
        return "refused", False
    wanted, box = numbers(truth["text"]), truth["box"]
    there = [t for t in answer["texts"] if over(box, t["box"]) > 0.3]
    level = box[2] - box[0] >= box[3] - box[1]
    there.sort(key=lambda t: t["box"][0] if level else -t["box"][3])
    rows = [numbers(t["text"]) for t in there]
    one = lambda t: bool(t["doubts"]) or "\ufffd" in t["text"]
    for t, row in zip(there, rows):
        if within(wanted, row):
            return ("right, marked" if one(t) else "right"), False
    if truth["one"] and within(wanted, [n for row in rows for n in row]):
        return ("right, marked" if any(map(one, there)) else "right"), False
    if not truth["one"] or not any(rows):
        # Of a note with several rows nobody can say which row was read wrong.
        return "missed", False
    bare = lambda all: "".join(all).replace(".", "")
    lost = "." in "".join(wanted) and any(bare(wanted) in bare(row) for row in rows)
    return ("wrong, marked" if any(map(one, there)) else "WRONG"), lost


def invented(truth, answer):
    free = lambda t: not any(over(o["box"], t["box"]) > 0.1 for o in truth)
    return sum(1 for t in answer["texts"] if numbers(t["text"]) and not t["doubts"] and "\ufffd" not in t["text"] and free(t))


def read(files):
    """The answers to these pictures, eight at a time."""
    parts = [files[k::8] for k in range(8) if files[k::8]]
    with concurrent.futures.ThreadPoolExecutor(8) as pool:
        lines = [line for out in pool.map(lambda some: ran(PLACES["program"], *some), parts) for line in out.decode().splitlines()]
    return {r["file"]: r for r in map(json.loads, lines)}


def fitted(path, truth, got):
    """The truth in the pixels of the picture as the readers had it: a very large one is made smaller when it is opened."""
    wide = int.from_bytes(path.read_bytes()[16:20], "big")
    k = got.get("wide", wide) / wide
    return [{**t, "box": [n * k for n in t["box"]]} for t in truth]


def counted(sheets, answers, show):
    """{(set, reader): {what: how many}}, and the same by the height of the letters."""
    table, high, why = {}, {}, {}
    for path, truth, group, _ in sheets:
        got = answers[str(path)]
        truth = fitted(path, truth, got)
        for reader in ("today", "slice"):
            row = table.setdefault((group, reader), dict.fromkeys((*KINDS, "lost point", "lost, no mark", "invented", "ms", "pictures"), 0))
            answer = got.get(reader) or {"refused": got["shut"], "texts": [], "ms": 0}
            row["ms"] += answer["ms"]
            row["pictures"] += 1
            if answer["refused"]:
                why[group, reader, answer["refused"]] = why.get((group, reader, answer["refused"]), 0) + 1
            for t in (t for t in truth if numbers(t["text"])):
                what, lost = judged(t, answer)
                row[what] += 1
                row["lost point"] += lost
                row["lost, no mark"] += lost and what == "WRONG"
                tall = min(t["box"][2] - t["box"][0], t["box"][3] - t["box"][1]) * (0.62 if t.get("loose") else 1)
                if t["one"]:
                    low = max(h for h in HEIGHTS if h <= tall)
                    own = high.setdefault((group.split()[0], low, reader), dict.fromkeys(KINDS, 0))
                    own[what] += 1
                if show and what == "WRONG":
                    there = [x["text"] for x in answer["texts"] if over(t["box"], x["box"]) > 0.3]
                    print(f"{path.name} {reader}: {t['text']!r} read as {there}")
            if "real" not in group and "folder" not in group and not answer["refused"]:
                row["invented"] += invented(truth, answer)
    return table, high, why


def paired(sheets, answers):
    """{(set, way of the row, what today's reader made of a text): {what the slice made of the same text: how many}}."""
    table = {}
    for path, truth, group, _ in sheets:
        got = answers[str(path)]
        if "shut" in got:
            continue
        for t in fitted(path, truth, got):
            if t["one"] and numbers(t["text"]):
                wide, high = t["box"][2] - t["box"][0], t["box"][3] - t["box"][1]
                way = "upright" if high > 1.3 * wide else "level"
                row = table.setdefault((group, way, judged(t, got["today"])[0]), dict.fromkeys(KINDS, 0))
                row[judged(t, got["slice"])[0]] += 1
    return dict(sorted(table.items()))


def sized(sheets, answers):
    """The sizes that come out, held against the labels, or in a folder against those that the rules make of the PDF itself: the
    same kind and value, each once. What is no size of the truth is wrong."""
    from collections import Counter
    named = [str(s[3]) for s in sheets if s[2].startswith("folder")]
    of_pdf = read(sorted(set(named))) if named else {}
    table = {}
    for path, _, group, source in (s for s in sheets if s[3]):
        labels = source.with_suffix(".labels.json")
        if str(source) in of_pdf:
            wanted = Counter((kind, round(value, 4)) for kind, value, _ in of_pdf[str(source)]["sizes"])
        else:
            all = json.loads(labels.read_text(encoding="utf-8"))["sizes"]
            wanted = Counter((s["kind"].capitalize(), round(s["value"], 4)) for s in all if s.get("text") and not s.get("lost"))
        row = table.setdefault((group,), Counter(dict.fromkeys(("all", "right", "right, marked", "wrong, marked", "WRONG", "missed"), 0)))
        row["all"] += wanted.total()
        for kind, value, marked in answers[str(path)].get("sizes", []):
            key = (kind, round(value, 4))
            if wanted[key]:
                wanted[key] -= 1
                row["right, marked" if marked else "right"] += 1
            else:
                row["wrong, marked" if marked else "WRONG"] += 1
        row["missed"] += wanted.total()
    return table


def printed(table, columns, first):
    print("| " + " | ".join([*first, *columns]) + " |\n|" + "---|" * (len(first) + len(columns)))
    for key, row in table.items():
        print("| " + " | ".join([*map(str, key), *(str(row[c]) for c in columns)]) + " |")


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--sets", default=",".join([*PAINTED, *PICTURES, "real"]), help="names with commas between them")
    ask.add_argument("--folder")
    ask.add_argument("--dpi", default="100,150,200,300")
    ask.add_argument("--seeds", type=int, default=1)
    ask.add_argument("--show", action="store_true", help="each number that is wrong without a doubt; not for a folder")
    ask.add_argument("--pairs", action="store_true", help="what each reader made of the same text, side by side")
    ask.add_argument("--sizes", action="store_true", help="the sizes that the rules make of the picture reader's texts")
    ask.add_argument("--drawn", action="store_true", help="the holes and lines of the drawing, and marked numbers where no text is")
    ask.add_argument("--parts", metavar="PACKAGE", help="the whole parts that SolidCraft builds with this package folder of the importer")
    ask.add_argument("--program", default=str(READ), help="the example of another commit")
    ask.add_argument("--out", default=str(OUT), help="where the pictures go: another one for a second run at the same time")
    ask.add_argument("--json", help="the counts, for a second look")
    given = ask.parse_args()
    PLACES.update(program=pathlib.Path(given.program).resolve(), out=pathlib.Path(given.out))
    if (given.drawn or given.parts) and (given.folder or "real" in given.sets.split(",")):
        ask.error("--drawn and --parts need made-up sheets: only they know what was drawn. Name them with --sets")
    dpis = [int(n) for n in given.dpi.split(",")]
    if given.folder:
        sheets = list(named(given.folder, dpis))
    else:
        sheets = [s for name in given.sets.split(",") for s in (real() if name == "real" else made(name, given.seeds, dpis))]
    if given.parts:
        printed(left.parts(sheets, given.parts, PLACES["out"]), left.STATES, ("set",))
        return
    answers = read([str(s[0]) for s in sheets])
    if given.drawn:
        printed(left.counted(sheets, answers, fitted, numbers, over), left.COLUMNS, ("set",))
        return
    if given.sizes:
        printed(sized(sheets, answers), ("all", "right", "right, marked", "wrong, marked", "WRONG", "missed"), ("set",))
        return
    if given.pairs:
        printed(paired(sheets, answers), KINDS, ("set", "row", "today, and the slice:"))
        return
    table, high, why = counted(sheets, answers, given.show and not given.folder)
    printed(table, (*KINDS, "lost point", "lost, no mark", "invented", "ms", "pictures"), ("set", "reader"))
    print()
    printed(dict(sorted(high.items())), KINDS, ("set", "height from", "reader"))
    for (group, reader, reason), n in why.items():
        print(f"{group}, {reader}: {n} pictures refused, {reason}")
    if given.json:
        rows = {" ".join(map(str, k)): v for k, v in {**table, **high}.items()}
        pathlib.Path(given.json).write_text(json.dumps(rows, indent=1) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
