"""Sheets that do not name their projection (#375): often only one of the two fits all full and dashed lines.

python3 -I tests/sheets/eitherway.py <shape>-<unit>-<how> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/eitherway.py --list                                            the sheets, and what has to come out

Even seeds are drawn in third angle, odd ones in first. The parts are made up, simple shapes with sizes of our own. Original code, no packages.
"""

import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import laid  # noqa: E402
from cuts import Cut, plane  # noqa: E402
from drawn import View  # noqa: E402
from meeting import Meets, across  # noqa: E402
from parts import Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402


def block(wide, deep, high, *more):
    return (Long("front", (0, 0, 0), (wide, 0, 0), "below", 1), Long("front", (0, 0, 0), (0, 0, high), "left", 1),
            Long("side", (0, 0, 0), (0, deep, 0), "below"), *more)


def groove(unit):
    """A block with a groove along its right side, and a blind hole in its front."""
    wide, deep, high, low, up, into, x, z, d, far = {"mm": (60, 40, 36, 12, 23, 8, 20, 24, 10, 15), "inch": (2.5, 1.5, 1.375, 0.5, 0.875, 0.375, 0.75, 0.875, 0.375, 0.625)}[unit]
    corners = (0, 0), (wide, 0), (wide, low), (wide - into, low), (wide - into, up), (wide, up), (wide, high), (0, high)
    hole = Rod(1, (x, z), d, 0, far)
    return Part("GROOVED BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(corners, deep),), (hole,), block(wide, deep, high,
        Long("front", (wide, 0, 0), (wide - into, 0, low), "right"), Long("front", (wide - into, 0, low), (wide - into, 0, up), "right", 1),
        Long("front", (wide - into, 0, up), (wide, 0, up), "above"),
        Long("front", (0, 0, 0), (x, 0, z), "below"), Long("front", (0, 0, 0), (x, 0, z), "left"), Round("front", hole, "left", deep=True)),
                "a block with a groove on one side")


def slanted(unit):
    """A block whose right end leans back, and a blind hole from above."""
    wide, deep, high, flat, low, x, y, d, far = {"mm": (64, 42, 30, 46, 12, 18, 14, 9, 13), "inch": (2.75, 1.75, 1.25, 2, 0.5, 0.75, 0.625, 0.375, 0.5)}[unit]
    hole = Rod(2, (x, y), d, high - far, high)
    return Part("SLANTED BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(((0, 0), (wide, 0), (wide, low), (flat, high), (0, high)), deep),), (hole,), block(
        wide, deep, high, Long("front", (0, 0, high), (flat, 0, high), "above"), Long("front", (wide, 0, 0), (wide, 0, low), "right"),
        Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"), Round("above", hole, "right", deep=True)),
                "a block with a slanted end")


def even(unit):
    """A block with a hole in its middle: the same from both sides, and from above and below."""
    wide, deep, high, d = {"mm": (56, 38, 24, 12), "inch": (2.25, 1.5, 1, 0.5)}[unit]
    hole = Rod(2, (wide / 2, deep / 2), d, 0, high)
    return Part("EVEN BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep),), (hole,), block(
        wide, deep, high, Long("above", (0, 0, 0), (wide / 2, deep / 2, 0), "below"), Long("above", (0, 0, 0), (wide / 2, deep / 2, 0), "left"),
        Round("above", hole, "right", through=True)), "a block that is the same from both sides")


def mirrored(unit):
    """A block with a hole nearer to its front: from the other side it is the mirror image, and no line says which one it is."""
    wide, deep, high, x, y, d = {"mm": (56, 38, 24, 18, 12, 10), "inch": (2.25, 1.5, 1, 0.75, 0.5, 0.375)}[unit]
    hole = Rod(2, (x, y), d, 0, high)
    return Part("DRILLED BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep),), (hole,), block(
        wide, deep, high, Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"),
        Round("above", hole, "right", through=True)), "a block that both projections make, each in another hand")


def beside(unit):
    """A block with two through holes that cross just beside its middle: the two readings are two parts that differ by less than 0.1 mm."""
    return across(unit, y={"mm": 20.04, "inch": 0.876}[unit])


def middle(unit):
    """The same with its holes in the middle: both readings are one part."""
    return across(unit, y={"mm": 20, "inch": 0.875}[unit])


