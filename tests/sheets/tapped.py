"""Sheets of one part with a tapped hole, drawn from the side as CAD programs draw it (#371): one form each.

python3 -I tests/sheets/tapped.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/tapped.py --list                              the forms, and what has to come out

Two pairs of dashed lines stand about one middle line: the drill, and outside of it the thread. The thread is as long as the drill, or
shorter with a line across its end, or it runs out in two short slanted lines. The drill ends flat or in a point. The part is a turned
one or a block. The parts and their sizes are made up; the drills are those of plugin/src/build/thread_table.rs, which names its
sources. The thread itself is not cut: the part has the drilled hole. Original code, no packages.
"""

import argparse
import math
import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from drawn import View  # noqa: E402
from letters import DEEP, DIA  # noqa: E402
from make import FORMAT, in_lines, moved, placed  # noqa: E402
from notes import Note, Noted  # noqa: E402
from paper import Paper, around, pen  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, fields, frame  # noqa: E402

PAPER = 1191, 842  # A3
ANGLE = 118  # of the point, in degrees


@dataclass(frozen=True)
class Sizes:
    """Of the two parts and their hole, in one unit."""
    thread: str
    outside: float
    drill: float
    runs: float  # how far the thread runs out
    threaded: float  # how deep the thread goes
    drilled: float  # how deep the drill goes
    turned: tuple  # its collar and its body: (diameter, length)
    block: tuple  # how wide, deep and high
    at: tuple  # where the hole of the block stands
    wide: tuple  # a real bore in front of the thread: (diameter, how deep)


SIZES = {
    "inch": Sizes("1/4-20 UNC-2B", 0.25, 0.201, 0.05, 0.5, 0.75, ((1.25, 0.9), (0.85, 1.5)), (3, 2, 1.25), (1, 0.75), (0.375, 0.25)),
    "mm": Sizes("M10X1.5", 10, 8.5, 1.5, 14, 20, ((38, 20), (26, 32)), (70, 45, 30), (25, 18), (14, 6)),
}


@dataclass(frozen=True)
class Form:
    body: str  # "turned", "block"
    unit: str
    through: bool
    end: str  # of the thread: "even" with the drill, "short" with a line across, "run-out", or "none": no thread is drawn
    point: bool = False
    note: str = "{thread} {depth}"
    sized: bool = False  # a dimension says how deep the drill goes
    wide: str = ""  # a real bore in front: "wider" than the thread, or "as wide" as it
    comes: str = "part"  # "part": the part, and no mark; "mark": the part or a question, and never without a mark
    more: str = ""  # what is special about it

    @property
    def about(self):
        hole = "a through hole" if self.through else f"a blind hole with {'a point' if self.point else 'a flat end'}"
        thread = {"even": "as long as the drill", "short": "shorter than the drill", "run-out": "that runs out", "none": "that is not there"}[self.end]
        return f"{hole} in a {self.body} part, {self.unit}, its thread {thread}{self.more}"


def forms():
    out = {}
    for body in ("turned", "block"):
        for unit in SIZES:
            name, some = f"{body}-{unit}", {}
            for end in ("even", "short", "run-out"):
                some[f"through-{end}"] = Form(body, unit, True, end)
                some[f"blind-{end}"] = Form(body, unit, False, end, comes="mark")
                some[f"blind-{end}-point"] = Form(body, unit, False, end, True, comes="mark")
            some["sized"] = Form(body, unit, False, "short", sized=True, more="; a size says how deep the drill goes")
            some["sized-point"] = Form(body, unit, False, "run-out", True, sized=True, comes="mark", more="; a size says how deep the drill goes")
            some["said"] = Form(body, unit, False, "short", note="{thread} {depth}, DRILL {drill}", more="; the note has both depths")
            some["said-through"] = Form(body, unit, True, "short", note="{thread} {deep}, DRILL THRU", more="; the note has its depth")
            some["stepped"] = Form(body, unit, True, "none", note="", wide="wider", more="; two real diameters")
            some["behind"] = Form(body, unit, True, "short", wide="wider", more="; it stands behind a wider bore")
            some["alike"] = Form(body, unit, True, "none", wide="as wide", comes="mark", more="; a real bore in front is as wide as the thread")
            out |= {f"{name}-{n}": form for n, form in some.items()}
    return out


@dataclass(frozen=True)
class Point:
    """The end of a drilled hole: a cone along an axis, `d` wide at `a`, and nothing at `b`."""
    axis: int
    at: tuple
    d: float
    a: float
    b: float

    def volume(self):
        return math.pi / 12 * self.d**2 * abs(self.b - self.a)

    def middle(self):
        p = list(self.at)
        p.insert(self.axis, self.a + (self.b - self.a) / 4)
        return tuple(p)


