"""Countersinks (#379): a plate and a turned part, each with the word and with the sign, with two angles, at the far side, on both sides, at a
tapped hole with and without a size, and with a sheet that leaves something out. All parts and numbers are made up; the two tap drills
are those of plugin/src/build/thread_table.rs. A cone is a third of its base times its height. Original code, no packages.
"""

import dataclasses
import math
from dataclasses import dataclass

from crosscuts import TAP
from drawn import number
from lathe import Corner, Lathe, TurnedPart
from paper import DEG, DIA
from parts import Bar, Long, Part, Rod
from solid import VIEWS, dot
from turned_view import SINK, Radius, Turned, long, wide

PLATE = {"mm": (70, 45, 12, 6, 12, 25, 18), "inch": (3, 2, 0.5, 0.25, 0.5, 1, 0.75)}  # wide, high, thick, hole, its mouth, its place
RING = {"mm": (40, 30, 10, 16), "inch": (1.5, 1.25, 0.375, 0.625)}  # outside, long, hole, its mouth
MOUTH = {"mm": 8, "inch": 0.375}  # of the tapped hole
NEAR, FAR = (True, False), (False, True)
EDGES = "CENTERED BETWEEN EDGES"


@dataclass(frozen=True)
class Sink:
    """A cone: `d` wide at `mouth`, a place along `axis`, and `small` at `floor`."""
    axis: int
    at: tuple
    d: float
    small: float
    mouth: float
    floor: float

    def volume(self):
        return math.pi / 12 * abs(self.floor - self.mouth) * (self.d**2 + self.d * self.small + self.small**2)

    def middle(self):
        d, s = self.d, self.small
        along = self.floor + (self.mouth - self.floor) * (s * s + 2 * s * d + 3 * d * d) / (4 * (s * s + s * d + d * d))
        p = list(self.at)
        p.insert(self.axis, along)
        return tuple(p)


def deep(d, small, turn):
    """How deep a cone with this full angle is."""
    return (d - small) / 2 / math.tan(math.radians(turn / 2))


@dataclass(frozen=True)
class SunkPlate(Part):
    """`cuts` are the holes from face to face, as the views have them. `ends`: has the hole a mouth at the front, and one at the back?"""
    lathe = None
    d: float = 0
    turn: float = 90
    ends: tuple = NEAR
    circle: bool = True  # the view of the hole has the outer circle
    cone: bool = True  # the view from the side has the cone
    hidden: bool = True

    def drawer(self):
        return SunkView

    def sinks(self, hole):
        h = deep(self.d, hole.d, self.turn)
        both = Sink(1, hole.at, self.d, hole.d, 0, h), Sink(1, hole.at, self.d, hole.d, hole.b, hole.b - h)
        return [one for one, there in zip(both, self.ends) if there]

    def truth(self):
        cuts = []
        for hole in self.cuts:
            h = deep(self.d, hole.d, self.turn)
            cuts += [dataclasses.replace(hole, a=h if self.ends[0] else 0, b=hole.b - h if self.ends[1] else hole.b), *self.sinks(hole)]
        return Part(self.title, self.unit, self.material, self.views, self.adds, tuple(cuts)).truth()


class SunkView(Turned):
    """The front view of a plate, or its view from the side."""

    def __init__(self, s, part, name, asked, k):
        super(Turned, self).__init__(s, part, name, asked, k)
        for hole in part.cuts:
            for sink in part.sinks(hole):
                self.sunk(hole, sink)
        if not part.hidden:
            self.lines = [one for one in self.lines if one[2]]
            self.rounds = [one for one in self.rounds if one[2]]

    def sunk(self, hole, sink):
        _, right, up = VIEWS[self.name]
        flat = lambda y, off: (dot((hole.at[0], y, hole.at[1] + off), right), dot((hole.at[0], y, hole.at[1] + off), up))
        if self.name == "front":
            seen = sink.mouth == 0
            if self.part.circle and (seen or not self.part.ends[0]):
                self.rounds.append((flat(0, 0), sink.d / 2, seen))
            return
        if not self.part.cone:
            return
        r, wide = hole.d / 2, sink.d / 2
        same = lambda p, q: math.dist(p, q) < 1e-9
        for i, (p, q, seen) in enumerate(self.lines):  # the wall ends where the cone begins
            for off in (r, -r):
                end, floor = flat(sink.mouth, off), flat(sink.floor, off)
                if not seen and abs(p[1] - q[1]) < 1e-9 and (same(p, end) or same(q, end)):
                    self.lines[i] = (floor if same(p, end) else p, floor if same(q, end) else q, seen)
        self.lines += [(flat(sink.floor, s * r), flat(sink.mouth, s * wide), False) for s in (1, -1)]
        self.lines.append((flat(sink.floor, -r), flat(sink.floor, r), False))


