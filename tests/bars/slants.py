"""Bars with one side that is a little aslant, so little that the builder makes it straight (#78): is it said? The files are as exact
as those of make.py, or their places have two digits or one, or the ends of their lines do not meet.

python3 -I tests/bars/slants.py <folder> [name ...]        all of them, or these; each with its .truth.json

A name says all: lean-4mm-0.06pt-loose5 is a bar of 4 mm at 1:1 whose right side leans by 0.06 points of the paper, in a file whose
ends are off by up to 0.05 points. "cut" has one corner cut off by so much. With 0pt nothing is aslant: about these bars nothing may be
said of a side. A fifth part says that the file draws the side in pieces: lean-4mm-0.1pt-exact-5 in five of one length, "3uneven" in
three of unequal length, "3level" with one between leaning ones that is exactly level, and "20round" as a hollow curve of twenty, so
deep. All parts are made up; none is a real part. Original code; draws with tests/drawings/pen.py.
"""

import json
import pathlib
import random
import re
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.append(str(HERE))  # last: tests/hunt has a run.py too
import make  # noqa: E402  (it makes tests/drawings the first folder)
from make import pen  # noqa: E402

KINDS = ("lean", "cut")
WIDE = (1, 4, 12, 40)  # mm
SLANTS = (0, 0.006, 0.02, 0.03, 0.06, 0.1, 0.14)  # points of the paper
# Digits of each place, and how far each end of an edge is off by chance.
FILES = {"exact": (3, 0), "digits2": (2, 0), "digits1": (1, 0), "loose1": (3, 0.01), "loose5": (3, 0.05)}
# So much may go without a word: a side that nobody can tell from the rounding of its file.
SILENT = 0.0025
# The ways to draw the side in pieces, each on some of the bars.
PIECES = ("2", "3", "5", "20", "2uneven", "3uneven", "5uneven", "20uneven", "3level", "5level", "20round")
PLACE = re.compile(r"-?\d+\.\d{3}")


def names():
    return [f"{kind}-{wide}mm-{slant:g}pt-{file}" for kind in KINDS for wide in WIDE for slant in SLANTS for file in FILES]


def in_pieces():
    """Bars whose leaning side is drawn in pieces."""
    return [f"lean-{wide}mm-{slant:g}pt-{file}-{way}" for wide in (4, 12) for slant in (0, 0.06, 0.1) for file in FILES for way in PIECES]


def some_in_pieces():
    """Those that each pull request runs."""
    return [f"lean-4mm-{slant:g}pt-{file}-{way}" for slant in (0, 0.1) for file in ("exact", "digits1", "loose1") for way in PIECES]


def shares(way):
    """How far along the side each joint is, and how far it goes aside there: shares of the whole."""
    count, how = re.fullmatch(r"(\d+)([a-z]*)", way).groups()
    count = int(count)
    along = [(i / count) ** (1.7 if how == "uneven" else 1) for i in range(1, count)]
    if how == "round":  # hollow, deepest in its middle
        return [(t, 4 * t * (1 - t)) for t in along]
    if how == "level":  # the piece in the middle does not lean, so the others lean more
        return [(t, (i if i <= count // 2 else i - 1) / (count - 1)) for i, t in enumerate(along, 1)]
    return [(t, t) for t in along]


def shaken(sheet, off, chance):
    """Each end of each edge so far away from its place. The edges are the lines of one point."""
    move = lambda at: f"{float(at[0]) + chance.uniform(-off, off):.3f}"
    for i, line in enumerate(sheet.out):
        head, way, rest = line.partition(" d ")
        if head.startswith("1.0 w"):
            sheet.out[i] = head + way + PLACE.sub(move, rest)


def bar(name):
    """(the sheet, its truth)"""
    kind, wide, slant, file, *way = name.split("-")
    w, by = float(wide[:-2]), float(slant[:-2]) / pen.MM
    square = [(0, 0), (w, 0), (w, w), (0, w)]
    points = {"lean": [(0, 0), (w, 0), (w - by, w), (0, w)], "cut": [(0, 0), (w, 0), (w, w), (by, w), (0, w - by)]}[kind]
    points = points if by and not way[:1] == ["20round"] else square
    side = [*points[:2], *((w - by * aside, w * t) for t, aside in shares(way[0])), *points[2:]] if way else None
    sheet, truth = make.drawn(points, w, "mm", "1to1", "lean", " ".join([f"{kind} by {slant} at {wide}, {file}", *way]), side)
    sheet.digits, off = FILES[file]
    if off:
        shaken(sheet, off, random.Random(name))
    return sheet, truth


def written(folder, name):
    sheet, truth = bar(name)
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{name}.pdf"
    path.write_bytes(sheet.pdf())
    path.with_suffix(".truth.json").write_text(json.dumps(truth, indent=1) + "\n", encoding="utf-8")
    return path, truth


if __name__ == "__main__":
    for each in sys.argv[2:] or names() + in_pieces():
        written(pathlib.Path(sys.argv[1]), each)
    print(f"{len(sys.argv[2:] or names() + in_pieces())} bars")
