"""A number that found no use, on a sheet where one size stands at one of several equal rounds (#537): made-up plates, each with the answer
that was worked out before it was opened, through the importer and SolidCraft without a window.

python3 -I tests/unused/run.py <package folder> <empty folder> [solidcraft-cli] [--only beside near]

The number stops the guess only when it can be the size of one of these rounds: by its sign, by its place, or by the lines there. A part that
is wrong without a mark is always red. All parts are made up. Original code; draws with tests/drawings/pen.py.
"""

import argparse
import pathlib
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path[:0] = [str(ROOT / "tests/hunt"), str(ROOT / "plugin/importer/ci")]
from run import Importer, one  # noqa: E402  the judge of the hunt
from sheets import DIA, dashed, pen, rod  # noqa: E402
from told import told  # noqa: E402

FRONT, SIDE = (170, 230), (560, 230)
WIDE, HIGH, THICK, HOLE = 96, 64, 13, 6
PLACES = [(x, z) for x in (18, 72) for z in (16, 44)]
INCH = 25.4
AGAIN = "python3 -I tests/unused/run.py target/pdf2sc-open <empty folder>"


def spare(words, x=230, y=453):
    """A number on a short line that leads to nothing. As it stands here it is 15 mm above the view."""
    def more(s):
        s.line(x, y, x + 30, y, 0.25)
        s.text(x + 15 - s.wide(words) / 2, y + 3, words)
    return more


def at_hole(words, place=PLACES[0]):
    """A number right beside a hole, without a line."""
    def more(s):
        x, y = s.view(*FRONT).at(*place)
        s.text(x + 16, y + 9, words)
    return more


def plain(*texts):
    return lambda s: [s.text(*one) for one in texts]


