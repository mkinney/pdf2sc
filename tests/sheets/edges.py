"""Sheets of one plate whose sizes go to the edge of a hole or to its middle (#572): one form each.

python3 -I tests/sheets/edges.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/edges.py --list                              the forms, and what has to come out

One plate can have its sizes from one edge, from hole to hole, to the edges of its holes, or mixed: the same part each time. Beside these
four ways stand the places where edge and middle are easily mixed up. The parts and their sizes are made up. Original code, no packages.
"""

import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from drawn import View  # noqa: E402
from grooves import Slot  # noqa: E402
from make import save  # noqa: E402
from parts import Bar, Long, Part, Rod, Round  # noqa: E402
from styles import PAINTED, Luck  # noqa: E402
from tapped import laid, main  # noqa: E402

WIDE, HIGH, THICK = 80, 50, 12  # mm
INCH = 0.05  # of a mm of the part, on a sheet in inches
TWO = {"A": (50, 28, 20), "B": (18, 28, 10)}  # the name of a hole: its middle and its diameter
PICTURE = {"picture": "screen", "dpi": 150, **{k: v[0] if isinstance(v, list) else v for k, v in PAINTED.items() if k != "pen"}, "pen": 0.11}


@dataclass(frozen=True)
class Form:
    about: str
    level: str  # sizes from left to right, each `from>to`: 0 and W are the sides of the plate, A the middle of a hole, A- and A+ its edges
    up: str = "0>A"  # the same from below; H is the upper side
    holes: tuple = tuple(TWO.items())
    comes: str = "part"  # "part"; "mark": the part, and never without a mark; "question": no part, or one with a mark
    unit: str = "mm"
    said: tuple = ()  # (a size, the number that stands at it in place of its own)
    short: bool = False  # the middle lines end at the round, and a line for the middle begins at the round too
    wide: float = 0  # the first hole has a counterbore
    slot: bool = False  # in place of the second hole
    picture: bool = False
    cut: float = 0  # so much of the upper right corner is cut off; K is where the cut begins


def holes(**some):
    return tuple(some.items())


def forms():
    one = lambda d: holes(A=(50, 28, d))
    out = {
        "baseline": Form("all from one edge to the middles", "0>B 0>A"),
        "chain": Form("from hole to hole", "0>B B>A"),
        "tangent": Form("to the edges of the holes", "0>B- 0>A-", "0>A- 0>B-"),
        "mixed": Form("to an edge, and then from middle to middle", "0>B- B>A", "0>A-"),
        "far-edge": Form("to the far edges, from the other sides", "B+>W A+>W", "A+>H"),
        "edge-to-edge": Form("between two holes, edge to edge", "0>B B+>A-"),
        "near-to-far": Form("between two holes, from the near edge to the far one", "0>B B->A+"),
        "middle-to-edge": Form("between two holes, from a middle to an edge", "0>B B>A-"),
        "from-edge": Form("from an edge of a hole that has its place by the other edge", "0>B- B+>A-"),
        "both": Form("the middle and the edge of one hole", "0>B 0>A 0>A-", "0>A 0>A-"),
        "both-odd": Form("the same, and the two do not agree", "0>B 0>A 0>A-", "0>A", said=("0>A-", 41), comes="question"),
        "says-middle": Form("a line to the edge, and the number of the middle", "0>B 0>A-", "0>A", said=("0>A-", 50), comes="question"),
        "says-edge": Form("a line to the middle, and the number of the edge", "0>B 0>A", "0>A", said=("0>A", 40), comes="question"),
        "in-line": Form("two holes of different size above each other, each to its own edge", "0>A- 0>C-", "0>A- 0>C", holes(A=(50, 32, 20), C=(50, 10, 8))),
        "in-line-middle": Form("the same, one size for both middles", "0>A", "0>A 0>C", holes(A=(50, 32, 20), C=(50, 10, 8))),
        "same-edge": Form("two holes whose edges are in line, and one size to them", "0>A-", "0>A 0>C", holes(A=(50, 32, 20), C=(44, 10, 8)), comes="mark"),
        "same-size": Form("two equal holes above each other, and one size to their edges", "0>A-", "0>A- 0>C-", holes(A=(50, 36, 12), C=(50, 12, 12))),
        "edge-at-middle": Form("the edge of a hole stands over the middle of another one; each has a size", "0>A 0>C", "0>A 0>C", holes(A=(50, 32, 20), C=(60, 10, 8))),
        "edge-near-middle": Form("the same, and the two are 0.1 mm apart", "0>A 0>C", "0>A 0>C", holes(A=(50, 32, 20), C=(60.1, 10, 8))),
        "edge-only-at-middle": Form("one size to where the edge of a hole stands over the middle of another one", "0>A+", "0>A 0>C", holes(A=(50, 32, 20), C=(60, 10, 8)), comes="mark"),
        "short-middle": Form("middle lines that end at the round, and sizes to the middle", "0>B 0>A", "0>A", short=True),
        "short-edge": Form("middle lines that end at the round, and sizes to the edge", "0>B- 0>A-", "0>A-", short=True),
        "bore-edge": Form("to the edge of a counterbore", "0>A-", "0>A-", one(30), wide=14),
        "bore-inner": Form("to the edge of the hole inside of a counterbore", "0>a-", "0>a-", one(30), wide=14),
        "slot-end": Form("to the end of a slot", "0>B- 0>S- S->S+", "0>B", slot=True),
        "slot-far": Form("to the far end of a slot", "0>B S+>W S->S+", "0>B", slot=True),
        "small-edge": Form("to the edge of a small hole", "0>A-", "0>A-", one(1.5)),
        "small-middle": Form("to the middle of a small hole", "0>A", "0>A", one(1.5)),
        "tiny-edge": Form("to the edge of a hole so small that edge and middle are one place on paper", "0>A-", "0>A-", one(0.3), comes="mark"),
        "tiny-edge-cut": Form("the same beside a corner that is cut off by 0.1 mm: the sheet is looked at larger", "0>A- 0>K", "0>A- 0>K", one(0.3), comes="mark", cut=0.1),
        "tiny-middle": Form("to the middle of such a hole", "0>A", "0>A", one(0.3), comes="mark"),
    }
    out |= {f"inch-{n}": Form(**{**vars(out[n]), "unit": "inch"}) for n in ("baseline", "chain", "tangent", "mixed", "edge-to-edge")}
    return out | {f"picture-{n}": Form(**{**vars(out[n]), "picture": True}) for n in ("baseline", "chain", "tangent", "mixed", "small-edge", "small-middle")}