def cut(unit):
    """A block that is low in its middle and has a step on the right only, the same from above and from below. The view from the side is cut
    through a hole beside the middle. In the other projection the other half lies behind the cut, and that one has no step."""
    wide, left, right, step, high, low, up, deep, x, y, d = {"mm": (70, 14, 40, 52, 48, 14, 7, 40, 27, 15, 10), "inch": (2.75, 0.5, 1.625, 2.125, 1.75, 0.5, 0.25, 1.5, 1, 0.625, 0.375)}[unit]
    half = (left, 0), (left, low), (right, low), (right, up), (step, up), (step, 0)
    corners = (0, 0), *half, (wide, 0), (wide, high), *((a, high - b) for a, b in reversed(half)), (0, high)
    hole = Rod(2, (x, y), d, low, high - low)
    return Part("SADDLE BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(corners, deep),), (hole,), (
        *(Long("front", (0, 0, 0), (a, 0, 0), "below", row) for row, a in enumerate((left, right, step, wide))), Long("front", (0, 0, 0), (0, 0, high), "left"),
        *(Long("front", (wide, 0, 0), (right, 0, b), "right", row) for row, b in enumerate((up, low, high - low, high - up))),
        Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"), Long("above", (0, 0, 0), (0, deep, 0), "left", 1),
        Round("above", hole, "right", through=True)), "a block whose view from the side is a section", ("side", x))


def saddle(unit):
    """A block with a stepped gap below and a hole down into it, nearer to its front: its mirror image is another part. The view from the
    side is a section through the hole."""
    wide, left, right, step, high, low, up, deep, x, y, d = 70, 14, 40, 52, 48, 14, 7, 40, 27, 15, 10
    corners = (0, 0), (left, 0), (left, low), (right, low), (right, up), (step, up), (step, 0), (wide, 0), (wide, high), (0, high)
    hole = Rod(2, (x, y), d, low, high)
    return Part("STEPPED BLOCK", unit, "STEEL", ("front", "side", "above"), (Bar(corners, deep),), (hole,), (
        *(Long("front", (0, 0, 0), (a, 0, 0), "below", row) for row, a in enumerate((left, right, step, wide))), Long("front", (0, 0, 0), (0, 0, high), "left"),
        *(Long("front", (wide, 0, 0), (right, 0, b), "right", row) for row, b in enumerate((up, low))),
        Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"), Long("above", (0, 0, 0), (0, deep, 0), "left", 1),
        Round("above", hole, "right", through=True)), "a block with a stepped gap below, whose view from the side is a section", ("side", x))


SHAPES = {"groove": groove, "slanted": slanted, "even": even, "mirrored": mirrored, "beside": beside, "middle": middle, "cut": cut, "saddle": saddle}
# Of these the report has to ask for the projection. Of a sheet with a section that is a rule: docs/decisions/201-always-a-file.md.
ASKED = "mirrored", "beside", "cut", "saddle"
# Without a section a sheet in inches is built as third angle, and says so (#636, usual.py).
USUAL = "mirrored", "beside"
# What the sheet does, and what has to come out.
HOWS = {
    "fits": ("as it is drawn", "part"),
    "neither": ("one line of the view from the side is wrong, so that neither projection fits", "question"),
    "unsized": ("the hole has no size, so that there is no part in either projection", "question"),
    "behind": ("the section does not show the step behind the cut", "question"),
    "uncut": ("the section is not there, and the two other views show all of the part", "part"),
}
# The section is drawn so many times as large as the other views, which have their hidden lines or none. It stands beside the front view, or
# elsewhere on the sheet, where it lines up with nothing, without a size or with one.
TIMES = {"half": 0.5, "larger": 1.5, "double": 2}
PLACES = {"beside": "beside the front view", "elsewhere": "elsewhere on the sheet", "sized": "elsewhere on the sheet, with a size"}
AWAY = {f"{times}-{place}{bare}": (times, place, bool(bare)) for times in TIMES for place in PLACES for bare in ("", "-bare")}
HOWS |= {how: (f"the section is {TIMES[times]} times as large, {PLACES[place]}" + ", and no view has hidden lines" * bare, "question") for how, (times, place, bare) in AWAY.items()}
ONLY = {"neither": ("groove", "slanted"), "unsized": ("groove", "slanted"), "behind": ("cut",), "uncut": ("saddle",), **{how: ("saddle",) for how in AWAY}}
SHEETS = {f"{shape}-{unit}-{how}": (shape, unit, how) for shape in SHAPES for unit in ("mm", "inch") for how in HOWS
          if shape in ONLY.get(how, SHAPES) and (unit, shape) != ("inch", "saddle")}


