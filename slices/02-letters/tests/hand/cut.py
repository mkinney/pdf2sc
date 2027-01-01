"""Cuts the hand letters out of the old plates of this repository (#477): for each book one sheet
of cut-outs and one table.

    python3 -I slices/02-letters/tests/hand/cut.py            makes sheets/*.png and sheets/*.tsv again, in some seconds
    python3 -I slices/02-letters/tests/hand/cut.py --check    ends with 1 when they are not what this makes
    python3 -I slices/02-letters/tests/hand/cut.py --count    how many of each there are

In: the plates of tests/scans, tests/public and tests/old-books, and places/BOOK.tsv: where a text stands and what it says, read by
eye and from the truth.json of these folders. No answer of a reader is used. What is cut is in README.md beside this file.
Provenance: original code, no packages.
"""

import collections
import concurrent.futures
import multiprocessing
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import match  # noqa: E402
import picture  # noqa: E402

ROOT = HERE.parents[3]
FOLDERS = ("tests/scans", "tests/public", "tests/old-books")
# Never used to teach the reader or to choose a limit: README.md says why these six.
TEST_ONLY = ("griffin", "johnston", "newyork", "rasmusen", "thorne", "wallis")
WIDE = 900  # pixels: a sheet
HEAD = "use\tlevel\tsays\teach one: drawing, its box there (left top right bottom), turn, height of a capital, own height, x y wide high on the sheet; ..."
NEAR = 0.12  # of a capital: two signs with less room between them nearly touch


def book_of(drawing):
    name = drawing.split("-")[0].rstrip("0123456789")
    return "navy" if name in ("clevis", "pivot") else name


def places():
    """{drawing: [(box, turn, cap, kind, flags, text)]}"""
    out = {}
    for line in (line for file in sorted((HERE / "places").glob("*.tsv")) for line in file.read_text(encoding="utf-8").splitlines()):
        if line and not line.startswith("#"):
            drawing, box, turn, cap, kind, flags, text = line.split("\t")
            out.setdefault(drawing, []).append((tuple(map(int, box.split())), int(turn), float(cap), kind, flags.split(",") if flags else [], text))
    return out


def left_out():
    """{(drawing, level, what it says, place)} of single cuts that a look at the sheets threw out: left-out.tsv says why."""
    file = HERE / "left-out.tsv"
    lines = file.read_text(encoding="utf-8").splitlines() if file.exists() else []
    return {tuple(line.split("\t")[:4]) for line in lines if line and not line.startswith("#")}


def plain(text):
    return text.replace("|", "/").replace("{", "").replace("}", "")


def height(spots):
    left, right, top, bottom = match.hull(spots)
    return bottom - top