FORMS = forms()


class Edges(View):
    def centres(self):
        over = self.look["over"]
        if self.form.short:
            self.look["over"] = 0
        super().centres()
        self.look["over"] = over

    def start(self, p, at, way, level):
        if self.form.short:
            for rod in self.part.cuts:
                u, v = self.flat(rod.point(rod.a))
                if self.name == "front" and abs(u - p[0]) + abs(v - p[1]) < 1e-6:
                    return (u if level else v), (v if level else u) + way * rod.d / 2 * self.k
        return super().start(p, at, way, level)


def views_of(s, part, k, form):
    out = {}
    for name, v in (("front", "front"), ("right", "side")):
        out[name] = Edges(s, part, name, [one for one in part.sizes if one.view == v], k)
        out[name].form = form
    return out


def rows(some):
    """Each size with its line, as near to the view as there is room: (from, to, row)."""
    taken, out = [], []
    for name, a, b in sorted(some, key=lambda s: abs(s[2][0] - s[1][0])):
        low, high = sorted((a[0], b[0]))
        row = next(i for i in range(9) if all(r != i or high <= p + 1e-9 or low >= q - 1e-9 for r, p, q in taken))
        taken.append((row, low, high))
        out.append((name, a, b, row))
    return out


def part_of(form):
    by = INCH if form.unit == "inch" else 1
    num = lambda n: round(n * by, 9)
    wide, high, thick = num(WIDE), num(HIGH), num(THICK)
    rods, places = [], {"0": None, "W": None, "H": None}
    for name, (x, z, d) in form.holes:
        if form.slot and name == "A":
            continue
        front = num(4) if form.wide else 0
        rods.append(Rod(1, (num(x), num(z)), num(d), 0, front or thick))
        places[name] = num(x), num(z), num(d) / 2
        if form.wide:
            rods.append(Rod(1, (num(x), num(z)), num(form.wide), front, thick))
            places[name.lower()] = num(x), num(z), num(form.wide) / 2
    slots = [Slot((num(52), num(28)), num(36), num(14), thick)] if form.slot else []
    places |= {"S": (num(52), num(28), num(18))} if slots else {}

    cut = num(form.cut)

    def point(word, k):
        """(how far along, the point in the part)"""
        if word == "K":
            return (wide - cut, (wide - cut, 0, high)) if k == 0 else (high - cut, (wide, 0, high - cut))
        if word in ("0", "W", "H"):
            at = {"0": 0, "W": wide, "H": high}[word]
            return at, ((at, 0, 0) if k == 0 else (0, 0, at))
        x, z, r = places[word[0]]
        off = {"-": -r, "+": r}.get(word[1:], 0)
        p = (x + off, 0, z) if k == 0 else (x, 0, z + off)
        return p[2 * k], p

    sizes = [Long("front", (0, 0, 0), (wide, 0, 0), "above"), Long("front", (wide, 0, 0), (wide, 0, high), "right"), Long("side", (0, 0, 0), (0, thick, 0), "below")]
    for k, (said, side) in enumerate(((form.level, "below"), (form.up, "left"))):
        some = [(one, *(point(w, k) for w in one.split(">"))) for one in said.split()]
        for name, a, b, row in rows(some):
            other = num(form.said[1]) if form.said and name == form.said[0] and k == 0 else None
            sizes.append(Long("front", a[1], b[1], side, row, said=other))
    if slots:
        sizes.append(Long("front", (num(52), 0, num(21)), (num(52), 0, num(35)), "right", 1))
    if form.wide:
        sizes.append(Round("front", rods[1], "right", through=True, wide=rods[0]))
    else:
        same = len({r.d for r in rods}) < len(rods)
        for rod, way in zip(rods[:1] if same else rods, ("right", "left")):
            sizes.append(Round("front", rod, way, through=True, count=len(rods) if same else 1))
    corner = ((wide, high - cut), (wide - cut, high)) if cut else ((wide, high),)
    return Part("PLATE", form.unit, "STEEL", ("front", "side"), (Bar(((0, 0), (wide, 0), *corner, (0, high)), thick),), (*slots, *rods), tuple(sizes), form.about)


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    form = FORMS[name]
    part = part_of(form)
    made = {"edges": name, "seed": seed, "comes": form.comes}
    s = laid(form, made, part, Luck(f"edges/{name}/{seed}"), views_of, more={"arrows": "fill", "first": 34, **(PICTURE if form.picture else {})})
    truth = part.truth()
    if form.comes != "part":
        truth |= {"must_ask": form.about, "asks": "part"}
    return s, truth


def write(out, name, seed=0):
    return save(out, f"edges-{name}-{seed}", *sheet(name, seed), f"edges/{name}/{seed}/picture")


if __name__ == "__main__":
    main("Makes one made-up test sheet of a plate whose sizes go to the edge or to the middle of its holes.", FORMS, write)
