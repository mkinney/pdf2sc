"""Sheets of one block whose note at the hole is written in a way that is easily misread (#317): one form each.

python3 -I tests/sheets/notes.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/notes.py --list                              the forms, and what has to come out

A note is one text and one label here, with all its rows. Where the form hides its fault when another view shows the hole, the sheet
has no hidden lines. The looks and the pen are those of make.py; the parts, the numbers and the words are made up. Original code, no packages.
"""

import argparse
import math
import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from drawn import View  # noqa: E402
from letters import CBORE, DEEP, DEG, DIA  # noqa: E402
from make import FORMAT, in_lines, moved, placed  # noqa: E402
from paper import CAP, Paper, around, pen  # noqa: E402
from parts import Bar, Long, Part, Rod  # noqa: E402
from styles import Luck, looks  # noqa: E402
from title import MARGIN, Title, fields, frame  # noqa: E402
from unsigned import unsigned  # noqa: E402

PAPER = 1191, 842  # A3
AT = {"inch": ((1, 0.75), (2.25, 1.25), (2.25, 0.45), (1, 1.55)), "mm": ((25, 18), (50, 28), (50, 10), (25, 36))}  # where the holes stand
BOX = {"inch": (3, 2, 1.25), "mm": (70, 45, 30)}


@dataclass(frozen=True)
class Cone:
    """A countersink along z: `d` wide at `b`, its upper end, and `small` at `a`."""
    at: tuple
    d: float
    small: float
    a: float
    b: float

    def volume(self):
        return math.pi / 12 * (self.b - self.a) * (self.d**2 + self.d * self.small + self.small**2)

    def middle(self):
        d, s = self.d, self.small
        return *self.at, self.a + (self.b - self.a) * (s * s + 2 * s * d + 3 * d * d) / (4 * (s * s + s * d + d * d))


@dataclass(frozen=True)
class Note:
    """What stands at a leader. `value`: its first size as it is written; `rod`: the round that it points at."""
    rod: Rod
    text: str
    value: float | None
    way: str = "right"
    kind: str = "diameter"
    view: str = "above"
    wide: None = None
    count: int = 1


@dataclass(frozen=True)
class Form:
    about: str
    comes: str  # "part": the part and no mark; "mark": the part or another one, and never without a mark
    unit: str
    first: tuple  # what is cut at the first place, from the top down: (diameter, how deep it ends), None is through
    notes: tuple  # (the words, their first value, at which of the rounds, further things of Note)
    second: tuple = ()  # the same at the second place
    high: float = 0  # another height of the block
    hidden: bool = False  # the views from the side have their hidden lines
    cone: tuple = ()  # (which of `first` is a cone, the diameter at its lower end)
    gone: int | None = None  # which of `first` the drawing does not show
    thin: bool = False  # the second hole is drawn with a thin line, and it has no size
    words: str = ""  # a note for all holes
    outside: float = 0  # of the thread, in mm
    asks: str = "part"  # "depth": only how deep it goes is not sure
    times: int = 1  # the same stands at so many places
    views: tuple = ("front", "side", "above")
    paper: tuple = PAPER


