"""Sheets of one part in two views with a tapped hole whose note says how deep it goes (#371): one form each.

python3 -I tests/sheets/settled.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/settled.py --list                              the forms, and what has to come out

THRU ALL, DRILL THRU or a depth of the drill settles the hole: nothing has to be measured. The note says the thread once, or once more
in a row below. One size of the sheet can have two limits, one over the other, and a line that is not as long as they say: then no line
gives a depth. The lines of the hole go from face to face, end a little before the far face, or show a floor that the note does not know.
The parts and their sizes are made up; the drawing of the hole is that of tapped.py. Original code, no packages.
"""

import pathlib
import sys
from dataclasses import dataclass, replace

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from drawn import number  # noqa: E402
from letters import DEEP  # noqa: E402
from notes import Note  # noqa: E402
from paper import CAP, Paper, around  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod  # noqa: E402
from styles import Luck  # noqa: E402
from tapped import Hole, Sizes, Tapped, laid, main, save  # noqa: E402

# As the part is. The drills are those of plugin/src/build/thread_table.rs. A turned part has its collar and its body, a block is low.
PARTS = {
    "half": ("inch", "1/2-13", " UNC", Sizes("", 0.5, 0.4219, 0.06, 0.3, 0.45, ((1.5, 0.26), (0.9, 0.95)), (2.5, 1.5, 0.26), (0.8, 0.75), (0, 0))),
    "three-eighths": ("inch", "3/8-16", " UNC", Sizes("", 0.375, 0.3125, 0.06, 0.3, 0.45, ((1.5, 0.26), (0.9, 0.95)), (2.5, 1.5, 0.26), (0.8, 0.75), (0, 0))),
    "metric": ("mm", "M12X1.75", "", Sizes("", 12, 10.3, 1.5, 9, 13, ((38, 7.2), (24, 18)), (64, 38, 7.2), (20.2, 19), (0, 0))),
}
WALL = {"inch": (0.25, 1.1), "mm": (6, 30)}  # how thick and how high the end of an angle is
HIGH = {"inch": 0.8, "mm": 22}  # of a block with a floor in its hole
LESS = {"inch": 0.005, "mm": 0.1}  # from the upper limit, which counts, to the lower one: as long is the line when it is not in scale
SHORT = {"inch": 0.008, "mm": 0.2}  # how far before the far face the lines of a hole end that stop there: 0.6 points


@dataclass(frozen=True)
class Form:
    body: str  # "turned", "block", "three": the block with a third view, or "angle": its left end stands up
    kind: str  # one of PARTS
    note: str  # its rows, with {thread}, {again}, {deep} and {drill}
    what: str
    through: bool = True
    end: str = "even"  # as in tapped.py
    lines: str = "whole"  # of a hole that goes through: "whole", "dashes" of which each is a line of its own, "pieces": the line of the far
    # face is drawn in three, from wall to wall, "stop" a little
    # before that face, or "floor": they show one
    point: bool = False
    off: bool = False  # the size with two limits is not drawn in scale
    comes: str = "part"  # as in tapped.py
    wide = ""

    @property
    def unit(self):
        return PARTS[self.kind][0]

    @property
    def about(self):
        lines = {"whole": "", "dashes": ", each dash of its lines a line of its own", "pieces": ", the line of the far face in pieces", "stop": ", its lines end before the far face", "floor": ", and its lines show a floor"}[self.lines]
        return f"{self.what}{lines}, in a {self.body} part, {self.unit}{', one size not in scale' if self.off else ''}"


TWICE = "{thread} THRU ALL\n{again}"
NOTES = {
    "twice": (TWICE, "THRU ALL, and the thread once more below it", {}),
    "apart": ("{thread} THRU ALL\n\n\n{again}", "THRU ALL, and the thread once more, away from it", {}),
    "once": ("{thread} THRU ALL", "THRU ALL", {}),
    "below": ("{thread}\n{again} THRU ALL", "THRU ALL in the second of two rows about one thread", {}),
    "drill-thru": ("{thread} {deep}, DRILL THRU", "a depth of the thread, and DRILL THRU", {"end": "short"}),
}