def cuts_of_text(plate, box, turn, cap, kind, flags, text):
    """[(level, says, pieces, cap)] of one text."""
    inside = [p for p in plate.near(box) if p.box[0] >= box[0] and p.box[1] >= box[1] and p.box[2] <= box[2] and p.box[3] <= box[3]]
    spots = [s for s in (match.Spot(p, turn) for p in inside) if max(s.wide, s.high) > 0.06 * cap]
    level = ("size" if kind == "size" else "number") if any(c.isdigit() for c in text) else "row" if " " in text else "word"
    if "whole" in flags:
        return [(level, plain(text), spots, cap)]
    way = match.match(text, spots, cap)
    if way is None:
        raise ValueError(f"{text!r} does not fit its pieces at {box}")
    found, out = way[1], []
    full = [height(f[3]) for f in found if f[1] == "sign" and f[3] and (f[2].isdigit() or f[2].isupper())]
    own = sorted(full)[len(full) * 3 // 4] if full else cap
    fine = lambda sign: f"-{sign}" not in flags
    bars = [i for i, f in enumerate(found) if f[1] in ("bar", "part")]
    small = {}  # the digits of a fraction are lower than the row: how high they are
    for i, f in enumerate(found):
        if f[1] == "sign" and f[2].isdigit() and height(f[3]) < 0.9 * own and bars:
            small[i] = height(f[3])
    for i, (n, what, sign, some) in enumerate(found):
        if not fine(sign):
            continue
        if what == "sign":
            out.append(("sign", sign.replace("|", "/"), some, small.get(i, own)))
        elif what == "touch":
            out.append(("touch", sign, some, own))
    for i, (a, b) in enumerate(zip(found, found[1:])):
        if a[1] == b[1] == "sign" and a[0] == b[0] and a[2].isalnum() and b[2].isalnum() and fine(a[2]) and fine(b[2]):
            (al, ar, at, ab), (bl, br, bt, bb) = match.hull(a[3]), match.hull(b[3])
            if bl - ar < NEAR * own and bl > al and min(ab, bb) - max(at, bt) > 0.6 * min(ab - at, bb - bt):
                out.append(("near", a[2] + b[2], a[3] + b[3], small.get(i, own)))
    words = text.split()
    for n, word in enumerate(words):
        mine = [f for f in found if f[0] == n]
        whole = mine and not any(f[1] in ("lost", "part") for f in mine)
        pieces = [s for f in mine for s in f[3]]
        over = [f for f in mine if f[1] == "bar"]
        if over and whole and len(over) == 1 and "signs" not in flags and "/" in word:
            inside = [f for f in mine if f[2] != '"']
            tail = word.replace('"', "")
            if tail.replace("/", "").isdigit():
                out.append(("fraction", tail, [s for f in inside for s in f[3]], own))
        letters = plain(word)
        if whole and "signs" not in flags and len(words) > 1 and not any(c.isdigit() for c in letters) and sum(c.isalpha() for c in letters) > 1:
            out.append(("word", letters, pieces, own))
    if not any(f[1] == "lost" for f in found) and "signs" not in flags and (level != "word" or sum(c.isalpha() for c in text) > 1):
        out.append((level, plain(text), [s for f in found for s in f[3]], own))
    return out


def of_drawing(job):
    """The cut-outs of one plate: [(level, says, drawing, place, turn, cap, high, (w, h, grey))]"""
    drawing, rows = job
    file = next(f for folder in FOLDERS if (f := ROOT / folder / f"{drawing}.png").exists())
    plate, out, bad = picture.Plate(file.read_bytes()), [], left_out()
    for box, turn, cap, kind, flags, text in rows:
        if flags and flags[0].startswith("left:"):
            continue
        try:
            some = cuts_of_text(plate, box, turn, cap, kind, flags, text)
        except ValueError as e:
            print(f"{drawing}: {e}", file=sys.stderr)
            continue
        for level, says, spots, own in some:
            pieces = [s.piece for s in spots]
            at = min(p.box[0] for p in pieces), min(p.box[1] for p in pieces), max(p.box[2] for p in pieces), max(p.box[3] for p in pieces)
            if (drawing, level, says, " ".join(map(str, at))) in bad:
                continue
            out.append((level, says, drawing, at, turn, round(own), round(height(spots)), plate.cut(pieces, turn)))
    return out


ORDER = ("sign", "touch", "near", "fraction", "word", "row", "number", "size")


def sheet_of(cuts):
    """(the sheet as a PNG, the lines of its table): the cut-outs in rows, by level and sign, each with paper of its own around it."""
    cuts = sorted(cuts, key=lambda c: (ORDER.index(c[0]), c[1], c[2], c[3]))
    spots, x, y, high, wide = [], 0, 0, 0, max([WIDE, *(c[7][0] for c in cuts)])
    for c in cuts:
        w, h, _ = c[7]
        if x + w > wide:
            x, y, high = 0, y + high, 0
        spots.append((x, y))
        x, high = x + w, max(high, h)
    full = y + high
    grey = bytearray(b"\xff" * (wide * full))
    for (x, y), c in zip(spots, cuts):
        w, h, own = c[7]
        for j in range(h):
            grey[(y + j) * wide + x:(y + j) * wide + x + w] = own[j * w:(j + 1) * w]
    lines = {}
    for (x, y), (level, says, drawing, at, turn, cap, tall, (w, h, _)) in zip(spots, cuts):
        use = "test only" if book_of(drawing) in TEST_ONLY else "open"
        lines.setdefault((use, level, says), []).append(" ".join(map(str, (drawing, *at, turn, cap, tall, x, y, w, h))))
    return picture.write_png(wide, full, bytes(grey)), ["\t".join((*k, "; ".join(v))) for k, v in lines.items()]


def made():
    """{file name: bytes}"""
    with concurrent.futures.ProcessPoolExecutor(4, multiprocessing.get_context("spawn")) as pool:
        cuts = [c for some in pool.map(of_drawing, sorted(places().items())) for c in some]
        books = collections.defaultdict(list)
        for c in cuts:
            books[book_of(c[2])].append(c)
        names = sorted(books)
        sheets = list(pool.map(sheet_of, [books[n] for n in names]))
    out = {f"sheets/{name}.png": png for name, (png, _) in zip(names, sheets)}
    return out | {f"sheets/{name}.tsv": ("\n".join([HEAD, *lines]) + "\n").encode() for name, (_, lines) in zip(names, sheets)}


def count(tables):
    lines = [line.split("\t") for table in tables for line in table.decode().splitlines()[1:]]
    rows = [line[:3] for line in lines for _ in line[3].split("; ")]
    for use in ("open", "test only"):
        mine = [r for r in rows if r[0] == use]
        print(f"{use}: " + ", ".join(f"{n} {level}" for level in ORDER if (n := sum(r[1] == level for r in mine))))
    signs = collections.Counter((r[2], r[0]) for r in rows if r[1] == "sign")
    texts = [(drawing, *p) for drawing, some in places().items() for p in some]
    have = collections.Counter(c for t in texts for c in plain(t[6]) if c != " ")
    print("each sign, how often the texts of places/ have it: cut out of open books + of books for the test only")
    print(", ".join(f"{s} {have[s]}: {signs[s, 'open']}+{signs[s, 'test only']}" for s in sorted(have)))
    sizes = [t for t in texts if t[4] == "size"]
    why = collections.Counter(next((f for f in t[5] if f in ("left:line", "left:broken", "left:read", "signs")), "whole") for t in sizes)
    print(f"{len(sizes)} sizes of truth.json: " + ", ".join(f"{n} {k}" for k, n in why.most_common()))
    print(f"with a fraction: {sum('/' in t[6] or '|' in t[6] for t in sizes)}; words: {len({r[2].upper() for r in rows if r[1] == 'word'})} different ones")


def main():
    files = made()
    if "--check" in sys.argv:
        # The pixels, not the bytes: another zlib packs them in another way.
        seen = lambda name, data: picture.read_png(data) if name.endswith(".png") else data
        off = [name for name, data in files.items() if not (HERE / name).exists() or seen(name, (HERE / name).read_bytes()) != seen(name, data)]
        print("The sheets and their tables are what cut.py makes" if not off else "Not what cut.py makes: " + ", ".join(off))
        sys.exit(1 if off else 0)
    (HERE / "sheets").mkdir(exist_ok=True)
    for name, data in files.items():
        (HERE / name).write_bytes(data)
    if "--count" in sys.argv:
        count(d for n, d in files.items() if n.endswith(".tsv"))
    print(f"{sum(len(d) for n, d in files.items() if n.endswith('.png'))} bytes of pictures")


if __name__ == "__main__":
    main()
