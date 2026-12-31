"""Sheets that leave hidden lines out which another view or a note explains (#374): of one view, of each view, or a single one, which is a
fault of the sheet.

python3 -I tests/sheets/leftout.py <shape>-<unit>-<how> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/leftout.py --list                                            the sheets, and what has to come out

The parts are made up, simple shapes with sizes of our own. The thread and its drill are rows of plugin/src/build/thread_table.rs.
Original code, no packages.
"""

import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import laid  # noqa: E402
from drawn import View  # noqa: E402
from paper import CAP, DEEP, DIA  # noqa: E402
from parts import Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402


@dataclass(frozen=True)
class Threaded(Round):
    """A leader to a thread: `words`, and how wide its outside is, which a dashed circle shows."""
    words: str = ""
    outside: float = 0


def shaft(unit, angle):
    """Three diameters, and a blind bore in the end that the end view does not see: that one also hides the smaller end."""
    ends, (small, wide, end), bore, deep = {"mm": ((22, 34, 70), (30, 48, 38), 14, 27), "inch": ((0.875, 1.25, 2.75), (1.25, 1.875, 1.5), 0.5, 1.125)}[unit]
    long, r = ends[2], wide / 2
    x = (lambda n: n) if angle == "third" else (lambda n: long - n)
    rod = lambda d, a, b: Rod(0, (r, r), d, *sorted((x(a), x(b))))
    here, there = ("left", "right") if angle == "third" else ("right", "left")
    across = lambda at, d, side, row=0: Long("front", (x(at), 0, r - d / 2), (x(at), 0, r + d / 2), side, row, round=True)
    return Part("SHAFT", unit, "STEEL", ("front", "side"), (rod(small, 0, ends[0]), rod(wide, *ends[:2]), rod(end, *ends[1:])), (rod(bore, 0, deep),), (
        Long("front", (x(0), 0, r - small / 2), (x(ends[0]), 0, 0), "below"), Long("front", (x(0), 0, r - small / 2), (x(ends[1]), 0, 0), "below", 1),
        Long("front", (x(0), 0, r - small / 2), (x(long), 0, r - end / 2), "below", 2), Long("front", (x(0), 0, r + bore / 2), (x(deep), 0, r + bore / 2), "above"),
        across(0, bore, here), across(0, small, here, 1), across(long, end, there), across(ends[1], wide, there, 1)),
                "a turned part with a blind bore from the back")


def plate(unit, angle):
    """A plate with one blind threaded hole, and nothing else that a view hides."""
    wide, thick, high, x, z, drill, deep, outside, words = {
        "mm": (64, 24, 44, 24, 18, 6.8, 16, 8, f"M8 X 1.25 {DEEP}12, {DIA}6.8 {DEEP}16"),
        "inch": (2.5, 1, 1.75, 1, 0.75, 0.257, 0.625, 0.3125, f"5/16-18 UNC-2B {DEEP}.5 {DIA}.257 {DEEP}.625")}[unit]
    hole = Rod(1, (x, z), drill, 0, deep)
    return Part("TAPPED PLATE", unit, "STEEL", ("front", "side", "above"), (Bar(((0, 0), (wide, 0), (wide, high), (0, high)), thick),), (hole,), (
        Long("front", (0, 0, 0), (wide, 0, 0), "below", 1), Long("front", (0, 0, 0), (0, 0, high), "left", 1),
        Long("front", (0, 0, 0), (x, 0, z), "below"), Long("front", (0, 0, 0), (x, 0, z), "left"), Long("side", (0, 0, 0), (0, thick, 0), "below"),
        Threaded("front", hole, "right", words=words, outside=outside)), "a plate with a blind threaded hole")


SHAPES = {"shaft": shaft, "plate": plate}
# What the sheet leaves out, and what has to come out.
HOWS = {
    "all": ("it has all its hidden lines", "part"),
    "view": ("one view has none of its hidden lines", "part"),
    "none": ("no view has any, and the thread is a dashed circle", "part"),
    "line": ("one hidden line is missing in a view that has others", "question"),
}
# No view and no note would show the bore of a shaft without any hidden line.
SHEETS = {f"{shape}-{unit}-{how}": (shape, unit, how) for shape in SHAPES for unit in ("mm", "inch") for how in HOWS if (shape, how) != ("shaft", "none")}


def about(name):
    shape, unit, how = SHEETS[name]
    words, comes = HOWS[how]
    return f"{SHAPES[shape](unit, 'third').about}: {words}: a {comes}"


class Bare(View):
    """A view without some of its hidden lines. `gone`: "all" of them, a single one ("line"), or none ("")."""

    def __init__(self, s, part, name, asked, k, gone, luck):
        super().__init__(s, part, name, asked, k)
        some = [one for one in (*self.lines, *self.rounds) if not one[2]]
        assert some or not gone, "nothing is hidden here"
        if gone == "line":
            assert len(some) > 1, "it has only one"
            some = [luck.pick(some)]
        if gone:
            self.lines = [one for one in self.lines if one not in some]
            self.rounds = [one for one in self.rounds if one not in some]

    def round(self, one, rows, nth):
        if not isinstance(one, Threaded):
            return super().round(one, rows, nth)
        s, look, middle = self.s, self.look, self.flat(one.rod.point(one.rod.a))
        s.ink(look["ink_hidden"])
        s.ring(*middle, one.outside / 2 * self.k, look["thin"], look["dash"])
        s.ink(look["ink_sizes"])
        x, y = self.leader(one, rows, nth, False, 1)
        x += 3 if one.way == "right" else -3 - s.wide(one.words)
        put = s.put(x, y - CAP / 2 * look["size"], one.words)
        s.is_size(one.words, one.rod.d, "thread", put, {"circle": [*s.shown(*middle), round(one.rod.d / 2 * self.k, 2)]})


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    shape, unit, how = SHEETS[name]
    luck = Luck(f"leftout/{name}/{seed}")
    look = looks("tidy", luck)
    look["angle"] = ("third", "first")[seed % 2]
    part = SHAPES[shape](unit, look["angle"])
    side = "right" if look["angle"] == "third" else "left"
    if how in ("all", "none"):
        which = [side, "above"] if how == "none" else []
    elif shape == "plate":
        which = [luck.pick([side, "above"])]
    else:  # only the front view shows how deep the bore is, so that one always has some of its lines
        which = [luck.pick(["front", side])] if how == "line" else [side]
    gone = lambda n: ("line" if how == "line" else "all") if n in which else ""
    s = laid.sheet(part, look, luck, {"leftout": name, "seed": seed, "comes": HOWS[how][1]},
                   lambda on, n, asked, k: Bare(on, part, n, asked, k, gone(n), Luck(f"leftout/{name}/{seed}/{n}")))
    truth = part.truth()
    if HOWS[how][1] == "question":
        truth["must_ask"] = HOWS[how][0]
    return s, truth


def write(out, name, seed=0):
    return laid.save(out, f"leftout-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    laid.main("Makes one made-up test sheet that leaves hidden lines out.", {n: about(n) for n in SHEETS}, write)