def forms():
    """Each body, in scale and not, with each note and each way to draw the lines. The threads take turns."""
    out = {}
    for body in ("turned", "angle", "three", "block"):
        for off in (False, True):
            def add(name, note, what, body=body, off=off, **more):
                kind = list(PARTS)[len(out) % len(PARTS)]
                comes = {"comes": "mark"} if off else {}
                out[f"{body}{'-off' if off else ''}-{name}"] = Form(body, kind, note, what, off=off, **comes | more)

            for n, (note, what, more) in NOTES.items():
                add(n, note, what, **more)
            for n in ("twice", "once", "drill-thru"):
                note, what, more = NOTES[n]
                add(f"{n}-dashes", note, what, lines="dashes", **more)
                add(f"{n}-pieces", note, what, lines="pieces", **more)
                add(f"{n}-stop", note, what, lines="stop", **more)
                add(f"{n}-floor", note, what, lines="floor", comes="mark", **{"end": "short"} | more)
            add("below-floor", *NOTES["below"][:2], lines="floor", comes="mark", end="short")
            if body == "turned":  # the others are too thin for a point
                add("once-point", *NOTES["once"][:2], lines="floor", comes="mark", end="run-out", point=True)
            add("twice-short", *NOTES["twice"][:2], end="short")
            add("both", "{thread} {deep}, DRILL {drill}", "a depth of the thread and one of the drill", through=False, end="short")
            add("both-point", "{thread} {deep}, DRILL {drill}", "the same, and the drill has a point", through=False, end="short", point=True, comes="mark")
            add("one-depth", "{thread} {deep}", "one depth, and the drill goes deeper", through=False, end="short", comes="mark")
    return out


FORMS = forms()


def sizes_of(form, drawn):
    """The sizes of the part as it is, or as the sheet draws it. With a floor in the hole of a block, the place of the hole is the one that
    is not in scale: its height would be the depth of nothing."""
    unit, name, series, s = PARTS[form.kind]
    less = LESS[unit] if form.off and drawn else 0
    if form.body == "turned":
        (big, one), (small, two) = s.turned
        two = two if form.through else 2 * two
        return replace(s, thread=name + series, turned=((big, one - less), (small, two)))
    wide, deep, high = s.block
    x, y = s.at
    block, at = ((wide, deep, high - less), (x, y)) if form.through else ((wide, deep, HIGH[unit]), (x - less, y))
    return replace(s, thread=name + series, block=block, at=at)


class Drawn(Hole):
    """The hole as the lines of its form show it."""

    def __init__(self, form):
        super().__init__(form, sizes_of(form, True))
        whole = self.mouth
        if form.through and form.lines == "stop":
            self.drilled = whole - SHORT[form.unit]
        elif form.through and form.lines == "floor":
            self.drilled = 0.75 * whole
        if form.end != "even":
            self.threaded = min(self.threaded, 0.6 * self.drilled)
        else:
            self.threaded = self.drilled


def words(form):
    unit, name, _, s = PARTS[form.kind]
    deep = lambda n: f"{DEEP}{n:g}".replace("0.", ".") if unit == "inch" else f"{DEEP}{n:g}"
    # The thread of a hole that goes through is no deeper than the part.
    threaded = min(s.threaded, 0.2 if unit == "inch" else 5) if form.through and form.body != "turned" else s.threaded
    return form.note.format(thread=name + PARTS[form.kind][2], again=name, deep=deep(threaded), drill=deep(s.drilled))


