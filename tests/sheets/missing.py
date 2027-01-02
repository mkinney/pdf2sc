"""Sheets on which one size is missing and the lines show it, or on which a size is written in a way that was not read (#469): one form each.

python3 -I tests/sheets/missing.py <part>-<unit>-<how> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/missing.py --list                                           the sheets, and what has to come out

A plate with round corners and two holes, a turned part with a collar and a bore, a turned part with a tapped hole, and a block with two
chamfers. The shapes and the sizes are our own; the drills are those of tapped.py. Original code, no packages.
"""

import math
import pathlib
import sys
from dataclasses import dataclass, replace

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import laid  # noqa: E402
import tapped  # noqa: E402
from areas import Block  # noqa: E402
from drawn import View  # noqa: E402
from levels import Seen  # noqa: E402
from paper import CAP, around  # noqa: E402
from parts import Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402

# The plate: long, deep, high, the radius of its corners, and its two holes (diameter, x, y).
PLATE = {"mm": (90, 60, 12, 10, (14, 30, 24), (8, 68, 41)), "inch": (3.5, 2.25, 0.5, 0.375, (0.5, 1.25, 1), (0.25, 2.75, 1.5))}
# The turned part: collar and body (diameter, length), and its bore.
TURNED = {"mm": ((44, 16), (28, 46), 12), "inch": ((1.75, 0.625), (1.125, 1.75), 0.5)}
BLOCK = {"mm": (70, 30, 40, 5), "inch": (2.75, 1.25, 1.5, 0.25)}  # long, deep, high, the legs of its chamfers
APART = {"mm": 0.2, "inch": 0.01}  # from the lower limit of a size to the upper one


@dataclass(frozen=True)
class Blank(Long):
    """A dimension line whose number is not there."""


@dataclass(frozen=True)
class Limits(Long):
    """A size with two limits, one over the other. `said`: the upper one, which the part has."""
    apart: float = 0


@dataclass(frozen=True)
class Words:
    """A note at the middle of a slanted edge, with its rows."""
    view: str
    at: tuple
    text: str
    value: float
    way: str = "right"


@dataclass(frozen=True)
class How:
    about: str
    comes: str  # "mark": the part, and a mark; "part": the part; "question"; "named": a question, or the part and a mark that names the words
    gone: tuple = ()  # the names of the sizes that are not there
    blank: str = ""  # the name of a size whose number is not there
    drawn: float | None = None  # so many times APART the line of the size with two limits is from the upper one
    off: bool = False  # a plain size that is not what its line says
    words: str = ""  # a note for the sheet; {high}: how high the plate is
    material: str = "STEEL"  # the same for its field


HOWS = {
    "plate": {
        "round": How("the diameter of one hole is missing", "mark", ("small",)),
        "place": How("the place of one hole is missing", "mark", ("x",)),
        "corner": How("the radius of the round corners is missing", "mark", ("corner",)),
        "lost": How("the place of one hole has a line and no number", "mark", blank="x"),
        "other": How("the view from the front has no size, and lines up with the one from above", "mark", ("high",)),
        "other-noted": How("the view from the front has no size, and a note says the thickness by a letter", "question", ("high",), words="T = {high:g}"),
        "other-field": How("the view from the front has no size, and the field MATERIAL says the thickness with more words", "question", ("high",), material="{high:g} PLATE HOT ROLLED"),
        "forbidden": How("the diameter of one hole is missing, and the sheet is not to scale", "question", ("small",), words="NOT TO SCALE"),
        "other-forbidden": How("the view from the front has no size, and the sheet is not to scale", "question", ("high",), words="NOT TO SCALE"),
    },
    "turned": {
        "across": How("one outer diameter is missing", "mark", ("collar",)),
        "long": How("the length of the collar is missing", "mark", ("one",)),
        "upper": How("one diameter is missing, and a size is drawn at its upper limit", "mark", ("collar",), drawn=0),
        "lower": How("one diameter is missing, and a size is drawn at its lower limit", "mark", ("collar",), drawn=-1),
        "plain": How("one diameter is missing, and a size is drawn at the plain size above both limits", "mark", ("collar",), drawn=1),
        "beyond": How("one diameter is missing, and a size is drawn far from its limits", "question", ("collar",), drawn=8),
        "off": How("one diameter is missing, and a plain size does not fit its line", "question", ("collar",), drawn=-1, off=True),
    },
    "shoulder": {"point": How("the drill of a thread ends at the shoulder of the part, and then comes its point", "mark")},
    "chamfer": {"angle": How("the angle of a note about a chamfer has decimals", "part")},
}
SHEETS = {f"{part}-{unit}-{how}": (part, unit, how) for part in HOWS for how in HOWS[part] for unit in ("mm", "inch")}
# Words about the stock, in no order that a list of words would know. The plate is 12 mm or 1/2 inch thick, and has no size that says so.
STOCK = {
    "right": {"mm": "12 PLATE HOT ROLLED", "inch": "1/2 PLATE HOT ROLLED"}, "wrong": {"mm": "10 PLATE HOT ROLLED", "inch": "3/8 PLATE HOT ROLLED"},
    "steel": {"mm": "10 STEEL HOT ROLLED"}, "unit": {"mm": "10 MM STEEL HOT ROLLED"}, "behind": {"mm": "HOT ROLLED 10"}, "flat": {"mm": "10 FLAT BAR"},
    "from": {"inch": "MAKE FROM 3/8 PLATE, HOT ROLLED"}, "short": {"inch": "3/8 HRS"}}
