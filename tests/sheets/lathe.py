"""A made-up turned part as data (#376): a closed outline that turns once around its axis, whose corners may be round, and what is cut
across it. Its volume and its middle follow from sums along the outline, and its views from the same outline. All parts are our own;
none is a real part or a size from a standard. School geometry (Pappus, Green), original code, no packages.
"""

import math
from dataclasses import dataclass, field

from parts import INCH, Part, Rod

STEPS = 720  # of a round, for its sums: Simpson's rule is exact to 1e-12 there


@dataclass(frozen=True)
class Corner:
    """A corner of the outline: `x` along the axis, `r` away from it. `round`: the radius that it has, 0 is sharp."""
    x: float
    r: float
    round: float = 0


def simpson(f, a, b, steps=STEPS):
    h = (b - a) / steps
    return h / 3 * sum((1 if i in (0, steps) else 4 if i % 2 else 2) * f(a + i * h) for i in range(steps + 1))


@dataclass(frozen=True)
class Arc:
    """A round corner: from the angle `start` to `end` in degrees, as the front view shows it above the axis."""
    middle: tuple
    radius: float
    start: float
    end: float

    def at(self, turn):
        a = math.radians(turn)
        return self.middle[0] + self.radius * math.cos(a), self.middle[1] + self.radius * math.sin(a)


@dataclass(frozen=True)
class Lathe:
    """`corners`: the outline with the clock as the front view shows it above the axis, from the left end; the last `inner` of them are
    those of the hollow, which goes back. `pieces`: straight ones (p, q) and rounds, in order, and `hollow` says which are of the hollow."""
    corners: tuple
    inner: int = 0
    pieces: tuple = field(init=False, default=())
    hollow: tuple = field(init=False, default=())

    def __post_init__(self):
        found, first = [], len(self.corners) - self.inner
        cut = [self._cut(i) for i in range(len(self.corners))]
        for i, (_, arc, end) in enumerate(cut):
            if arc:
                found.append((arc, i >= first))
            after = cut[(i + 1) % len(cut)][0]
            if math.dist(end, after) > 1e-9:
                found.append(((end, after), first <= i < len(cut) - 1))
        for name, n in (("pieces", 0), ("hollow", 1)):
            object.__setattr__(self, name, tuple(f[n] for f in found))

    def _cut(self, i):
        """Where the outline comes to this corner, its round, and where it goes on."""
        c = self.corners[i]
        p, before, after = (c.x, c.r), self.corners[i - 1], self.corners[(i + 1) % len(self.corners)]
        if not c.round:
            return p, None, p
        ways = []
        for other in (before, after):
            long = math.hypot(other.x - c.x, other.r - c.r)
            ways.append(((other.x - c.x) / long, (other.r - c.r) / long))
        (a, b), (d, e) = ways
        assert abs(a * d + b * e) < 1e-9, "a round stands at a right corner here"
        start, end = (p[0] + a * c.round, p[1] + b * c.round), (p[0] + d * c.round, p[1] + e * c.round)
        middle = p[0] + (a + d) * c.round, p[1] + (b + e) * c.round
        turn = lambda q: math.degrees(math.atan2(q[1] - middle[1], q[0] - middle[0]))
        low, high = turn(start), turn(end)
        while high - low > 180:
            high -= 360
        while high - low < -180:
            high += 360
        return start, Arc(middle, c.round, low, high), end

    def sums(self):
        """Its volume, and that times how far its middle is along the axis: the sum of pi r r dx around the outline."""
        volume = middle = 0.0
        for piece in self.pieces:
            if isinstance(piece, Arc):
                rate = math.radians(piece.end - piece.start)
                at = lambda t: piece.at(piece.start + t * (piece.end - piece.start))
                dx = lambda t: -piece.radius * math.sin(math.radians(piece.start) + t * rate) * rate
                volume += simpson(lambda t: math.pi * at(t)[1]**2 * dx(t), 0, 1)
                middle += simpson(lambda t: math.pi * at(t)[0] * at(t)[1]**2 * dx(t), 0, 1)
            else:
                (x, r), (y, s) = piece
                volume += math.pi * (y - x) * (r * r + r * s + s * s) / 3
                middle += math.pi * (y - x) * (x * (3 * r * r + 2 * r * s + s * s) + y * (r * r + 2 * r * s + 3 * s * s)) / 12
        return volume, middle

    def long(self):
        return max(c.x for c in self.corners)

    def widest(self):
        return max(c.r for c in self.corners)

    def bores(self):
        """The straight walls of the hollow, each from end to end: a round at its mouth is not of it."""
        walls = [p for p, hollow in zip(self.pieces, self.hollow) if hollow and not isinstance(p, Arc)]
        return [(a, b) for a, b in walls if a[1] == b[1] > 0 and a[0] != b[0]]

    def reaches(self, x, hollow=False):
        """How far the outside is from the axis at x, or with `hollow` the hollow."""
        found = []
        for piece in (p for p, h in zip(self.pieces, self.hollow) if h == hollow):
            if isinstance(piece, Arc):
                off = piece.radius**2 - (x - piece.middle[0])**2
                turns = [math.degrees(math.atan2(s * math.sqrt(off), x - piece.middle[0])) for s in (1, -1)] if off >= 0 else []
                low, high = sorted((piece.start, piece.end))
                found += [piece.at(t)[1] for t in turns if any(low - 1e-6 <= t + n <= high + 1e-6 for n in (-360, 0, 360))]
            else:
                (a, r), (b, s) = piece
                if a != b and min(a, b) - 1e-9 <= x <= max(a, b) + 1e-9:
                    found.append(r + (s - r) * (x - a) / (b - a))
        return max(found, default=0.0)