def parts_of(form):
    """(the part as it is drawn, the part as it is)"""
    out = []
    for drawn in (True, False):
        s = sizes_of(form, drawn)
        hole = Drawn(form) if drawn else Hole(form, s)
        limited = None
        if form.body == "turned":
            (big, one), (small, two) = s.turned
            r, whole, limited = big / 2, one + two, sizes_of(form, False).turned[0][1]
            adds = Rod(0, (r, r), big, 0, one), Rod(0, (r, r), small, one, whole)
            sizes = [Long("front", (0, 0, 0), (one, 0, 0), "below", said=limited), Long("front", (one, 0, 0), (whole, 0, r - small / 2), "below", 1),
                     Long("front", (0, 0, 0), (0, 0, big), "left", round=True),
                     Long("front", (whole, 0, r - small / 2), (whole, 0, r + small / 2), "right", round=True)]
        else:
            (wide, deep, high), (x, y) = s.block, s.at
            true = sizes_of(form, False)
            corners = (0, 0), (wide, 0), (wide, high), (0, high)
            if form.body == "angle":
                wall, tall = WALL[form.unit]
                corners = (*corners[:3], (wall, high), (wall, tall), (0, tall))
            adds = (Bar(corners, deep),)
            sizes = [Long("front", (0, 0, 0), (wide, 0, 0), "below", 1), Long("above", (0, 0, 0), (0, deep, 0), "right"), Long("above", (0, 0, 0), (x, y, 0), "left"),
                     Long("front", (wide, 0, 0), (wide, 0, high), "right", said=true.block[2] if form.through else None),
                     Long("front", (0, 0, 0), (x, 0, 0), "below", said=None if form.through else true.at[0])]
            if form.body == "angle":
                sizes += [Long("front", (0, 0, 0), (0, 0, tall), "left"), Long("front", (0, 0, tall), (wall, 0, tall), "above")]
        rods = hole.rods()
        sizes.append(Note(rods[0], words(form), None, kind="thread", view="side" if form.body == "turned" else "above"))
        views = {"turned": ("front", "side"), "three": ("front", "side", "above")}.get(form.body, ("front", "above"))
        cuts = rods if drawn or form.through else rods + hole.point()
        out.append(Part("TAPPED PART", form.unit, "STEEL", views, adds, tuple(cuts), tuple(sizes), form.about))
    return tuple(out)


class Dashes(Paper):
    """Each dash is a line of its own, and the last one can end before the line does."""

    def __init__(self, wide, high, look):
        super().__init__(wide, high, look | {"strokes": True})


class Settled(Tapped):
    def holes(self):
        return [Drawn(self.form)]

    def pieces(self, a, b):
        """The far face of the hole, with an end at each wall of the thread."""
        hole, k = Drawn(self.form), 1 if self.form.body == "turned" else 0
        if self.form.lines != "pieces" or self.name != "front" or max(a[1 - k], b[1 - k]) > 1e-9:
            return [(a, b)]
        middle, half = hole.at[0], hole.sizes.outside / 2
        ends = [min(a[k], b[k]), middle - half, middle + half, max(a[k], b[k])]
        at = lambda n: (0, n) if k else (n, 0)
        return [(at(p), at(q)) for p, q in zip(ends, ends[1:])]

    def write(self, one, x, y, text, turn=0):
        """A size with its two limits, one over the other."""
        if one.said is None:
            return super().write(one, x, y, text, turn)
        s, size, put = self.s, self.look["size"], None
        level = -0.62 * size if self.look["words"] == "gap" or self.along(one)[2] < 0 else 0
        lower = number(round(one.said - LESS[self.part.unit], 6), self.part.unit, self.look)
        for up, row in ((level, lower), (level + 1.24 * size, text)):
            at = (x, y + up) if turn == 0 else (x - up, y)
            box = s.put(*at, row, turn=turn)
            put = around(put, box) if put else box
        return put, turn, None

    def round(self, one, rows, nth):
        """The rows of the note at one leader."""
        s, size, lines = self.s, self.look["size"], one.text.split("\n")
        x, y = self.leader(one, rows, nth, False, len(lines))
        x += 3 if one.way == "right" else -3 - max(map(s.wide, lines))
        at = {"circle": [*s.shown(*self.flat(one.rod.point(one.rod.a))), round(one.rod.d / 2 * self.k, 2)]}
        for i, row in [(i, row) for i, row in enumerate(lines) if row]:
            s.is_size(row, one.value, one.kind, s.put(x, y - CAP / 2 * size - 1.5 * i * size, row), at, count=one.count)


def views_of(s, part, k, form):
    names = ["right" if v == "side" else v for v in part.views]
    return {n: Settled(s, part, n, [one for one in part.sizes if one.view == v], k, form) for n, v in zip(names, part.views)}


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    form = FORMS[name]
    part, true = parts_of(form)
    s = laid(form, {"settled": name, "seed": seed, "comes": form.comes}, part, Luck(f"settled/{name}/{seed}"), views_of, Dashes if form.lines == "dashes" else Paper)
    truth = true.truth()
    if form.comes == "mark":
        truth |= {"must_ask": form.about, "asks": "part"}
    truth["threads_mm"] = [round(PARTS[form.kind][3].outside * (INCH if form.unit == "inch" else 1), 9)]
    return s, truth


def write(out, name, seed=0):
    return save(out, f"settled-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    main("Makes one made-up test sheet with a tapped hole whose note says how deep it goes.", FORMS, write)