FORMS = forms()


class Hole:
    """The hole of a form as numbers along its axis, from its mouth inwards."""

    def __init__(self, form, sizes=None, at=None):
        s = self.sizes = sizes or SIZES[form.unit]
        self.form = form
        turned = form.body == "turned"
        self.axis, whole = (0, sum(long for _, long in s.turned)) if turned else (2, s.block[2])
        self.at, self.mouth = (s.turned[0][0] / 2,) * 2 if turned else at or s.at, whole
        self.drilled = whole if form.through else s.threaded if form.end == "even" else s.drilled
        self.bore = {"": (0, 0), "wider": s.wide, "as wide": (s.outside, s.wide[1])}[form.wide]
        self.threaded = self.drilled if form.end == "even" else self.bore[1] + s.threaded
        self.tip = s.drill / 2 / math.tan(math.radians(ANGLE / 2)) if form.point else 0

    def rods(self):
        """The drill, and the bore in front of it."""
        d, deep = self.bore
        out = [Rod(self.axis, self.at, self.sizes.drill, self.mouth - self.drilled, self.mouth - deep)]
        return out + ([Rod(self.axis, self.at, d, self.mouth - deep, self.mouth)] if deep else [])

    def point(self):
        end = self.mouth - self.drilled
        return [Point(self.axis, self.at, self.sizes.drill, end, end - self.tip)] if self.tip else []

    def along(self, deep, off=0):
        """A point so deep in the hole, and so far beside its middle, as the views from the side show it: up, or to one side."""
        p = list(self.at)
        p.insert(self.axis, self.mouth - deep)
        for k in {0, 1, 2} - {self.axis}:
            p[k] += off
        return tuple(p)

    def lines(self):
        """What a view from the side shows beside the walls of the drill: pairs of points."""
        s, end, start = self.sizes, self.form.end, self.bore[1]
        r, small, out = s.outside / 2, s.drill / 2, []
        if end != "none":
            out += [((start, w * r), (self.threaded, w * r)) for w in (1, -1)]
        if end == "short":
            out.append(((self.threaded, -r), (self.threaded, r)))
        if end == "run-out":
            out += [((self.threaded, w * r), (self.threaded + s.runs, w * small)) for w in (1, -1)]
        if end == "even" and not self.form.through:
            out += [((self.threaded, w * small), (self.threaded, w * r)) for w in (1, -1)]
        if self.tip:
            out += [((self.drilled, w * small), (self.drilled + self.tip, 0)) for w in (1, -1)]
        return [(self.along(*p), self.along(*q)) for p, q in out]


def words(form):
    s, number = SIZES[form.unit], lambda n: f"{n:g}".removeprefix("0") if form.unit == "inch" else f"{n:g}"
    deep = f"{DEEP}{number(s.threaded)}"
    return form.note.format(thread=s.thread, depth="THRU" if form.through else deep, deep=deep, drill=f"{DEEP}{number(s.drilled)}")