@dataclass(frozen=True)
class SunkRing(TurnedPart):
    """A ring whose hole along the axis has a mouth. The view of an end is from the left in first-angle projection, and `for_angle` puts
    the mouth `ends` where that view sees it, or where it does not."""
    d: float = 0
    turn: float = 90
    ends: tuple = NEAR
    circle: bool = True
    cone: bool = True

    def drawer(self):
        return RingView

    def for_angle(self, angle):
        first, last = self.ends if angle == "first" else self.ends[::-1]
        r, bore, whole, h = self.lathe.widest(), self.lathe.bores()[0][0][1], self.lathe.long(), deep(self.d, 2 * self.lathe.bores()[0][0][1], self.turn)
        right = [Corner(whole, self.d / 2), Corner(whole - h, bore)] if last else [Corner(whole, bore)]
        left = [Corner(h, bore), Corner(0, self.d / 2)] if first else [Corner(0, bore)]
        sunk = Lathe((Corner(0, r), Corner(whole, r), *right, *left), len(right) + len(left))
        return dataclasses.replace(self, lathe=sunk if self.cone else self.lathe, true=sunk)


class RingView(Turned):
    def __init__(self, s, part, name, asked, k):
        super().__init__(s, part, name, asked, k)
        mouth = part.d / 2
        if name != "front":
            self.rounds = [one for one in self.rounds if part.circle or abs(one[1] - mouth) > 1e-9]
            if part.circle and not part.cone:
                self.rounds.append((self.rounds[0][0], mouth, True))


def said(unit, hole, mouth, turn, sign=False, word="CSK", tapped=False, behind=""):
    """The note in one row with the word, or in two rows with the sign. `turn`: None says no angle."""
    short = lambda value: number(value, unit, {"lead": "."})
    first = f"{TAP[unit][0]} THRU" if tapped else f"{DIA}{short(hole)} THRU"
    if mouth is None:
        return first
    angle = f" X {turn}{DEG}" if turn else ""
    return f"{first}\n{SINK}{DIA}{short(mouth)}{angle}{behind}" if sign else f"{first} {word} {DIA}{short(mouth)}{angle}{behind}"


def holes_of(unit, tapped):
    d, mouth = (PLATE[unit][3:5], RING[unit][2:4])[0]
    return (TAP[unit][1], MOUTH[unit]) if tapped else (d, mouth)


def plate(unit, turn=90, tapped=False, sized=True, note_turn="same", place=True, four=False, middle="", off=0, **how):
    """`note_turn`: what the note says of the angle. `middle`: a sentence about the place, and no size of it."""
    more = {n: how.pop(n) for n in ("sign", "word", "behind") if n in how}
    w, h, t, _, _, x, z = PLATE[unit]
    d, mouth = holes_of(unit, tapped)
    if middle:
        x, z = w / 2 + off, h / 2
    places = [(x, z)] if not four else [(a, b) for a in (x, w - x / 2) for b in (z / 2, h - z / 2)]
    holes = [Rod(1, p, d, 0, t) for p in places]
    (x, z) = places[0]
    text = said(unit, d, mouth if sized else None, turn if note_turn == "same" else note_turn, tapped=tapped, **more) + (f" {middle}" if middle else "")
    if four:
        text = f"4X {text}"
    sizes = [Long("front", (0, 0, 0), (w, 0, 0), "below", 1), Long("front", (0, 0, 0), (0, 0, h), "left", 1), Long("side", (0, 0, 0), (0, t, 0), "below"),
             Radius(holes[-1], text, None if tapped else d, kind="thread" if tapped else "diameter", count=len(holes))]
    if place and not middle:
        sizes += [Long("front", (0, 0, 0), (x, 0, z), "below"), Long("front", (0, 0, 0), (x, 0, z), "left")]
    if four:
        (u, v) = places[-1]
        sizes += [Long("front", (x, 0, z), (u, 0, z), "below"), Long("front", (x, 0, z), (x, 0, v), "left")]
    return SunkPlate("SUNK PLATE", unit, "STEEL", ("front", "side"), (Bar(((0, 0), (w, 0), (w, h), (0, h)), t),), tuple(holes), tuple(sizes), d=mouth, turn=turn, **how)