def turned(steps, bore=0, rounds=None):
    """The outline of steps (diameter, how long) from the left. `bore`: the diameter of a hole from end to end. `rounds`: the radius of the
    corner with this number, counted from the left end along the outside and back through the hole."""
    x, out, rounds = 0, [] if bore else [Corner(0, 0)], rounds or {}
    for d, long in steps:
        out += [Corner(x, d / 2), Corner(x + long, d / 2)]
        x += long
    first = 0 if bore else 1
    out += [Corner(x, bore / 2), Corner(0, bore / 2)] if bore else [Corner(x, 0)]
    return Lathe(tuple(Corner(c.x, c.r, rounds.get(i - first, 0)) for i, c in enumerate(out)), 2 if bore else 0)


@dataclass(frozen=True)
class TurnedPart(Part):
    """`lathe`: as it is drawn; `true`: as it has to come out, when that is another one. `smooth`: does the sheet show where a round
    begins, with a line in the view from the side and a circle in the view of an end?"""
    lathe: Lathe | None = None
    true: Lathe | None = None
    across: tuple = ()  # what is cut across it (crosscuts.py): each has a volume and a middle
    smooth: bool = True
    hidden: bool = True

    def box(self):
        body = self.true or self.lathe
        wide = 2 * body.widest()
        return [0, 0, 0], [body.long(), wide, wide]

    def truth(self):
        mm = INCH if self.unit == "inch" else 1.0
        body = self.true or self.lathe
        volume, along = body.sums()
        r = body.widest()
        sums = [along, volume * r, volume * r]
        for cut in self.across:
            v, middle = cut.volume(), cut.middle()
            volume -= v
            sums = [a - v * m for a, m in zip(sums, middle)]
        exact = lambda some: [round(n * mm, 9) for n in some]
        middle = lambda x: (x, r, r)
        bores = [{"diameter": round(2 * a[1] * mm, 9), "from": exact(middle(a[0])), "to": exact(middle(b[0]))} for a, b in body.bores()]
        holes = [hole for one in (*self.cuts, *self.across) for hole in getattr(one, "holes", lambda one=one: [one])() if isinstance(hole, Rod)]
        found = [{"diameter": round(h.d * mm, 9), "from": exact(h.point(h.a)), "to": exact(h.point(h.b))} for h in holes]
        return {"title": self.title, "unit": self.unit, "volume_mm3": round(volume * mm**3, 6), "box_mm": exact(self.box()[1]),
                "center_of_mass_mm": exact([a / volume for a in sums]), "holes_mm": bores + found}
