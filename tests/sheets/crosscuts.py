"""Turned parts with a cut across their axis (#378): a pin with a plain, a tapped and a blind hole, a tube with a hole through one wall
or through both, and a shaft with an open slot; from the side alone, with the view of an end, and with a second view from the side,
where the mouth of the hole is a curve, a straight line or a gap. All parts and numbers are made up. The two tap drills are those of
plugin/src/build/thread_table.rs. The volumes are integrals across the cut (school calculus). Original code, no packages.
"""

import math
from dataclasses import dataclass

from drawn import number
from lathe import TurnedPart, simpson, turned
from paper import DEEP, DIA
from parts import Long, Rod
from turned_view import Radius, long, wide

BOTH, ALONE = ("front", "side"), ("front",)
PIN = {"mm": (24, 60, 8, 38, 10), "inch": (1, 2.5, 0.25, 1.5, 0.5)}  # diameter, length, hole, its place, how deep a blind one is
TAP = {"mm": ("M6X1", 5, 6), "inch": ("1/4-20 UNC", 0.201, 0.25)}  # the thread, its drill, its outside
TUBE = {"mm": (40, 24, 50, 8, 30, 10), "inch": (1.5, 1, 2, 0.25, 1.25, 0.3)}  # outside, bore, length, hole, its place, how deep it is drilled
SHAFT = {"mm": (30, 60, 8, 20), "inch": (1.25, 2.5, 0.25, 0.75)}  # diameter, length, how wide the slot is, how long
STEP = {"mm": (32, 22, 18, 40, 6, 44), "inch": (1.25, 0.75, 0.75, 2, 0.25, 2)}  # two diameters with their lengths, hole, its place
CURVE = 24  # pieces of a mouth


@dataclass(frozen=True)
class Across:
    """What all cuts have: the round body with the diameter `outer` that they go through, from the side of the eye of the front view."""
    outer: float

    def chord(self, off, d):
        """Half of how long a line is in a round of this diameter, so far off its middle."""
        return math.sqrt(max(d * d / 4 - off * off, 0))


@dataclass(frozen=True)
class CrossHole(Across):
    """A round hole through the axis at `x`. `bore`: of the body. `floor`: how far beyond the axis it ends, None is through all."""
    d: float
    x: float
    bore: float = 0
    floor: float | None = None
    mouth: str = "curve"  # how the view from above has it: "curve", "line" or "gap"
    widest: float = 0  # of the whole part, when it is wider elsewhere

    @property
    def axis(self):
        """How high the axis is."""
        return max(self.widest, self.outer) / 2

    def _over(self, f):
        """The sum of f over the round, f(z) for a strip at z: with z = r sin t it has no corner at its ends."""
        r = self.d / 2
        return simpson(lambda t: f(r * math.sin(t)) * 2 * (r * math.cos(t))**2, -math.pi / 2, math.pi / 2)

    def spans(self, z):
        """From where to where along y there is material in it, the axis at 0."""
        far, near = self.chord(z, self.outer), self.chord(z, self.bore)
        low, high = [(-far, -near), (near, far)] if self.bore else [(-far, 0), (0, far)]
        if self.floor is None:
            return [low, high]
        return [(a, min(b, self.floor)) for a, b in (low, high) if a < self.floor]

    def volume(self):
        return self._over(lambda z: sum(b - a for a, b in self.spans(z)))

    def middle(self):
        y = self._over(lambda z: sum(b * b - a * a for a, b in self.spans(z)) / 2) / self.volume()
        return self.x, self.axis + y, self.axis

    def holes(self):
        r = self.axis
        return [Rod(1, (self.x, r), self.d, r - self.outer / 2, r + (self.outer / 2 if self.floor is None else self.floor))]

    def draw(self, view):
        r, a = self.axis, self.d / 2
        if view.name == "front":
            view.rounds.append(((self.x, r), a, True))
            return
        walls = self.spans(a)
        if view.name == "above":
            view.lines += [((self.x + s * a, r + p), (self.x + s * a, r + q), False) for p, q in walls for s in (1, -1)]
            self.open(view)
            return
        way = 1 if view.name == "right" else -1
        view.lines += [((way * (r + p), r + s * a), (way * (r + q), r + s * a), False) for p, q in walls for s in (1, -1)]
        if self.floor is not None and abs(self.floor) >= self.bore / 2:
            view.lines.append(((way * (r + self.floor), r - a), (way * (r + self.floor), r + a), False))

    def open(self, view):
        """Its mouths on both sides of the view from above, where the outline ends beside them."""
        r, a = self.axis, self.d / 2
        if self.mouth == "line":
            return
        lines = []
        for p, q, seen in view.lines:
            if seen and p[1] == q[1] and p[1] in (0, 2 * r):
                lines += [(p, (self.x - a, p[1]), seen), ((self.x + a, p[1]), q, seen)]
            else:
                lines.append((p, q, seen))
        view.lines[:] = lines
        if self.mouth == "curve":
            turns = [math.pi * i / CURVE for i in range(CURVE + 1)]
            for s in (1, -1):
                curve = [(self.x - a * math.cos(t), r + s * self.chord(a * math.sin(t), self.outer)) for t in turns]
                view.lines += [(p, q, True) for p, q in zip(curve, curve[1:])]