def parts_of(form):
    """(the part as solid.py draws it, the part as it is)"""
    hole = Hole(form)
    s, rods, view = hole.sizes, hole.rods(), "side" if form.body == "turned" else "above"
    if form.body == "turned":
        (big, one), (small, two) = s.turned
        r, whole = big / 2, one + two
        adds = Rod(0, (r, r), big, 0, one), Rod(0, (r, r), small, one, whole)
        sizes = [Long("front", (0, 0, 0), (one, 0, 0), "below"), Long("front", (0, 0, 0), (whole, 0, r - small / 2), "below", 1),
                 Long("front", (0, 0, 0), (0, 0, big), "left", round=True),
                 Long("front", (whole, 0, r - small / 2), (whole, 0, r + small / 2), "right", round=True)]
        if form.sized:
            sizes.append(Long("front", (whole - s.drilled, 0, r + small / 2), (whole, 0, r + small / 2), "above"))
    else:
        (wide, deep, high), (x, y) = s.block, s.at
        adds = (Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep),)
        sizes = [Long("front", (0, 0, 0), (wide, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, high), "left"),
                 Long("side", (0, 0, 0), (0, deep, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"), Long("above", (0, 0, 0), (x, y, 0), "below")]
        if form.sized:
            sizes.append(Long("front", (wide, 0, high - s.drilled), (wide, 0, high), "right"))
    if form.note:
        sizes.append(Note(rods[0], words(form), None, kind="thread", view=view))
    else:
        sizes.append(Round(view, rods[0], "right", through=True))
    if form.wide:
        sizes.append(Round(view, rods[1], "left", deep=True))
    part = lambda cuts: Part("TAPPED PART", form.unit, "STEEL", ("front", "side") if form.body == "turned" else ("front", "side", "above"), adds, tuple(cuts), tuple(sizes), form.about)
    return part(rods), part(rods + hole.point())


class Tapped(View):
    """A view with the thread over its hole, and the point of the drill."""

    def __init__(self, s, part, name, asked, k, form):
        super().__init__(s, part, name, asked, k)
        self.form = form

    def holes(self):
        return [Hole(self.form)]

    def draw(self):
        super().draw()
        s, look, drawn = self.s, self.look, set()
        s.ink(look["ink_hidden"])
        for hole in self.holes():
            self.thread(s, look, hole, drawn)
        s.ink((0, 0, 0))

    def thread(self, s, look, hole, drawn):
        """`drawn`: the lines that another hole behind this one has already."""
        if (self.name == "above") == (hole.axis == 2) and (self.name == "right") == (hole.axis == 0):
            if self.form.end != "none":  # inch sheets have a dashed round, mm sheets three quarters of a thin one
                dash, turns = (look["dash"], ()) if self.form.unit == "inch" else ("", (-75, 195))
                s.ring(*self.flat(hole.along(0)), hole.sizes.outside / 2 * self.k, look["thin"], dash, *turns)
        elif not (self.name == "above" or self.name == "right" and hole.axis == 0):
            for ends in [(*self.flat(p), *self.flat(q)) for p, q in hole.lines()]:
                if (place := tuple(round(n, 3) for n in ends)) not in drawn:
                    drawn.add(place)
                    s.line(*ends, look["thin"], look["dash"])

    def round(self, one, rows, nth):
        (Noted.round if isinstance(one, Note) else View.round)(self, one, rows, nth)


def views_of(s, part, k, form):
    names = ["right" if v == "side" else v for v in part.views]
    return {n: Tapped(s, part, n, [one for one in part.sizes if one.view == v], k, form) for n, v in zip(names, part.views)}


def laid(form, made, part, luck, make=views_of, paper=Paper, more=()):
    """The sheet with these views, in the middle of the paper. `more`: what of the look is not as in `tidy`."""
    look = looks("tidy", luck) | dict(more)
    k = {"mm": pen.MM, "inch": pen.INCH}[part.unit]
    scratch, s, reach = paper(*PAPER, look), paper(*PAPER, look), {}
    for n, one in make(scratch, part, k, form).items():
        scratch.measure()
        one.draw()
        reach[n] = scratch.reach
    at = placed(list(reach), reach, look["space"], look["angle"])
    whole = around(*(moved(reach[n], *at[n]) for n in reach))
    title = Title(look, fields(part, look, "1:1", luck), s.width)
    low = MARGIN + title.high + 24
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        raise ValueError(f"{made}: the paper has no room for it")
    x, y = MARGIN + 8 + room[0] * luck.between(0.1, 0.9) - whole[0], low + room[1] * luck.between(0.2, 0.8) - whole[1]
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    for n, one in make(s, part, k, form).items():
        one.x, one.y = at[n][0] + x, at[n][1] + y
        one.draw()
    s.labels = {"format": FORMAT, "made": made, "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "points_per_unit": round(k, 6), **s.labels}
    return s


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    form = FORMS[name]
    part, true = parts_of(form)
    s = laid(form, {"tapped": name, "seed": seed, "comes": form.comes}, part, Luck(f"tapped/{name}/{seed}"))
    truth = true.truth()
    if form.comes == "mark":
        truth |= {"must_ask": form.about, "asks": "part"}
    if form.note:
        truth["threads_mm"] = [round(SIZES[form.unit].outside * (INCH if form.unit == "inch" else 1), 9)]
    return s, truth


def save(out, name, s, truth):
    """The three files; gives the path of the PDF."""
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"{name}.pdf"
    path.write_bytes(s.pdf())
    for what, said in (("truth", truth), ("labels", s.labels)):
        path.with_suffix(f".{what}.json").write_text(in_lines(said) + "\n", encoding="utf-8")
    return path


def write(out, name, seed=0):
    return save(out, f"tapped-{name}-{seed}", *sheet(name, seed))


def main(about="Makes one made-up test sheet with a tapped hole that is drawn from the side.", some=FORMS, make=write):
    ask = argparse.ArgumentParser(description=about)
    ask.add_argument("form", nargs="?", choices=some)
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same sheet")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:36} {form.about}: a {form.comes}" for n, form in some.items()), sep="\n")
    elif said.form:
        print(make(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