BIG = f"{CBORE} {DIA}"
FORMS = {
    "two-mouths": Form("two counterbores in one note, each with a depth of its own", "part", "inch", ((0.75, 0.25), (0.5, 0.5), (0.25, None)),
                       ((f"{DIA}.25 THRU {BIG}.5 {DEEP}.5 {BIG}.75 {DEEP}.25", 0.25, 2),)),
    "mouth-and-cone": Form("a counterbore and a countersink in one note", "part", "inch", ((0.6, 0.05), (0.5, 0.25), (0.25, None)),
                           ((f"{DIA}.25 THRU {BIG}.5 {DEEP}.25 CSK {DIA}.6 X 90{DEG}", 0.25, 2),), cone=(0, 0.5)),
    "dash-deep": Form("a dash between a whole number and its fraction, before DEEP", "part", "inch", ((0.5, 1.5),),
                      ((f"{DIA}.5 X 1-1/2 DEEP", 0.5, 0),), high=2),
    "deep-dash": Form("the same behind the sign of a depth", "part", "inch", ((0.5, 1.5),), ((f"{DIA}.5 {DEEP}1-1/2", 0.5, 0),), high=2),
    "loose-dash": Form("the same with blanks around the dash: it can mean two things", "mark", "inch", ((0.5, 1.5),),
                       ((f"{DIA}.5 {DEEP} 1 - 1/2", 0.5, 0),), high=2),
    "fraction-deep": Form("a depth that is a fraction, on a sheet in mm", "mark", "mm", ((10, 9.525),), ((f"{DIA}10 {DEEP}3/8", 10, 0),), asks="depth"),
    "fraction-seen": Form("the same, and the other views show it", "mark", "mm", ((10, 9.525),), ((f"{DIA}10 {DEEP}3/8", 10, 0),), hidden=True, asks="depth"),
    "fraction-mouth": Form("a counterbore in fractions, on a sheet in mm", "mark", "mm", ((15.875, 9.525), (10, None)),
                           ((f"{DIA}10 THRU {BIG}5/8 {DEEP}3/8", 10, 1),)),
    "fraction-hole": Form("a hole whose size is a fraction, on a sheet in mm", "mark", "mm", ((9.525, None),), ((f"{DIA}3/8 THRU", 0.375, 0),)),
    "short-word": Form("a short word that names a mouth and is not in the lists, and the mouth is not drawn", "mark", "inch",
                       ((0.5, round(0.125 / math.tan(math.radians(41)), 6)), (0.25, None)),
                       ((f"{DIA}.25 THRU CS .5 X 82{DEG}", 0.25, 1),), cone=(0, 0.25), gone=0),
    "stroke-bore": Form("C/BORE for a counterbore", "mark", "inch", ((0.5, 0.2), (0.25, None)), ((f"{DIA}.25 C/BORE {DIA}.5 X .2 DEEP", 0.25, 1),), asks="depth"),
    "stroke-bore-not-drawn": Form("the same, and the counterbore is not drawn", "mark", "inch", ((0.5, 0.2), (0.25, None)),
                                  ((f"{DIA}.25 C/BORE {DIA}.5 X .2 DEEP", 0.25, 1),), gone=0),
    "all-but": Form("a note for all holes that leaves one out", "mark", "mm", ((8, 12),), ((f"{DIA}8", 8, 0, {"way": "left"}),), second=((10, None),),
                    words=f"ALL HOLES THRU EXCEPT {DIA}8", asks="depth"),
    "two-sizes": Form("two sizes at one round that are nearly the same", "mark", "mm", ((10, None),),
                      ((f"{DIA}10 THRU", 10, 0), (f"{DIA}10.3", 10.3, 0, {"way": "left"}))),
    "numbered-thread": Form("a thread whose size is a number and no inches", "mark", "inch", ((0.19, None),),
                            (("10-32 UNF-2B THRU", None, 0, {"kind": "thread"}),), outside=0.19 * 25.4),
    "dash-thread": Form("a thread whose size has a dash before its fraction", "mark", "inch", ((1.25, None),),
                        (("1-1/4-7 UNC-2B THRU", None, 0, {"kind": "thread"}),), outside=1.25 * 25.4),
    "loose-number": Form("a number behind a cross, and no word says what it is", "mark", "mm", ((6, 12),), ((f"{DIA}6 X 12", 6, 0),)),
    "thin-hole": Form("a hole that is drawn as thin as the lines of the sizes, without any size", "mark", "mm", ((10, None),),
                      ((f"{DIA}10 THRU", 10, 0),), second=((7, None),), thin=True),
}
FORMS |= unsigned(FORMS, Form)


def cuts(form, high):
    """The rods at each place, from the top down, as they are drawn."""
    out = []
    for at, some in zip(AT[form.unit], (form.first,) * form.times if form.times > 1 else (form.first, form.second)):
        top = high
        for d, deep in some:
            low = 0 if deep is None else high - deep
            out.append(Rod(2, at, d, low, top))
            top = low
    return out