@dataclass(frozen=True)
class EndSlot(Across):
    """A slot along the axis, open at the right end and through from side to side, with a flat floor across the axis."""
    wide: float
    deep: float
    end: float  # where the part ends

    def volume(self):
        return simpson(lambda z: 2 * self.chord(z, self.outer), -self.wide / 2, self.wide / 2) * self.deep

    def middle(self):
        return self.end - self.deep / 2, self.outer / 2, self.outer / 2

    def holes(self):
        return []

    def draw(self, view):
        r, a, floor = self.outer / 2, self.wide / 2, self.end - self.deep
        if view.name == "front":
            view.lines.remove(((self.end, 0), (self.end, 2 * r), True))
            view.lines += [((self.end, 0), (self.end, r - a), True), ((self.end, r + a), (self.end, 2 * r), True), ((floor, r - a), (floor, r + a), True)]
            view.lines += [((floor, r + s * a), (self.end, r + s * a), True) for s in (1, -1)]
            return
        way, half = (1 if view.name == "right" else -1), self.chord(a, self.outer)
        view.lines += [((way * (r - half), r + s * a), (way * (r + half), r + s * a), view.name == "right") for s in (1, -1)]


def part(title, unit, body, cut, sizes, views, **more):
    return TurnedPart(title, unit, "STEEL", views, (), (), tuple(sizes), "", lathe=body, across=(cut,), **more)


def note(hole, unit, words, value=None, kind="diameter", way="right"):
    """What stands at the leader of a hole."""
    (rod,) = hole.holes()
    value = hole.d if value is None and kind == "diameter" else value
    return Radius(rod, words, value, way, kind=kind)


def at(x, r, unit, said=None):
    """The place of a cut along the axis, above the view."""
    return Long("front", (0, 0, 2 * r), (x, 0, r), "below", said=said)


def pin(unit, words=" THRU", views=BOTH, tapped=False, deep=False, placed=True, said=None, sign=True, mouth="curve", hidden=True):
    d, whole, hole, x, depth = PIN[unit]
    name, drill, _ = TAP[unit]
    body = turned([(d, whole)])
    cut = CrossHole(d, drill if tapped else hole, x, floor=depth - d / 2 if deep else None, mouth=mouth)
    text = f"{name}{words}" if tapped else f"{DIA}{number(hole, unit, {'lead': '.'})}{words}"
    if deep:
        text += f" {DEEP}{number(depth, unit, {'lead': '.'})}"
    sizes = [long("front", (0, 0, 0), (whole, 0, 0), "below", 1), wide(body, 0, "left", sign=sign), note(cut, unit, text, kind="thread" if tapped else "diameter")]
    if placed:
        sizes.append(at(x, d / 2, unit, said))
    return part("CROSS PIN", unit, body, cut, sizes, views, hidden=hidden)


def tube(unit, one=True, views=BOTH, words="", deep=False):
    """`one`: the hole goes through one wall only."""
    d, bore, whole, hole, x, depth = TUBE[unit]
    body = turned([(d, whole)], bore)
    cut = CrossHole(d, hole, x, bore, 0 if one else None)
    text = f"{DIA}{number(hole, unit, {'lead': '.'})}{words}" + (f" {DEEP}{number(depth, unit, {'lead': '.'})}" if deep else "")
    sizes = [long("front", (0, 0, 0), (whole, 0, 0), "below", 1), wide(body, 0, "left"), at(x, d / 2, unit), note(cut, unit, text),
             Long("front", (whole, 0, (d - bore) / 2), (whole, 0, (d + bore) / 2), "right", round=True)]
    return part("CROSS TUBE", unit, body, cut, sizes, views)