# More that only a note says: what the reader takes for a finish and the like, and a number behind letter 120.
LONG = "MATERIAL SHALL BE HOT ROLLED, CERTIFIED PER THE PURCHASE ORDER, FREE OF SCALE AND RUST, AND STORED INDOORS BEFORE ANY WORK BEGINS, "
NOTES = {
    "anneal": {"inch": "ANNEAL 3/8 HRS"}, "case": {"inch": "CASE HARDEN 3/8 HRS"}, "zinc": {"inch": "3/8 HRS, ZINC .0002"}, "finish": {"mm": "FINISH 10 HRS"},
    "bar": {"mm": "10 BAR"}, "longthk": {"mm": LONG + "10 THK"}, "longplate": {"mm": LONG + "10 PLATE"}, "longhrs": {"mm": LONG + "10 HRS"}}
# {the sheet: its words}, in the field MATERIAL and as a note.
NAMED = {f"plate-{unit}-{where}-{which}": text for which, both in STOCK.items() for unit, text in both.items() for where in ("field", "note")}
NAMED |= {f"plate-{unit}-note-{which}": text for which, both in NOTES.items() for unit, text in both.items()}


def form(name):
    """(the kind of its part, its unit, how it is drawn)"""
    if name not in NAMED:
        kind, unit, which = SHEETS[name]
        return kind, unit, HOWS[kind][which]
    kind, unit, where, _ = name.split("-")
    words = {"material": NAMED[name]} if where == "field" else {"words": NAMED[name]}
    return kind, unit, How(f"no size says the thickness, and the sheet says {NAMED[name]}", "named", ("high",), **words)


def about(name):
    how = form(name)[2]
    return f"{how.about}: {'a question, or a mark that names it' if how.comes == 'named' else f'a {how.comes}'}"


def left(sizes, how):
    """The sizes of the sheet, by their names, without what is missing."""
    def blank(one):
        return Blank(one.view, one.a, one.b, one.side, one.row)

    return tuple(blank(one) if name == how.blank else one for name, one in sizes.items() if name not in how.gone)


def plate(unit, how):
    long, deep, high, r, (big, x, y), (small, u, v) = PLATE[unit]
    first, second = Rod(2, (x, y), big, 0, high), Rod(2, (u, v), small, 0, high)
    sizes = {
        "long": Long("above", (0, 0, 0), (long, 0, 0), "below", 2), "deep": Long("above", (0, 0, 0), (0, deep, 0), "left", 1),
        "first": Long("above", (0, 0, 0), (x, y, 0), "below"), "y": Long("above", (0, 0, 0), (x, y, 0), "left"),
        "x": Long("above", (0, 0, 0), (u, v, 0), "below", 1), "v": Long("above", (long, 0, 0), (u, v, 0), "right"),
        "high": Long("front", (0, 0, 0), (0, 0, high), "left"),
        "big": Round("above", first, "left", through=True), "small": Round("above", second, "right", through=True)}
    return Part("PLATE", unit, how.material.format(high=high), ("front", "above"), (Block((0, 0, 0), (long, deep, high), r=r),), (first, second), left(sizes, how))


def turned(unit, how, is_drawn=False):
    """`is_drawn`: as the sheet draws it, where the size with two limits has another length than the part."""
    (big, one), (small, two), d = TURNED[unit]
    r, limits = big / 2, how.drawn is not None
    said = two
    two += how.drawn * APART[unit] if limits and is_drawn else 0
    whole = one + two
    bore = Rod(0, (r, r), d, 0, whole)
    # The length of the body has the limits. Without them the whole length stands there, so that the collar has none when it is missing.
    second = Long("front", (0, 0, 0), (whole, 0, r - small / 2), "below", 1)
    if limits:
        second = Limits("front", (one, 0, r - small / 2), (whole, 0, r - small / 2), "above", said=said, apart=APART[unit])
    sizes = {
        "one": Long("front", (0, 0, 0), (one, 0, 0), "below", said=1.25 * one if how.off else None),
        "collar": Long("front", (0, 0, 0), (0, 0, big), "left", round=True),
        "body": Long("front", (whole, 0, r - small / 2), (whole, 0, r + small / 2), "right", round=True),
        "bore": Round("side", bore, "right", through=True), "two": second}
    return Part("COLLAR", unit, "STEEL", ("front", "side"), (Rod(0, (r, r), big, 0, one), Rod(0, (r, r), small, one, whole)), (bore,), left(sizes, how))


