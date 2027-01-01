"""Draws the sheets of tests/unit (#187): a made-up plate that does not name its unit, or on which no size is found, and one for the
usual ways to write a size. truth.json has for each its volume and box by school arithmetic, or nothing when no part may come from
it. `times`: too little says the unit, and the guess, which is marked, makes the part so many times as large as it is. The reason stands in plugin/importer/tests/samples.json. Original code, no packages; it draws with tests/drawings/pen.py.
Usage: python3 -I tests/unit/make.py [folder]
"""

import importlib.util
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("pen", HERE.parent / "drawings/pen.py")
pen = importlib.util.module_from_spec(spec)
spec.loader.exec_module(pen)

DIA, PM = "\u00d8", "\u00b1"
MM, INCH = 1.0, 25.4


class Plate:
    """A plate with four holes, in its own unit: long, wide, thick, the hole, and how far the holes are from the edges."""

    def __init__(self, unit, long, wide, thick, hole, edge):
        self.unit, self.long, self.wide, self.thick, self.hole, self.edge = unit, long, wide, thick, hole, edge

    def truth(self):
        volume = self.thick * (self.long * self.wide - 4 * math.pi / 4 * self.hole**2)
        return {"volume_mm3": volume * self.unit**3, "box_mm": [n * self.unit for n in (self.long, self.wide, self.thick)]}


METRIC, THIN = Plate(MM, 100, 60, 8, 7, 15), Plate(INCH, 4, 2.5, 0.375, 0.25, 0.5)
LARGE = Plate(INCH, 100, 60, 10, 12, 15)
DECIMAL = {4: "4.000", 2.5: "2.500", 0.375: ".375", 0.25: ".250", 0.5: ".500", 3: "3.000", 1.5: "1.500"}
ZERO_FIRST = {**DECIMAL, 0.375: "0.375", 0.25: "0.250", 0.5: "0.500"}
FRACTION = {4: "4", 2.5: "2\u00bd", 0.375: "3/8", 0.25: "\u00bc", 0.5: "\u00bd", 3: "3", 1.5: "1 1/2"}
# Four digits after the point or none say something about the unit. Two do not.
NEUTRAL = {4: "4.00", 2.5: "2.50", 0.375: "0.38", 0.25: "0.25", 0.5: "0.50", 3: "3.00", 1.5: "1.50"}
SMALL = Plate(MM, 4, 2.5, 0.375, 0.25, 0.5)  # the numbers of THIN, in mm
UNEVEN = Plate(MM, 100.25, 60.75, 8.25, 7.25, 15.25)
ROUNDED = Plate(INCH, 4, 2.5, 0.38, 0.25, 0.5)  # as its numbers say it
ZEROS = Plate(INCH, 8, 6, 1.5, 1.25, 1.75)
HALF = Plate(INCH, 4, 2.5, 0.5, 0.25, 0.5)  # right with two digits too
MM2, MM3 = ({n: f"{n:.{digits}f}" for n in (100, 60, 8, 7, 15, 70, 30)} for digits in (2, 3))


