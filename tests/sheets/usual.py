"""Sheets in inches, and the same in mm, that do not name their projection, and whose lines fit both (#636): an inch sheet is built as third
angle, as usual in the US, and says so. Where the lines prove one of the two, that one is built.

python3 -I tests/sheets/usual.py <shape>-<unit>-<how> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/usual.py --list                                            the sheets, and what has to come out

Even seeds are drawn in third angle, odd ones in first. The parts are made up, simple shapes with sizes of our own. Original code, no packages.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import laid  # noqa: E402
import title  # noqa: E402
from drawn import View  # noqa: E402
from eitherway import block  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402


def sized(unit, *inches):
    """The sizes in the unit of the sheet; in mm they are round numbers near to those in inches."""
    return inches if unit == "inch" else tuple(float(round(n * INCH)) for n in inches)


def box(wide, high):
    return (0, 0), (wide, 0), (wide, high), (0, high)


def drilled(unit):
    """A block with a hole from above, beside the middle both ways. Turned over it is its own mirror image, and that is not seen today."""
    wide, deep, high, x, y, d = sized(unit, 2.5, 1.75, 1, 0.75, 0.625, 0.375)
    hole = Rod(2, (x, y), d, 0, high)
    return Part("DRILLED BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(box(wide, high), deep),), (hole,), block(
        wide, deep, high, Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"),
        Round("above", hole, "right", through=True)), "a block with a hole beside its middle")


def crossed(unit):
    """A block with a hole from above and one from the front that do not meet: its mirror image is another part, however it is turned."""
    wide, deep, high, x, y, d, x2, z2, d2 = sized(unit, 2.5, 1.75, 1.25, 0.75, 0.625, 0.375, 1.75, 0.5, 0.25)
    down, back = Rod(2, (x, y), d, 0, high), Rod(1, (x2, z2), d2, 0, deep)
    return Part("CROSS DRILLED BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(box(wide, high), deep),), (down, back), block(
        wide, deep, high, Long("front", (wide, 0, 0), (x2, 0, z2), "right"), Long("front", (wide, 0, high), (x2, 0, z2), "above"),
        Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"),
        Round("front", back, "left", through=True), Round("above", down, "right", through=True)), "a block with two holes that do not meet")


def flat(unit):
    """A plate that lies: from the front only its edge is seen, and its two unequal holes from above. Turned over it is its own mirror image."""
    wide, deep, high, x, y, d, x2, y2, d2 = sized(unit, 4, 2.5, 0.375, 0.75, 0.625, 0.5, 2.75, 1.625, 0.25)
    one, two = Rod(2, (x, y), d, 0, high), Rod(2, (x2, y2), d2, 0, high)
    return Part("FLAT PLATE", unit, "ALUMINUM", ("front", "above"), (Bar(box(wide, high), deep),), (one, two), (
        Long("front", (0, 0, 0), (wide, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, high), "left"),
        Long("above", (0, 0, 0), (0, deep, 0), "right"), Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x2, y2, 0), "below", 1),
        Long("above", (0, 0, 0), (x, y, 0), "left"), Long("above", (0, 0, 0), (x2, y2, 0), "left", 1),
        Round("above", one, "left", through=True), Round("above", two, "right", through=True)), "a plate with two holes, seen from above")


def disc(unit):
    """A turned disc with a bore and two unequal holes beside it. Turned over it is its own mirror image, and that is not seen today."""
    wide, long, bore, u, v, d, d2 = sized(unit, 3, 0.5, 0.75, 1, 0.875, 0.375, 0.25)
    r = wide / 2
    body, middle, one, two = Rod(0, (r, r), wide, 0, long), Rod(0, (r, r), bore, 0, long), Rod(0, (r + u, r), d, 0, long), Rod(0, (r, r + v), d2, 0, long)
    return Part("DISC", unit, "STEEL", ("front", "side"), (body,), (middle, one, two), (
        Long("front", (0, 0, 0), (long, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, wide), "left", round=True),
        Long("side", (0, r, r), (0, r + u, r), "below"), Long("side", (0, r, r), (0, r, r + v), "left"),
        Round("side", middle, "left", through=True), Round("side", one, "right", through=True), Round("side", two, "right", through=True)),
                "a turned disc with two unequal holes beside its bore")


def grooved(unit):
    """A block with a groove along its right side: from the side its edges are seen or hidden, and that proves the projection."""
    wide, deep, high, low, up, into, x, y, d = sized(unit, 2.5, 1.75, 1.5, 0.5, 1, 0.375, 0.75, 0.625, 0.375)
    corners = (0, 0), (wide, 0), (wide, low), (wide - into, low), (wide - into, up), (wide, up), (wide, high), (0, high)
    hole = Rod(2, (x, y), d, 0, high)
    return Part("GROOVED BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(corners, deep),), (hole,), block(
        wide, deep, high, Long("front", (wide, 0, 0), (wide - into, 0, low), "right"), Long("front", (wide - into, 0, low), (wide - into, 0, up), "right", 1),
        Long("front", (wide - into, 0, up), (wide, 0, up), "above"), Long("above", (0, 0, 0), (x, y, 0), "below"),
        Long("above", (0, 0, 0), (x, y, 0), "left"), Round("above", hole, "right", through=True)), "a block with a groove on one side")


SHAPES = {"drilled": drilled, "crossed": crossed, "flat": flat, "disc": disc, "grooved": grooved}
# These need no projection to be assumed: the lines of the one fit only one, and the other is its own mirror image, turned over.
SETTLED = "grooved", "flat"
HOWS = {
    "silent": "no word and no sign names the projection",
    "other": "the same, and the view from the side is the one from the other side",
    "both": "the sheet names the first and the third angle",
    "signs": "the signs of the first and the third angle stand one over the other, without a word",
    "row": "both signs side by side, as in a form, and none is ticked",
    "word": "a word names the projection",
    "sign": "the sign names the projection",
}
# Where the two signs stand: on each such sheet both, and so neither counts.
SIGNS = {"signs": ((40, 770), (40, 735)), "row": ((40, 770), (110, 770))}
SHEETS = {f"{shape}-{unit}-{how}": (shape, unit, how) for shape in SHAPES for unit in ("inch", "mm") for how in HOWS
          if (how == "silent" or shape == "drilled" or shape == "crossed" and how == "other") and not (unit == "mm" and how in ("word", "sign", *SIGNS))}


def comes(name):
    """part: the right one. marked: a part with "check this" at its projection, which is the wrong one when the sheet is in first angle.
    question: the one about the projection."""
    shape, unit, how = SHEETS[name]
    if how in ("word", "sign") or shape in SETTLED:
        return "part"
    return "marked" if unit == "inch" and how != "both" and how not in SIGNS else "question"


def about(name):
    shape, unit, how = SHEETS[name]
    return f"{SHAPES[shape](unit).about}: {HOWS[how]}: {comes(name)}"


def asks(name):
    """Whether the question is the one about the projection."""
    return comes(name) == "question"


def may_be_wrong(name, seed):
    """A sheet in first angle that nothing on it proves: another part, and it has to be marked."""
    return comes(name) == "marked" and seed % 2 == 1


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    shape, unit, how = SHEETS[name]
    luck, part = Luck(f"usual/{name}/{seed}"), SHAPES[shape](unit)
    look = looks("tidy", luck)
    look |= {"angle": ("third", "first")[seed % 2], "names_angle": how == "word", "angle_symbol": how == "sign"}
    off = None
    if how == "other":
        # The view from the left stands at the left in third angle, and the one from the right there in first. laid.py sets it to the right.
        seen = "left" if seed % 2 == 0 else "right"
        part = Part(**{**vars(part), "views": tuple(seen if v == "side" else v for v in part.views),
                       "sizes": tuple(type(one)(**{**vars(one), "view": seen}) if one.view == "side" else one for one in part.sizes)})
        off = {seen: (-500, 0)}
    s = laid.sheet(part, look, luck, {"usual": name, "seed": seed, "comes": comes(name)},
                   lambda on, n, asked, k: View(on, part, n, asked, k), off=off)
    if how == "both":
        for i, words in enumerate(("FIRST ANGLE PROJECTION", "THIRD ANGLE PROJECTION")):
            s.is_other("note", s.put(40, 780 - 14 * i, words), words)
    for (x, y), angle in zip(SIGNS.get(how, ()), ("first", "third")):
        s.is_other("projection symbol", title.symbol(s, x, y, 16, angle), means=angle)
    if how not in ("word", "sign"):
        s.labels["projection"] = None
    truth = part.truth()
    if asks(name):
        truth["must_ask"] = "the projection"
    return s, truth


def write(out, name, seed=0):
    return laid.save(out, f"usual-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    laid.main("Makes one made-up test sheet whose lines fit both projections.", {n: about(n) for n in SHEETS}, write)