def block(unit, how):
    long, deep, high, leg = BLOCK[unit]
    corners = (0, 0), (long, 0), (long, high - leg), (long - leg, high), (leg, high), (0, high - leg)
    size = f"{leg:g}" if unit == "mm" else f"{leg:.3f}".removeprefix("0")
    return Part("BLOCK", unit, "STEEL", ("front", "side"), (Bar(corners, deep),), (), (
        Long("front", (0, 0, 0), (long, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, high), "left"), Long("side", (0, 0, 0), (0, deep, 0), "below"),
        Words("front", (long - leg / 2, 0, high - leg / 2), f"{size} X 45.00\u00b0\n2 PLCS", leg)))


class Plate(Seen):
    """The view from above has the size of the round corners, when the sheet has it."""

    def __init__(self, s, part, name, asked, k, how):
        long, _, high, r, *_ = PLATE[part.unit]
        rounds = [((long - r, r, high), r, (1, -1), 4)] if name == "above" and "corner" not in how.gone else ()
        super().__init__(s, part, name, asked, k, rounds)

    def words(self, one):
        return "" if isinstance(one, Blank) else super().words(one)


class Lines(View):
    """A view with a size that has two limits, and with a note at a slanted edge."""

    def write(self, one, x, y, text, turn=0):
        if not isinstance(one, Limits):
            return super().write(one, x, y, text, turn)
        s, size, put = self.s, self.look["size"], None
        level = -0.62 * size if self.look["words"] == "gap" or self.along(one)[2] < 0 else 0
        # Both with the same decimals, as a CAD program writes them.
        for up, limit in ((level, one.said - one.apart), (level + 1.24 * size, one.said)):
            box = s.put(x, y + up, f"{limit:.1f}" if self.part.unit == "mm" else f"{limit:.3f}")
            put = around(put, box) if put else box
        return put, turn, None

    def round(self, one, rows, nth):
        if not isinstance(one, Words):
            return super().round(one, rows, nth)
        s, look, (x, y) = self.s, self.look, self.flat(one.at)
        bend = x + 26, y + 26
        s.line(x, y, *bend, look["thin"])
        s.line(*bend, bend[0] + 8, bend[1], look["thin"])
        s.tip(x, y, math.degrees(math.atan2(-1, -1)))
        for i, row in enumerate(one.text.split("\n")):
            put = s.put(bend[0] + 11, bend[1] - CAP / 2 * look["size"] - 1.3 * i * look["size"], row)
            s.is_size(row, one.value, "note", put, {"points": [s.shown(x, y)]}, count=2)


FORM = {unit: tapped.Form("turned", unit, False, "short", True, comes="mark") for unit in PLATE}


class Shoulder(tapped.Hole):
    """A blind hole whose drill ends where the collar does; its point goes on into the collar."""

    def __init__(self, unit):
        s = tapped.SIZES[unit]
        super().__init__(FORM[unit], replace(s, drilled=s.turned[1][1]))


class Tapped(tapped.Tapped):
    def holes(self):
        return [Shoulder(self.form.unit)]


def shoulder(unit):
    """(the part as it is drawn, the part as it is)"""
    with_sizes, _ = tapped.parts_of(FORM[unit])
    hole = Shoulder(unit)
    sizes = tuple(replace(one, rod=hole.rods()[0]) if hasattr(one, "rod") else one for one in with_sizes.sizes)
    return tuple(replace(with_sizes, cuts=tuple(cuts), sizes=sizes) for cuts in (hole.rods(), hole.rods() + hole.point()))


def made(kind, unit, how):
    """(the part as it is drawn, the part as it is, what makes a view of it)"""
    if kind == "plate":
        part = plate(unit, how)
        return part, part, lambda on, n, asked, k: Plate(on, part, n, asked, k, how)
    if kind == "shoulder":
        drawn, true = shoulder(unit)
        return drawn, true, lambda on, n, asked, k: Tapped(on, drawn, n, asked, k, FORM[unit])
    drawn, true = (turned(unit, how, True), turned(unit, how)) if kind == "turned" else (block(unit, how),) * 2
    return drawn, true, lambda on, n, asked, k: Lines(on, drawn, n, asked, k)


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    (kind, unit, how), luck = form(name), Luck(f"missing/{name}/{seed}")
    look = looks("tidy", luck)
    if kind == "shoulder":
        look["angle"] = "third"  # as tapped.py draws it: the mouth of the hole is at the right
    part, true, view = made(kind, unit, how)
    s = laid.sheet(part, look, luck, {"missing": name, "seed": seed, "comes": how.comes}, view)
    if how.words:
        words = how.words.format(high=PLATE[unit][2])
        s.is_other("note", s.put(40, s.height - 50, words), words)
    truth = true.truth()
    if how.comes != "part":
        truth["must_ask"] = how.about
    if kind == "shoulder":
        truth["threads_mm"] = [round(tapped.SIZES[unit].outside * (25.4 if unit == "inch" else 1), 9)]
    return s, truth


def write(out, name, seed=0):
    return laid.save(out, f"missing-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    laid.main("Makes one made-up test sheet on which one size is missing.", {n: about(n) for n in [*SHEETS, *NAMED]}, write)
