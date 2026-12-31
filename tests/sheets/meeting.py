"""Sheets of parts whose holes end in a slanted face, in a V groove or in another hole (#373): the curve where they meet is drawn, drawn
simply, or left out.

python3 -I tests/sheets/meeting.py <shape>-<unit>-<how> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/meeting.py --list                                            the sheets, and what has to come out

The volume follows from how high each place of a hole reaches: a sum over its round, which test_meeting.py compares with formulas of a
schoolbook. The parts are made up, simple shapes with sizes of our own. Original code, no packages.
"""

import functools
import math
import pathlib
import sys
from dataclasses import dataclass, replace
from typing import Callable

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import laid  # noqa: E402
from drawn import View  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod, Round  # noqa: E402
from solid import VIEWS, dot, go, pieces, seen, span  # noqa: E402
from styles import Luck, looks  # noqa: E402

ROUND = 96  # so many pieces has a curve; a multiple of 4, so that its ends and its middle are among them


@dataclass(frozen=True)
class Reaching:
    """A hole along z whose one end is not flat. `low`, `high`: how high its ends are at (x, y) from its middle; a number is a flat end.
    `a`, `b`: from where to where its rod is cut, which can be more than is there: what is no material takes nothing away."""
    at: tuple
    d: float
    a: float
    b: float
    low: float | Callable
    high: float | Callable
    axis = 2

    def point(self, along):
        return *self.at, along

    def end(self, which, u, v):
        return which(u, v) if callable(which) else which

    @functools.cached_property
    def _sums(self):
        """Volume, and the volume times its middle: rings and turns over the round, each place as high as it is there."""
        rings, turns, r = 400, 720, self.d / 2
        volume, x, y, z = 0.0, 0.0, 0.0, 0.0
        for i in range(rings):
            # The middle of a ring of equal area: so each piece counts the same.
            far = r * math.sqrt((i + 0.5) / rings)
            for j in range(turns):
                turn = 2 * math.pi * (j + 0.5) / turns
                u, v = far * math.cos(turn), far * math.sin(turn)
                low, high = self.end(self.low, u, v), self.end(self.high, u, v)
                volume, x, y, z = volume + high - low, x + u * (high - low), y + v * (high - low), z + (high * high - low * low) / 2
        each = math.pi * r * r / rings / turns
        return volume * each, (x / volume + self.at[0], y / volume + self.at[1], z / volume)

    def volume(self):
        return self._sums[0]

    def middle(self):
        return self._sums[1]

    def ray(self, p, way):
        found = pieces(Rod(2, self.at, self.d, self.a, self.b), p, way)
        return found[0] if found else None

    def lines(self, eye):
        """Where its wall turns away from the eye. An eye above it gets four of them as points, so that lines are cut there."""
        r, (x, y) = self.d / 2, self.at
        ways = [(1, 0), (-1, 0), (0, 1), (0, -1)] if abs(eye[2]) > 0.5 else [(-eye[1], eye[0]), (eye[1], -eye[0])]
        return [((x + r * u, y + r * v, self.end(self.low, r * u, r * v)), (x + r * u, y + r * v, self.end(self.high, r * u, r * v))) for u, v in ways]

    def arcs(self):
        return [((*self.at, n), 2, self.d / 2, 0, 360) for n in (self.low, self.high) if not callable(n)]

    def curve(self):
        """The line at which it ends in what it meets, as points around it."""
        r, (x, y) = self.d / 2, self.at
        which = self.low if callable(self.low) else self.high
        turns = [2 * math.pi * i / ROUND for i in range(ROUND + 1)]
        return [(x + r * math.cos(t), y + r * math.sin(t), which(r * math.cos(t), r * math.sin(t))) for t in turns]