def comes(name):
    shape, unit, how = SHEETS[name]
    if shape in USUAL and unit == "inch":
        return "marked"
    return "question" if shape in ASKED and how != "uncut" else HOWS[how][1]


def about(name):
    shape, unit, how = SHEETS[name]
    return f"{SHAPES[shape](unit).about}: {HOWS[how][0]}: a {comes(name)}"


def asks(name):
    """Whether the question is the one about the projection. Of any other sheet the report has to name something else. None: it may be the one
    about the views, since a section in another scale has a size, or two of its ends are in line with another view."""
    shape, _, how = SHEETS[name]
    if comes(name) == "marked":
        return False
    if how.startswith("double-beside") or "-sized" in how:
        return None
    return shape in ASKED and how != "uncut"


def may_be_wrong(name, seed):
    """A sheet in first angle that is built as third angle: another part, and it has to be marked."""
    return comes(name) == "marked" and seed % 2 == 1


class Spoiled(View):
    """A view from the side in which one level edge is another one than the part has: a seen one is hidden, or it is not there."""

    def __init__(self, s, part, name, asked, k, wrong):
        super().__init__(s, part, name, asked, k)
        if not wrong:
            return
        wide = max(p[0] for p, _, _ in self.lines) - min(p[0] for p, _, _ in self.lines)
        ends = {min(p[1] for p, _, _ in self.lines), max(q[1] for _, q, _ in self.lines)}
        level = [one for one in self.lines if abs(one[0][1] - one[1][1]) < 1e-6 and abs(one[1][0] - one[0][0]) > 0.99 * wide and one[0][1] not in ends]
        assert level, "no edge from side to side"
        self.lines.remove(level[0])
        if len(level) > 1:  # else the other look alone would be right in the other projection
            self.lines.append((*level[0][:2], not level[0][2]))


class Behind(Cut):
    """A section. `shows`: also the step that lies behind the cut, where there is one."""

    def __init__(self, s, part, name, asked, k, shows):
        super().__init__(s, part, name, asked, k, plane(part, name), "A")
        high, up = part.box()[1][2], part.adds[0].corners[4][1]
        self.step = [one for one in self.lines if abs(one[0][1] - one[1][1]) < 1e-6 and min(abs(one[0][1] - n) for n in (up, high - up)) < 1e-6]
        if not shows:
            self.lines = [one for one in self.lines if one not in self.step]


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    shape, unit, how = SHEETS[name]
    luck, part = Luck(f"eitherway/{name}/{seed}"), SHAPES[shape](unit)
    look = looks("tidy", luck)
    look |= {"angle": ("third", "first")[seed % 2], "names_angle": False, "angle_symbol": False}
    if how == "unsized":
        part = Part(**{**vars(part), "sizes": tuple(one for one in part.sizes if isinstance(one, Long))})
    if how == "uncut":
        part = Part(**{**vars(part), "views": ("front", "above"), "section": ()})
    times, place, bare = AWAY.get(how, ("", "", False))
    look["hidden"] = not bare
    if place == "sized":
        x = part.section[1]
        part = Part(**{**vars(part), "sizes": (*part.sizes, Long("side", (x, 0, 0), (x, part.adds[0].deep, 0), "below"))})
    # As far from its place that neither its ends nor its middle are in line with those of the front view.
    side = "right" if look["angle"] == "third" else "left"
    off = {side: (30, 77 if look["angle"] == "third" else -77)} if place in ("elsewhere", "sized") else None

    def view(on, n, asked, k):
        if plane(part, n) is not None:
            return Behind(on, part, n, asked, k * TIMES.get(times, 1), how != "behind")
        if shape in ("beside", "middle"):
            return Meets(on, part, n, asked, k, "none", Luck(f"eitherway/{name}/{seed}/{n}"))  # without the curve where they meet
        return Spoiled(on, part, n, asked, k, how == "neither" and n in ("left", "right"))

    s = laid.sheet(part, look, luck, {"eitherway": name, "seed": seed, "comes": comes(name)}, view, off=off)
    s.labels["projection"] = None
    truth = part.truth()
    if comes(name) == "question":
        truth["must_ask"] = HOWS[how][0] if how != "fits" else "the projection"
    return s, truth


def write(out, name, seed=0):
    return laid.save(out, f"eitherway-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    laid.main("Makes one made-up test sheet that does not name its projection.", {n: about(n) for n in SHEETS}, write)