def draw(part, words=None, on_paper=None, rows=(), notes=(), limits=False, **look):
    """`words`: how a number is written; `on_paper`: points for one unit of the part."""
    s = pen.Sheet(unit=on_paper or part.unit * pen.MM, size=11, **look)
    say = lambda n: (words or {}).get(n, f"{n:g}")
    long, wide, thick, hole, edge = part.long, part.wide, part.thick, part.hole, part.edge
    holes = [(x, y) for x in (edge, long - edge) for y in (edge, wide - edge)]
    s.view(170, 260)
    s.edge([(0, 0), (long, 0), (long, wide), (0, wide)], close=True)
    for x, y in holes:
        s.hole(x, y, hole)
    s.across((0, 0), (edge, 0), -34, say(edge), edge)
    s.across((edge, 0), (long - edge, 0), -34, say(long - 2 * edge), long - 2 * edge)
    if limits:  # two limits above each other, and a tolerance above and below
        s.across((0, 0), (long, 0), -64, "", long, stack=("4.000", "3.990"))
        s.across((0, 0), (0, wide), 64, say(wide), wide, stack=("+.005", "-.005"))
    else:
        s.across((0, 0), (long, 0), -64, say(long), long)
        s.across((0, 0), (0, wide), 64, say(wide), wide)
    s.across((0, 0), (0, edge), 34, say(edge), edge)
    s.across((0, edge), (0, wide - edge), 34, say(wide - 2 * edge), wide - 2 * edge)
    s.leader(edge, wide - edge, hole / 2, 60, 24, f"4X {DIA}{say(hole)} THRU", hole, count=4, drop=88)
    s.view(590, 260)
    s.edge([(0, 0), (thick, 0), (thick, wide), (0, wide)], close=True)
    for y in (edge, wide - edge):
        for side in (y - hole / 2, y + hole / 2):
            s.edge([(0, side), (thick, side)], width=0.35, dash="4 2")
    s.across((0, wide), (thick, wide), 34, say(thick), thick)
    s.frame([("TITLE", "PLATE"), ("MATERIAL", "STEEL"), *rows, ("PROJECTION", "THIRD ANGLE")], notes=notes)
    return s


# The digits as strokes, on a grid of 2 x 4: left and right, from the line up.
STROKES = {"0": "00 20 24 04 00", "1": "03 14 10", "2": "04 24 22 02 00 20", "3": "04 24 20 00", "4": "04 02 22 24 20", "5": "24 04 02 22 20 00",
           "6": "24 04 00 20 22 02", "7": "04 24 10", "8": "00 20 24 04 00 02 22", "9": "20 24 04 02 22"}


def lettered(s, filled=False, but=None):
    """Every text of the sheet as lines, or as filled shapes, one for each letter. Letters that are no digits become a digit too: only
    how they look counts here, not what they say. `but`: this one stays a text."""
    plain = s.text

    def text(x, y, words, size=None, turn=0):
        if words == but:
            plain(x, y, words, size, turn)
            return
        size = size or s.size
        s.last = (x, y, turn, s.wide(words, size))
        cos, sin = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        for i, c in enumerate(words):
            if c in " .,":
                continue
            grid = [(int(p[0]) * 0.22, int(p[1]) * 0.175) for p in STROKES.get(c, STROKES[str(ord(c) % 10)]).split()]
            if filled:  # there and back beside itself
                grid += [(u + 0.07, v + 0.07) for u, v in reversed(grid)]
            on = [((i * 0.62 + u) * size, v * size) for u, v in grid]
            on = [(x + u * cos - v * sin, y + u * sin + v * cos) for u, v in on]
            path = " ".join(f"{u:.3f} {v:.3f} {'l' if k else 'm'}" for k, (u, v) in enumerate(on))
            s.out.append(f"{path} h f" if filled else f"0.5 w [] 0 d {path} S")
    s.text = text
    return s


def drawn(filled, but=None):
    kept = pen.Sheet.__init__

    def init(self, *a, **k):
        kept(self, *a, **k)
        lettered(self, filled, but)
    pen.Sheet.__init__ = init
    try:
        return draw(METRIC, rows=[("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1")])
    finally:
        pen.Sheet.__init__ = kept


def scan():
    """One gray picture over the sheet, and the frame that a program drew around it."""
    s = pen.Sheet()
    s.frame([], title=False)
    s.out.append("q 760 0 0 510 41 42 cm BI /W 2 /H 2 /CS /G /BPC 8 /F /AHx ID f0e0e0f0> EI Q")
    return s


def with_threads(part, words, head):
    """Beside the plate a table of threads for the mating part, with the word for a unit over its second column."""
    s = draw(part, words, **SMALLER)
    x, y, wide, step = 420, 470, 60, 16
    for i in range(4):
        s.line(x, y - i * step, x + 2 * wide, y - i * step, 0.5)
    for i in range(3):
        s.line(x + i * wide, y, x + i * wide, y - 3 * step, 0.5)
    for i, row in enumerate((("BOLT", head), ("A", "M6"), ("B", "M8"))):
        for k, text in enumerate(row):
            s.text(x + k * wide + 5, y - (i + 1) * step + 4, text, 8)
    return s