@dataclass(frozen=True)
class Met(Part):
    """`drilled`: the holes as SolidCraft counts them, rods from end to end of their axis."""
    drilled: tuple = ()

    def truth(self):
        mm = INCH if self.unit == "inch" else 1.0
        exact = lambda some: [round(n * mm, 9) for n in some]
        holes = [{"diameter": round(c.d * mm, 9), "from": exact(c.point(c.a)), "to": exact(c.point(c.b))} for c in self.drilled]
        return {**super().truth(), "holes_mm": holes}


def block(wide, high, *more):
    return Long("front", (0, 0, 0), (wide, 0, 0), "below", 1), Long("front", (0, 0, 0), (0, 0, high), "left", 1), *more


def slant(unit):
    """A block whose one upper corner is cut off aslant, and a hole down through the slanted face."""
    wide, deep, high, flat, low, x, y, d = {"mm": (70, 40, 35, 40, 15, 55, 18, 10), "inch": (3, 1.75, 1.5, 1.75, 0.625, 2.375, 0.75, 0.375)}[unit]
    steep = (low - high) / (wide - flat)
    top = lambda u, v: low + steep * (x + u - wide)
    hole = Reaching((x, y), d, 0, high, 0, top)
    body = Bar(((0, 0), (wide, 0), (wide, low), (flat, high), (0, high)), deep)
    return Met("SLANTED BLOCK", unit, "STEEL", ("front", "side", "above"), (body,), (hole,), block(wide, high,
        Long("front", (0, 0, high), (flat, 0, high), "above"), Long("front", (wide, 0, 0), (wide, 0, low), "right"),
        Long("side", (0, 0, 0), (0, deep, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"),
        Round("above", hole, "right", through=True)), "a hole through a slanted face", drilled=(Rod(2, (x, y), d, 0, top(0, 0)),))


def groove(unit):
    """A block with a V groove, and a row of holes from its bottom down."""
    wide, deep, high, left, right, low, d, places = {"mm": (60, 50, 30, 18, 42, 18, 6, (10, 24, 38)), "inch": (2.5, 2.25, 1.25, 0.75, 1.75, 0.75, 0.25, (0.5, 1.125, 1.75))}[unit]
    x = (left + right) / 2
    steep = (high - low) / (right - x)
    holes = tuple(Reaching((x, y), d, 0, high, 0, lambda u, v: low + steep * abs(u)) for y in places)
    body = Bar(((0, 0), (wide, 0), (wide, high), (right, high), (x, low), (left, high), (0, high)), deep)
    return Met("V BLOCK", unit, "STEEL", ("front", "side", "above"), (body,), holes, block(wide, high,
        Long("front", (0, 0, high), (left, 0, high), "above"), Long("front", (left, 0, high), (right, 0, high), "above"),
        Long("front", (0, 0, 0), (x, 0, low), "below"), Long("front", (wide, 0, high), (x, 0, low), "right"),
        Long("side", (0, 0, 0), (0, deep, 0), "below"), Long("above", (0, 0, 0), (x, places[0], 0), "left"),
        *(Long("above", (x, a, 0), (x, b, 0), "left") for a, b in zip(places, places[1:])), Long("above", (0, 0, 0), (x, places[0], 0), "below"),
        Round("above", holes[2], "right", count=3, through=True)), "a row of holes over a V groove", drilled=tuple(Rod(2, h.at, d, 0, low) for h in holes))


def into(unit):
    """A block with a hole from the front to the back, and a blind one from above that ends in its middle."""
    wide, deep, high, x, y, z, d, cross = {"mm": (60, 44, 32, 24, 18, 13, 8, 12), "inch": (2.5, 1.75, 1.25, 1, 0.75, 0.5, 0.25, 0.5)}[unit]
    other = Rod(1, (x, z), cross, 0, deep)
    hole = Reaching((x, y), d, z, high, lambda u, v: z + math.sqrt(cross**2 / 4 - u * u), high)
    body = Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep)
    return Met("OIL BLOCK", unit, "STEEL", ("front", "side", "above"), (body,), (other, hole), block(wide, high,
        Long("front", (0, 0, 0), (x, 0, z), "below"), Long("front", (0, 0, 0), (x, 0, z), "left"),
        Long("side", (0, 0, 0), (0, deep, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"),
        Round("front", other, "right", through=True), Round("above", hole, "right", deep=True)),
               "a blind hole that ends in a cross hole", drilled=(other, Rod(2, (x, y), d, z, high)))


def across(unit, same=False, y=None):
    """A block with a hole from side to side and one from above to below, which meet in the middle of both. `same`: equally wide. `y`: how far
    they are from the front."""
    wide, deep, high, x, usual, z, d, cross = {"mm": (64, 40, 34, 26, 18, 16, 9, 14), "inch": (2.5, 1.75, 1.375, 1, 0.75, 0.625, 0.375, 0.625)}[unit]
    y, cross = usual if y is None else y, d if same else cross
    other = Rod(0, (y, z), cross, 0, wide)
    half = lambda v: math.sqrt(max(cross**2 / 4 - v * v, 0.0))
    upper = Reaching((x, y), d, z, high, lambda u, v: z + half(v), high)
    lower = Reaching((x, y), d, 0, z, 0, lambda u, v: z - half(v))
    body = Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep)
    return Met("CROSS BLOCK", unit, "STEEL", ("front", "side", "above"), (body,), (other, upper, lower), block(wide, high,
        Long("side", (0, 0, 0), (0, deep, 0), "below", 1), Long("side", (0, 0, 0), (0, y, z), "below"), Long("side", (0, 0, 0), (0, y, z), "left"),
        Long("above", (0, 0, 0), (x, y, 0), "below"),
        Round("side", other, "right", through=True), Round("above", upper, "right", through=True)),
               "two holes that cross" + (", equally wide" if same else ""), drilled=(other, Rod(2, (x, y), d, 0, high)))


SHAPES = {"slant": slant, "groove": groove, "into": into, "across": across, "alike": lambda unit: across(unit, True)}
# How the curve is drawn, and what has to come out.
HOWS = {
    "drawn": ("the curve is drawn as it is", "part"),
    "simple": ("a straight line or a part of a circle stands for the curve", "part"),
    "none": ("the curve is left out", "part"),
    "lacks": ("the curve is left out, and a straight edge too", "question"),
    "wrong": ("the curve is drawn, and one straight edge stands at another place", "question"),
    "slot": ("a narrow slot without a size is drawn over the hole, and the sheet is not to scale", "question"),
}
SHEETS = {f"{shape}-{unit}-{how}": (shape, unit, how) for shape in SHAPES for unit in ("mm", "inch") for how in HOWS if how != "slot" or shape == "slant"}


def about(name):
    shape, unit, how = SHEETS[name]
    words, comes = HOWS[how]
    return f"{SHAPES[shape](unit).about}: {words}: a {comes}"


class Meets(View):
    """A view with the curves at which its holes end, in the way that the sheet has them."""

    def __init__(self, s, part, name, asked, k, how, luck):
        super().__init__(s, part, name, asked, k)
        self.runs, self.as_arc = [], luck.pick([True, False])
        self.bent = luck.pick([True, False])  # as curves of the PDF, or as many short lines
        self.slot = how == "slot" and name == "front"
        for hole in (c for c in part.cuts if isinstance(c, Reaching)):
            self.runs += self.curve(hole)
        if how == "simple":
            self.runs = [self.simple(run, looks_so) for run, looks_so in self.runs]
        elif how in ("none", "lacks", "slot"):
            self.runs = []
        if name != "above" and how in ("lacks", "wrong"):
            self.spoil(how)

    def curve(self, hole):
        """The curve in this view in runs that are seen or hidden, each once: one half can lie on the other."""
        eye, right, up = VIEWS[self.name]
        if abs(eye[2]) > 0.5:
            return []  # it lies on the circle of the hole
        ring, near = hole.curve(), span(self.part) * 1e-5
        flat = lambda p: (dot(p, right), dot(p, up))
        looks_at = lambda a, b: seen(self.part, tuple((m + n) / 2 for m, n in zip(a, b)), tuple(n - m for m, n in zip(a, b)), eye, near)
        # Half of it is nearer to the eye. Where the other half lies on the same places, it is drawn once, and seen when one of them is.
        start = next(i for i in range(ROUND) if abs(dot(ring[i], right) - max(dot(p, right) for p in ring)) < 1e-9)
        ring = [ring[(start + i) % ROUND] for i in range(ROUND + 1)]
        halves = [ring[: ROUND // 2 + 1], ring[ROUND // 2:][::-1]]
        same = all(math.dist(flat(a), flat(b)) < 1e-6 for a, b in zip(*halves))
        level = all(abs(edge) < 1e-6 for edge in self.bulge([flat(p) for p in halves[0]]))
        if same and level:
            return []  # seen along the face in which it lies: that has a line there
        if any(all(abs(math.dist(flat(p), c) - r) < 1e-6 for p in ring) for c, r, *_ in self.rounds):
            return []  # seen along the other hole: it lies on the circle of that one
        looks_so = [[looks_at(a, b) for a, b in zip(half, half[1:])] for half in halves]
        if same:
            halves, looks_so = halves[:1], [[a or b for a, b in zip(*looks_so)]]
        out = []
        for half, looked in zip(halves, looks_so):
            assert len(set(looked)) == 1, "a curve that is hidden in part is not drawn yet"
            out.append(([flat(p) for p in half], looked[0]))
        return out

    @staticmethod
    def bulge(run):
        """How far each point of a run lies beside the straight way between its ends."""
        (a, b), (c, d) = run[0], run[-1]
        long = math.hypot(c - a, d - b)
        return [((x - a) * (d - b) - (y - b) * (c - a)) / long for x, y in run]

    def simple(self, run, looks_so):
        """A straight line between its ends, or the part of a circle through its ends and its middle."""
        a, m, c = run[0], run[len(run) // 2], run[-1]
        half, up = math.dist(a, c) / 2, self.bulge([a, m, c])[1]
        # When it bulges as far as it is wide, a circle is hardly simpler.
        if not self.as_arc or abs(up) < 1e-6 or abs(up) > 0.9 * half:
            return [a, c], looks_so
        r = (half * half + up * up) / (2 * abs(up))
        way = [(c[0] - a[0]) / 2 / half, (c[1] - a[1]) / 2 / half]
        out = [way[1] * math.copysign(1, up), -way[0] * math.copysign(1, up)]
        middle = [(a[i] + c[i]) / 2 - out[i] * (r - abs(up)) for i in (0, 1)]
        most = math.asin(half / r)
        turns = [most * (2 * i / 24 - 1) for i in range(25)]
        return [tuple(middle[i] + r * (math.sin(t) * way[i] + math.cos(t) * out[i]) for i in (0, 1)) for t in turns], looks_so

    def spoil(self, how):
        """Takes one wall of a hole away, or draws it at another place. Not in the view in which the slanted face is a line."""
        if self.name == "front" and any(p[0] != q[0] and p[1] != q[1] for p, q, _ in self.lines):
            return
        hole = next(c for c in self.part.cuts if isinstance(c, Reaching))
        eye, right, _ = VIEWS[self.name]
        at = min(dot(p, right) for p, _ in hole.lines(eye))
        is_wall = lambda one: abs(one[0][0] - at) < 1e-6 and abs(one[1][0] - at) < 1e-6
        walls = [one for one in self.lines if is_wall(one)]
        assert walls, "the hole has no wall in this view"
        self.lines = [one for one in self.lines if one not in walls]
        if how == "wrong":
            off = 0.3 * hole.d
            self.lines += [((p[0] - off, p[1]), (q[0] - off, q[1]), there) for p, q, there in walls]

    def draw(self):
        super().draw()
        s, look = self.s, self.look
        for run, there in self.runs:
            s.ink(look["ink"] if there else look["ink_hidden"])
            width, dash = (look["thick"], "") if there else (look["thin"], look["dash"])
            points = [self.on(p) for p in run]
            if len(points) == 2:
                s.line(*points[0], *points[1], width, dash)
            elif self.bent:
                s.out.append(f"{width:.2f} w [{dash}] 0 d {bezier(points)} S")
                s.reaches(*points)
            else:
                s.path(points, width, dash=dash)
        if self.slot:
            self.narrow(next(c for c in self.part.cuts if isinstance(c, Reaching)))
        s.ink((0, 0, 0))

    def narrow(self, hole):
        """A slot with round ends between the walls of the hole: two lines and two halves of a circle, each run into the next one."""
        s, wide, x, r = self.s, self.look["thick"], hole.at[0], 0.15 * hole.d
        s.ink(self.look["ink"])
        low, high = 0.35 * hole.d, 0.95 * hole.d
        for side in (-r, r):
            s.line(*self.on((x + side, low)), *self.on((x + side, high)), wide)
        for z, start in ((low, 180), (high, 0)):
            s.ring(*self.on((x, z)), r * self.k, wide, "", start, start + 180)


def bezier(points):
    """Two curves of a PDF through a run of points, one for each half, with the ways that the run has at their ends."""
    half = len(points) // 2
    out = "{:.3f} {:.3f} m".format(*points[0])
    for some in (points[:half + 1], points[half:]):
        a, b = some[0], some[-1]
        # The points of control that let the curve pass where the run is at a third and at two thirds of its points.
        n = len(some) - 1
        t = [i / n for i in range(n + 1)]
        # Least squares for the two points between the ends.
        w1, w2 = [3 * u * (1 - u)**2 for u in t], [3 * u * u * (1 - u) for u in t]
        aa, ab, bb = sum(x * x for x in w1), sum(x * y for x, y in zip(w1, w2)), sum(y * y for y in w2)
        control = []
        for k in (0, 1):
            rest = [p[k] - (1 - u)**3 * a[k] - u**3 * b[k] for p, u in zip(some, t)]
            p, q = sum(x * y for x, y in zip(w1, rest)), sum(x * y for x, y in zip(w2, rest))
            off = aa * bb - ab * ab
            control.append(((p * bb - q * ab) / off, (q * aa - p * ab) / off))
        (cx, dx), (cy, dy) = control
        out += f" {cx:.3f} {cy:.3f} {dx:.3f} {dy:.3f} {b[0]:.3f} {b[1]:.3f} c"
    return out


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    shape, unit, how = SHEETS[name]
    luck = Luck(f"meeting/{name}/{seed}")
    look, part = looks("tidy", luck), SHAPES[shape](unit)
    look["angle"] = ("third", "first")[seed % 2]
    if how == "slot":  # its depth is another one than its line says
        part = replace(part, sizes=tuple(replace(one, said=1.25 * one.b[1]) if one.view == "side" else one for one in part.sizes))
    s = laid.sheet(part, look, luck, {"meeting": name, "seed": seed, "comes": HOWS[how][1]},
                   lambda on, n, asked, k: Meets(on, part, n, asked, k, how, Luck(f"meeting/{name}/{seed}/{n}")), "NTS" if how == "slot" else "1:1")
    truth = part.truth()
    if HOWS[how][1] == "question":
        truth["must_ask"] = HOWS[how][0]
    return s, truth


def write(out, name, seed=0):
    return laid.save(out, f"meeting-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    laid.main("Makes one made-up test sheet of a part whose holes end in a slanted face, a groove or another hole.", {n: about(n) for n in SHEETS}, write)