def ring(unit, turn=90, tapped=False, sized=True, note_turn="same", **how):
    more = {n: how.pop(n) for n in ("sign", "word", "behind") if n in how}
    outside, whole, d, mouth = RING[unit]
    if tapped:
        d, mouth = holes_of(unit, True)
    r = outside / 2
    body = Lathe((Corner(0, r), Corner(whole, r), Corner(whole, d / 2), Corner(0, d / 2)), 2)
    text = said(unit, d, mouth if sized else None, turn if note_turn == "same" else note_turn, tapped=tapped, **more)
    sizes = long("front", (0, 0, 0), (whole, 0, 0), "below"), wide(body, 0, "left"), Radius(Rod(0, (r, r), d, 0, whole), text, None if tapped else d, view="side", kind="thread" if tapped else "diameter")
    return SunkRing("SUNK RING", unit, "STEEL", ("front", "side"), (), (), sizes, lathe=body, d=mouth, turn=turn, **how)


def cases():
    """As in turned_limits.py."""
    out = {}
    for unit in ("mm", "inch"):
        for name, make, what in (("plate", plate, "a plate"), ("ring", ring, "a turned part")):
            add = lambda case, about, comes, why=None, **how: out.__setitem__(f"sink-{name}-{case}-{unit}", (f"{what} with a countersink, {about}", comes, make(unit, **how), why))
            add("word", "with the word CSK", "part")
            add("sign", "with its sign in a row of its own", "part", sign=True)
            add("angle", "with the word CSINK and 82 degrees", "part", turn=82, word="CSINK")
            add("back", "at the side that is not seen", "part", ends=FAR)
            add("both", "on both sides", "part", ends=(True, True), behind=" BOTH SIDES")
            add("tap", "at a tapped hole", "part", tapped=True)
            lacks = "the countersink has no size"
            add("tap-bare", f"at a tapped hole, and {lacks}", "marked", lacks, tapped=True, sized=False)
            add("bare", "whose outer circle is left out, and the view from the side has the cone", "part", circle=False)
            lacks = "no view shows at which side it is"
            add("unseen", f"that is only in the note: {lacks}", "marked", lacks, circle=False, cone=False)
            lacks = "the note has no angle"
            add("lines", f"and {lacks}: the view from the side shows it", "marked", lacks, note_turn=None)
            add("open", f"and {lacks}, and no view shows it", "question", lacks, note_turn=None, hidden=False)
            add("wrong", "and its angle is not the one that is drawn", "question", "the angle does not fit its lines", turn=60, note_turn=90)
        four = {"four": ("four times", "part", None, {"four": True}), "middle": ("and a sentence says that the hole is in the middle", "part", None, {"middle": EDGES}),
                "plain": ("", "part", None, {"middle": EDGES, "sized": False, "ends": (False, False)}),
                "off": ("and a sentence says that the hole is in the middle, where it is not", "question", "the sentence does not fit the lines", {"middle": EDGES, "off": PLATE[unit][0] / 7})}
        for case, (about, comes, why, how) in four.items():
            what = f"a plate with a countersink, {about}" if about else "a plate with a plain hole, and a sentence says that it is in the middle"
            out[f"sink-plate-{case}-{unit}"] = what, comes, plate(unit, **how), why
    return out