def note_as_lines():
    """All sizes are texts, and a note is drawn as lines (#50)."""
    s = draw(METRIC, rows=[("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1")])
    lettered(s).text(170, 130, "BREAK ALL EDGES 0.5")
    return s


def tolerance_as_lines():
    """All sizes are texts, and behind the 100 stands something that is drawn as lines: its tolerance, for all that a reader knows (#50)."""
    s = draw(METRIC, rows=[("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1")])
    lettered(s).text(326, 199, "205")
    return s


def bevel_against_lines():
    """The angle of a bevel lies along its lines, and its lengths say 36.87 degrees. Its tolerance is drawn as lines (#50)."""
    s = pen.Sheet(unit=pen.MM, size=11)
    s.view(170, 260)
    s.edge([(0, 0), (100, 0), (100, 45), (80, 60), (0, 60)], close=True)
    s.across((0, 0), (100, 0), -64, "100", 100)
    s.across((0, 0), (0, 60), 64, "60", 60)
    s.across((80, 60), (100, 60), 60, "20", 20)
    s.across((100, 60), (100, 45), 80, "15", 15)
    s.corner(80, 60, -36.87, 0, 40, "37.3\u00b0", 37.3)
    x, y = s.at(80, 60)
    s.view(590, 260)
    s.edge([(0, 0), (8, 0), (8, 60), (0, 60)], close=True)
    s.edge([(0, 45), (8, 45)])
    s.across((0, 60), (8, 60), 34, "8", 8)
    s.frame([("TITLE", "BEVEL"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")])
    lettered(s).text(x + 74, y - 22.5, "205")
    return s


def in_a_book():
    """The drawing is one gray picture among real words, as on a page of a book (#50)."""
    s = pen.Sheet()
    s.text(250, 180, "FIG. 4. A PLATE WITH FOUR HOLES")
    s.text(415, 40, "17")
    s.line(60, 550, 782, 550)  # over the text, as books have it
    s.out.append("q 360 0 0 260 240 210 cm BI /W 2 /H 2 /CS /G /BPC 8 /F /AHx ID f0e0e0f0> EI Q")
    return s


def number_alone():
    """An outline without a size, and the number of the page (#50)."""
    s = pen.Sheet()
    s.view(240, 210)
    s.edge([(0, 0), (100, 0), (100, 60), (0, 60)], close=True)
    s.text(415, 40, "17")
    return s


def by_letters():
    """The sizes are letters, and a table on another sheet says what they are."""
    names = dict(zip((100, 60, 8, 7, 15, 70, 30), "ABCDEFG"))
    return draw(METRIC, names, rows=[("DIMENSIONS IN", "MILLIMETERS")], notes=("SIZES A TO G: SEE TABLE 4 ON SHEET 2",))


def on_its_side():
    """The page lies on its side in the file, and the file does not say so."""
    s = draw(METRIC, rows=[("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1")], rotate=90)
    whole = s.pdf
    s.pdf = lambda: whole().replace(b"/Rotate 90", b"          ")
    return s


SMALLER = {"printed": 0.94}  # to fit the paper: the lines then say nothing about the unit
LIMIT = [("TOLERANCES", f".XXX {PM}.005")]
# The name: the part or None, and the sheet.
SHEETS = {
    "inch-by-tolerance": (THIN, lambda: draw(THIN, DECIMAL, rows=LIMIT, **SMALLER)),
    "inch-by-fractions": (THIN, lambda: draw(THIN, FRACTION)),
    "inch-by-thread": (THIN, lambda: draw(THIN, DECIMAL, notes=("THREADS OF THE MATING PART: 1/4-20 UNC",), **SMALLER)),
    "mm-by-lines": (METRIC, lambda: draw(METRIC)),
    "mm-by-tolerance": (METRIC, lambda: draw(METRIC, rows=[("TOLERANCES", "ISO 2768-M")], **SMALLER)),
    "mm-by-title": (METRIC, lambda: draw(METRIC, rows=[("SCALE", "1:1")])),
    # Nothing but the title block says the unit.
    "mm-by-title-alone": (METRIC, lambda: draw(METRIC, MM2, rows=[("SCALE", "1:1")])),
    "inch-by-title-alone": (HALF, lambda: draw(HALF, NEUTRAL, rows=[("SCALE", "1:1")])),
    # One text points to the wrong unit: the guess is wrong, and marked (docs/decisions/311-sheet-facts.md, point 2).
    "mm-one-text-of-inches": (METRIC, lambda: draw(METRIC, MM2, rows=[("TOLERANCES", f"{PM}.005 IN")], **SMALLER), INCH),
    # But one size with its unit, and the lines of the others in inches at the scale of that size, say it (#301).
    "inch-one-size-in-mm": (HALF, lambda: draw(HALF, {**NEUTRAL, 4: f"101,6 mm {PM}0,1"}, **SMALLER)),
    "mm-three-decimals-inch-thread": (METRIC, lambda: draw(METRIC, MM3, notes=("THREADS OF THE MATING PART: 1/4-20 UNC",), **SMALLER), INCH),
    # Signs for both: a wrong unit would make these 25.4 times too large or too small.
    "inch-numbers-mm-lines": (None, lambda: draw(THIN, DECIMAL, 20 * pen.MM)),
    "mm-numbers-inch-lines": (LARGE, lambda: draw(LARGE, on_paper=pen.INCH / 25), 1 / INCH),
    "mm-numbers-usual-inch-lines": (None, lambda: draw(LARGE, on_paper=pen.INCH / 20)),
    "mm-numbers-inch-tolerance": (None, lambda: draw(METRIC, rows=LIMIT, **SMALLER)),
    "mm-numbers-inch-thread": (METRIC, lambda: draw(METRIC, notes=("THREADS OF THE MATING PART: 1/4-20 UNC",))),
    "mm-title-inch-tolerance": (None, lambda: draw(METRIC, rows=[*LIMIT, ("SCALE", "1:1")])),
    # The way in which the numbers are written says it alone: a guess, for who wants a part with guesses (#188).
    "one-sign": (METRIC, lambda: draw(METRIC, **SMALLER)),
    # Nothing says it, so it is taken in mm, marked.
    "no-sign": (ROUNDED, lambda: draw(ROUNDED, NEUTRAL, **SMALLER), 1 / INCH),
    # Nothing but zeros at the end: inches.
    "inch-zeros-at-the-end": (ZEROS, lambda: draw(ZEROS, {n: f"{n:.2f}" for n in (8, 6, 1.5, 1.25, 1.75, 4.5, 2.5)}, pen.INCH / 2, **SMALLER)),
    # What can be mm too, and one text that says it twice.
    "inch-weak-sign": (THIN, lambda: draw(THIN, ZERO_FIRST, **SMALLER)),
    "inch-weak-sign-at-its-scale": (THIN, lambda: draw(THIN, ZERO_FIRST)),
    "inch-one-text-twice": (THIN, lambda: draw(THIN, {**DECIMAL, 2.5: f"2.500 {PM}.005"}, **SMALLER)),
    # Its numbers and its lines fit mm only.
    "both-named": (METRIC, lambda: draw(METRIC, rows=[("DIMENSIONS IN", "INCHES")], notes=("ALL DIMENSIONS IN MILLIMETERS",))),
    # One word that stands alone names the unit, and the numbers or a tolerance speak for the other one
    # (docs/decisions/311-sheet-facts.md, "One word alone").
    "word-metric-over-threads": (THIN, lambda: with_threads(THIN, DECIMAL, "METRIC")),
    "word-metric-alone": (THIN, lambda: draw(THIN, DECIMAL, notes=("METRIC",), **SMALLER)),
    "word-inch-numbers-mm": (METRIC, lambda: draw(METRIC, notes=("INCH",), **SMALLER)),
    "word-mm-inch-tolerance": (METRIC, lambda: draw(METRIC, MM2, notes=("MM",), rows=LIMIT, **SMALLER)),
    # Nothing speaks against it: a thread is bought.
    "forms-word-alone": (METRIC, lambda: draw(METRIC, notes=("METRIC", "THREADS OF THE MATING PART: 1/4-20 UNC"), **SMALLER)),
    # In the title block with its label it is said for the sheet: it wins, and the numbers are told.
    "forms-stated-against-numbers": (SMALL, lambda: draw(SMALL, DECIMAL, pen.INCH, rows=[("DIMENSIONS IN", "MILLIMETERS")], **SMALLER)),
    # The title block states a unit, and its scale is that of the lines only in the other one (#421).
    "stated-inch-mm-lines": (METRIC, lambda: draw(METRIC, rows=[("DIMENSIONS ARE IN", "INCHES"), ("SCALE", "1:1")])),
    "stated-inch-mm-lines-half": (METRIC, lambda: draw(METRIC, MM2, pen.MM / 2, rows=[("DIMENSIONS ARE IN", "INCHES"), *LIMIT, ("SCALE", "1:2")])),
    "stated-mm-inch-lines": (HALF, lambda: draw(HALF, NEUTRAL, rows=[("DIMENSIONS ARE IN", "MILLIMETERS"), ("SCALE", "1:1")])),
    "stated-mm-inch-lines-half": (ZEROS, lambda: draw(ZEROS, {n: f"{n:.2f}" for n in (8, 6, 1.5, 1.25, 1.75, 4.5, 2.5)}, pen.INCH / 2,
                                                      rows=[("DIMENSIONS ARE IN", "MILLIMETERS"), ("SCALE", "1:2")])),
    # Really nothing: no whole number, none below one, no zero at the end.
    "no-sign-at-all": (UNEVEN, lambda: draw(UNEVEN, **SMALLER)),
    # No size is found.
    "scan": (None, scan),
    "letters-as-lines": (None, lambda: drawn(False)),
    "letters-as-shapes": (None, lambda: drawn(True)),
    "sizes-by-letters": (None, by_letters),
    "one-size-among-lines": (None, lambda: drawn(False, "100")),
    "bevel-against-lines": (None, bevel_against_lines),
    "picture-in-a-book": (None, in_a_book),
    "number-alone": (None, number_alone),
    # The usual ways to write a size: a point first, turned, limits above each other, fractions.
    "forms-decimal": (THIN, lambda: draw(THIN, DECIMAL, limits=True, rows=[("DIMENSIONS IN", "INCHES"), ("SCALE", "1:1")])),
    "forms-fractions": (THIN, lambda: draw(THIN, FRACTION, rows=[("DIMENSIONS IN", "INCHES"), ("SCALE", "1:1")])),
    "forms-on-its-side": (METRIC, on_its_side),
    "forms-note-as-lines": (METRIC, note_as_lines),
    "forms-tolerance-as-lines": (METRIC, tolerance_as_lines),
}


def main():
    out = pathlib.Path(sys.argv[1]) if len(sys.argv) > 1 else HERE
    out.mkdir(parents=True, exist_ok=True)
    truth = {}
    for name, (part, sheet, *times) in SHEETS.items():
        s = sheet()
        (out / f"{name}.pdf").write_bytes(s.pdf())
        truth[name] = part and {**part.truth(), "sizes_mm": [n["value"] * part.unit for n in s.sizes if n.get("value")]}
        if times:
            truth[name]["times"] = times[0]
    rows = ",\n".join(f" {json.dumps(name)}: {json.dumps(one)}" for name, one in truth.items())
    (out / "truth.json").write_text("{\n" + rows + "\n}\n", encoding="utf-8")


if __name__ == "__main__":
    main()