def parts_of(form):
    """(the part as it is drawn, the part as it is)"""
    wide, deep, high = BOX[form.unit]
    high = form.high or high
    rods = cuts(form, high)
    (x, y), (x2, y2), (_, y3), (_, y4) = AT[form.unit]
    sizes = [Long("front", (0, 0, 0), (wide, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, high), "left"),
             Long("side", (0, 0, 0), (0, deep, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"), Long("above", (0, 0, 0), (x, y, 0), "below")]
    if form.second and not form.thin or form.times > 1:
        sizes += [Long("above", (wide, 0, 0), (x2, y2, 0), "right"), Long("above", (0, 0, 0), (x2, y2, 0), "below", 1)]
    if form.times > 2:
        sizes += [Long("above", (wide, 0, 0), (x2, y3, 0), "right", 1), Long("above", (0, 0, 0), (x, y4, 0), "left", 1)]
    if form.second and not form.thin:
        sizes += [Note(rods[len(form.first)], f"{DIA}{form.second[0][0]:g}", form.second[0][0])]
    sizes += [Note(rods[n], words, value, count=form.times, **(more[0] if more else {})) for words, value, n, *more in form.notes]
    block = Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep)
    part = lambda some: Part("BLOCK", form.unit, "STEEL", form.views, (block,), tuple(some), tuple(sizes), form.about)
    true = list(rods)
    if form.cone:
        n, small = form.cone
        for i in range(n, len(rods), len(form.first)):
            true[i] = Cone(rods[i].at, rods[i].d, small, rods[i].a, rods[i].b)
    return part(rods), part(true)


class Noted(View):
    """A view with whole notes at its leaders, and without what the form does not show."""

    def __init__(self, s, part, name, asked, k, form):
        super().__init__(s, part, name, asked, k)
        gone = part.cuts[form.gone].d / 2 if form.gone is not None else None
        self.thin = part.cuts[-1] if form.thin else None
        if not form.hidden:
            self.lines = [one for one in self.lines if one[2]]
            self.rounds = [one for one in self.rounds if one[2]]
        self.rounds = [one for one in self.rounds if one[1] != gone and not (self.thin and one[1] == self.thin.d / 2)]

    def draw(self):
        super().draw()
        if self.thin and self.name == "above":
            self.s.ring(*self.flat(self.thin.point(self.thin.b)), self.thin.d / 2 * self.k, self.look["thin"])

    def round(self, one, rows, nth):
        s, size = self.s, self.look["size"]
        x, y = self.leader(one, rows, nth, False, 1)
        x += 3 if one.way == "right" else -3 - s.wide(one.text)
        put = s.put(x, y - CAP / 2 * size, one.text)
        s.is_size(one.text, one.value, one.kind, put, {"circle": [*s.shown(*self.flat(one.rod.point(one.rod.a))), round(one.rod.d / 2 * self.k, 2)]}, count=one.count)


def views_of(s, part, k, form, view):
    names = [{"side": "right" if s.look["angle"] == "third" else "left"}.get(v, v) for v in part.views]
    return {n: view(s, part, n, [one for one in part.sizes if one.view == v], k, form) for n, v in zip(names, part.views)}


def sheet(name, seed=0, form=None, view=Noted, paper=Paper):
    """(the sheet, the truth of its part, the part as it is drawn). `form`, `view`, `paper`: those of dual.py and tongues.py, which have their own."""
    form, luck = form or FORMS[name], Luck(f"note/{name}/{seed}")
    look, (part, true) = looks("tidy", luck), parts_of(form)
    k = {"mm": pen.MM, "inch": pen.INCH}[form.unit]
    scratch, s = paper(*form.paper, look), paper(*form.paper, look)
    reach = {}
    for n, one in views_of(scratch, part, k, form, view).items():
        scratch.measure()
        one.draw()
        reach[n] = scratch.reach
    at = placed(list(reach), reach, look["space"], look["angle"])
    whole = around(*(moved(reach[n], *at[n]) for n in reach))
    title = Title(look, fields(part, look, "1:1", luck), s.width)
    low = MARGIN + title.high + 24
    room = s.width - 2 * MARGIN - 16 - (whole[2] - whole[0]), s.height - MARGIN - 8 - low - (whole[3] - whole[1])
    if min(room) < 0:
        raise ValueError(f"{name}: the paper has no room for it")
    x, y = MARGIN + 8 + room[0] * luck.between(0.1, 0.9) - whole[0], low + room[1] * luck.between(0.2, 0.8) - whole[1]
    frame(s, look)
    title.draw(s, s.width - MARGIN, MARGIN)
    for n, one in views_of(s, part, k, form, view).items():
        one.x, one.y = at[n][0] + x, at[n][1] + y
        one.draw()
    if form.words:
        put = s.put(MARGIN + 12, low - 14, form.words)
        s.is_size(form.words, None, "note", put, {})
        s.labels["sizes"][-1] |= {"holds": "each", "view": None}
    s.labels = {"format": FORMAT, "made": {"note": name, "seed": seed, "comes": form.comes},
                "page": {"width": s.width, "height": s.height, "unit": "point", "from": "top left"},
                "unit": part.unit, "projection": look["angle"], "points_per_unit": round(k, 6), **s.labels}
    truth = true.truth()
    if form.comes == "mark":
        truth |= {"must_ask": form.about, "asks": form.asks}
    if form.outside:
        truth["threads_mm"] = [form.outside] * form.times
    return s, truth, part


def write(out, name, seed=0):
    """The three files; gives the path of the PDF."""
    s, truth, _ = sheet(name, seed)
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"note-{name}-{seed}.pdf"
    path.write_bytes(s.pdf())
    for what, said in (("truth", truth), ("labels", s.labels)):
        path.with_suffix(f".{what}.json").write_text(in_lines(said) + "\n", encoding="utf-8")
    return path


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet whose note at the hole is easily misread.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same sheet")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:34} {form.about}: a {form.comes}" for n, form in FORMS.items()), sep="\n")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