def step(unit, views=BOTH):
    big, first, small, second, hole, x = STEP[unit]
    body = turned([(big, first), (small, second)])
    cut = CrossHole(small, hole, x, widest=big)
    whole = first + second
    sizes = [long("front", (0, 0, 0), (whole, 0, 0), "below", 2), long("front", (0, 0, 0), (first, 0, 0), "below", 1), wide(body, 0, "left"), wide(body, whole, "right"),
             at(x, big / 2, unit), note(cut, unit, f"{DIA}{number(hole, unit, {'lead': '.'})} THRU", way="left")]
    return part("CROSS STEP", unit, body, cut, sizes, views)


def shaft(unit, views=BOTH, sized=True):
    d, whole, w, deep = SHAFT[unit]
    body, r = turned([(d, whole)]), d / 2
    sizes = [long("front", (0, 0, 0), (whole, 0, 0), "below", 1), wide(body, 0, "left"), long("front", (whole - deep, 0, r - w / 2), (whole, 0, 0), "below")]
    if sized:
        sizes.append(long("front", (whole, 0, r - w / 2), (whole, 0, r + w / 2), "right"))
    return part("SLOT SHAFT", unit, body, EndSlot(d, w, deep, whole), sizes, views)


def cases():
    """As in turned_limits.py."""
    out = {}
    for unit in ("mm", "inch"):
        for how, views, about in (("", BOTH, "with the view of an end"), ("-alone", ALONE, "from the side alone")):
            out[f"cross-pin{how}-{unit}"] = f"a hole across a pin, {about}", "part", pin(unit, views=views), None
            out[f"cross-tap{how}-{unit}"] = f"a tapped hole across a pin, {about}", "part", pin(unit, views=views, tapped=True), None
            out[f"cross-deep{how}-{unit}"] = f"a hole across a pin that has a depth, {about}", "part", pin(unit, "", views, deep=True), None
            out[f"cross-walls{how}-{unit}"] = f"a hole through both walls of a tube, {about}", "part", tube(unit, False, views, " THRU"), None
            out[f"cross-step{how}-{unit}"] = f"a hole across the smaller end of a stepped shaft, {about}", "part", step(unit, views), None
            out[f"cross-slot{how}-{unit}"] = f"an open slot at the end of a shaft, {about}", "part", shaft(unit, views), None
        out[f"cross-wall-{unit}"] = "a hole through one wall of a tube, and the view of an end shows it", "part", tube(unit), None
        for how, views in (("deep", BOTH), ("alone", ("front",))):
            out[f"cross-wall-{how}-{unit}"] = "a hole through one wall of a tube, with a depth that ends in the bore", "part", tube(unit, True, views, "", True), None
        for mouth in ("curve", "line", "gap"):
            out[f"cross-{mouth}-{unit}"] = f"a hole across a pin and a view from above, with a {mouth} at its mouth", "part", pin(unit, views=("front", "above"), mouth=mouth), None
        out[f"cross-silent-{unit}"] = "a hole across a pin, and only the walls in the view of an end say that it goes through", "part", pin(unit, ""), None
        lacks = "no word and no view says how deep the hole is"
        out[f"cross-open-{unit}"] = f"a hole across a pin, and {lacks}", "marked", pin(unit, "", ALONE), lacks
        lacks = "nothing says where the hole is along the axis"
        out[f"cross-unplaced-{unit}"] = f"a hole across a pin, and {lacks}", "marked", pin(unit, placed=False), lacks
        out[f"cross-wrong-{unit}"] = "the place of the hole is not the one that is drawn", "question", pin(unit, said=PIN[unit][3] * 0.8), "the place does not fit its line"
        lacks = "nothing says that it is round: it can be a flat bar"
        out[f"cross-flat-{unit}"] = f"a hole across a pin from the side alone, without the sign of a diameter, and {lacks}", "question", pin(unit, views=ALONE, sign=False), lacks
        lacks = "the slot has no width"
        out[f"cross-slot-bare-{unit}"] = f"an open slot at the end of a shaft, and {lacks}", "marked", shaft(unit, sized=False), lacks
    return out