def plate(*more, note=f"{DIA}{HOLE} THRU", corner=0, scale=1.0, odd=None, zones=False, rows=()):
    """The plate with four holes. `corner`: the radius of its four corners, said at one. `odd`: how wide the lower right hole is drawn, and
    is, without a size. `scale`: of the paper."""
    def draw():
        s = pen.Sheet(size=11, scale=scale)
        ratio = "1:1" if scale == 1 else f"1:{1 / scale:g}"
        s.frame([("TITLE", "PLATE"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", ratio), ("PROJECTION", "THIRD ANGLE"), *rows], zones=zones,
                notes=("MADE UP. NO REAL PART.",))
        s.view(*FRONT)
        c = corner
        for a, b in (((c, 0), (WIDE - c, 0)), ((WIDE, c), (WIDE, HIGH - c)), ((WIDE - c, HIGH), (c, HIGH)), ((0, HIGH - c), (0, c))):
            s.edge([a, b])
        if c:
            for x, z, start in ((WIDE - c, c, -90), (WIDE - c, HIGH - c, 0), (c, HIGH - c, 90), (c, c, 180)):
                s.arc(*s.at(x, z), c * s.unit, start, start + 90)
            s.leader(c, HIGH - c, c, 135, -20, f"R{c}", c, kind="radius", drop=20)
        wide = {at: odd if odd and at == (72, 16) else HOLE for at in PLACES}
        for at, d in wide.items():
            s.hole(*at, d)
        s.leader(72, 44, HOLE / 2, 50, 30, note, HOLE, drop=60)
        for n, x in enumerate((18, 72, WIDE)):
            s.across((0, 0), (x, 0), -34 - 26 * n, str(x), x)
        for n, z in enumerate((16, 44, HIGH)):
            s.across((0, 0), (0, z), 34 + 26 * n, str(z), z)
        s.view(*SIDE)
        s.edge([(0, 0), (THICK, 0), (THICK, HIGH), (0, HIGH)], close=True)
        for (_, z), d in wide.items():
            dashed(s, *(((0, z + side * d / 2), (THICK, z + side * d / 2)) for side in (-1, 1)))
        s.across((0, 0), (THICK, 0), -34, str(THICK), THICK)
        for add in more:
            add(s)
        volume = WIDE * HIGH * THICK - sum(rod(d, THICK) for d in wide.values()) - (c * c * 4 - rod(2 * c, 1)) * THICK
        return s, {"volume_mm3": volume, "box_mm": [WIDE, THICK, HIGH]}
    return draw


def in_inches(*more):
    """3.75 x 2.5 x .5 inch with four holes of .25."""
    def draw():
        s = pen.Sheet(size=11, unit=pen.INCH)
        s.frame([("TITLE", "PLATE"), ("DIMENSIONS IN", "INCHES"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")], notes=("MADE UP. NO REAL PART.",))
        s.view(*FRONT)
        s.edge([(0, 0), (3.75, 0), (3.75, 2.5), (0, 2.5)], close=True)
        for x in (0.75, 2.75):
            for z in (0.625, 1.75):
                s.hole(x, z, 0.25)
        s.leader(2.75, 1.75, 0.125, 50, 30, f"{DIA}.250 THRU", 0.25, drop=60)
        for n, (x, words) in enumerate(((0.75, ".750"), (2.75, "2.750"), (3.75, "3.750"))):
            s.across((0, 0), (x, 0), -34 - 26 * n, words, x)
        for n, (z, words) in enumerate(((0.625, ".625"), (1.75, "1.750"), (2.5, "2.500"))):
            s.across((0, 0), (0, z), 34 + 26 * n, words, z)
        s.view(*SIDE)
        s.edge([(0, 0), (0.5, 0), (0.5, 2.5), (0, 2.5)], close=True)
        for z in (0.5, 0.75, 1.625, 1.875):
            dashed(s, ((0, z), (0.5, z)))
        s.across((0, 0), (0.5, 0), -34, ".500", 0.5)
        for add in more:
            add(s)
        return s, {"volume_mm3": (3.75 * 2.5 * 0.5 - 4 * rod(0.25, 0.5)) * INCH**3, "box_mm": [3.75 * INCH, 0.5 * INCH, 2.5 * INCH]}
    return draw


COUNTED = f"4X {DIA}{HOLE} THRU"
# What it is, the sheet, what has to come out, and a number that the report has to name.
CASES = {
    "alone": ("no number too many", plate(), "marked", None),
    "beside": ("a number beside the view", plate(spare("53")), "marked", "53"),
    "counted": ("the same, and the note counts the holes", plate(spare("53"), note=COUNTED), "right", "53"),
    "in-a-list": ("the 1. of a list of notes", plate(plain((40, 560, "1. BREAK SHARP EDGES"))), "marked", None),
    "in-the-block": ("a 1 in the title block", plate(rows=[("SHEET", "1")]), "marked", None),
    "corners": ("one radius for four corners", plate(spare("53"), note=COUNTED, corner=8), "marked", "53"),
    "corners-and-holes": ("one radius for four corners, one diameter for four holes", plate(spare("53"), corner=8), "marked", "53"),
    "between": ("a number inside of the view, far from each hole", plate(spare("53", 285, 310)), "marked", "53"),
    "three": ("three such numbers", plate(spare("53"), spare("31", 300), spare("77", 370)), "marked", "31"),
    "small": ("a number much smaller than the holes", plate(spare("2")), "marked", "2"),
    "half": ("the sheet is 1:2", plate(spare("53"), scale=0.5), "marked", "53"),
    "inches": ("the sheet is in inches", in_inches(spare("2.125")), "marked", "2.125"),
    "zones": ("numbers and letters along the frame", plate(zones=True), "marked", None),
    "near": ("the size of one hole stands beside it, without a line", plate(at_hole("8")), "question", "8"),
    "near-and-beside": ("the same, and a number beside the view before it", plate(spare("53"), at_hole("8")), "question", "8"),
    "fits": ("a number far off that is about as large as the holes are drawn", plate(spare("6.5")), "question", "6.5"),
    "signed": ("a diameter without a line", plate(spare(f"{DIA}9")), "question", None),
    # Only the three others are equal. The wider one is measured, with a mark of its own.
    "odd-alone": ("one hole is drawn wider and has no size, and there is no number too many", plate(odd=8), "marked", None),
    "odd": ("one hole is drawn wider and has no size", plate(spare("53"), odd=8), "marked", "53"),
    "odd-near": ("the same, and its size stands beside it, without a line", plate(at_hole("8", (72, 16)), odd=8), "question", "8"),
    "no-scale": ("the sheet is not to scale", plate(spare("53"), plain((40, 560, "DO NOT SCALE DRAWING"))), "question", None),
}


def main():
    ask = argparse.ArgumentParser(description="Opens plates with a number that found no use, and compares what comes with the answer worked out before.")
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("scratch", type=pathlib.Path)
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--only", nargs="+", choices=CASES, default=list(CASES), metavar="CASE")
    said = ask.parse_args()
    scratch = said.scratch.resolve()
    scratch.mkdir(parents=True, exist_ok=True)
    host, red = Importer(said.cli, said.package.resolve(), scratch / "host"), []
    for name in said.only:
        about, draw, right, number = CASES[name]
        s, truth = draw()
        path = scratch / f"{name}.pdf"
        path.write_bytes(s.pdf())
        now, lines = one(host, path, truth)
        named = number is None or any(f'"{number}"' in line for line in lines)
        print(f"{name}: {now}, and {right} is right. {about}")
        if now != right or not named:
            red.append((name, f"{AGAIN} --only {name}", now == "wrong"))
            print("\n".join(f"    {line}" for line in [*([] if named else [f"the report does not name {number}"]), *lines]))
    print(f"\n{len(said.only) - len(red)} of {len(said.only)} sheets give what is right")
    told(len(said.only), red)
    if red:
        sys.exit(f"not right: {', '.join(name for name, *_ in red)}")


if __name__ == "__main__":
    main()
