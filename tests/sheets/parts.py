"""Made-up parts as data, for the untidy test sheets (#266): what is added, what is cut away, and which sizes a sheet has to
show. The volume, the box and the holes follow from that, by school arithmetic. All parts are our own; none is a real part or a
size from a standard. Places are in the unit of the part: x to the right, y away from the person, z up, from the lower
left front corner of its box. Original code, no packages.
"""

import math
from dataclasses import dataclass, field

INCH = 25.4


@dataclass(frozen=True)
class Rod:
    """A round body along the axis x, y or z (0, 1, 2), from `a` to `b`; `at`: its middle in the other two."""
    axis: int
    at: tuple
    d: float
    a: float
    b: float

    def volume(self):
        return math.pi / 4 * self.d**2 * (self.b - self.a)

    def point(self, along):
        """A point of its axis."""
        p = list(self.at)
        p.insert(self.axis, along)
        return tuple(p)

    def middle(self):
        return self.point((self.a + self.b) / 2)

    def box(self):
        low, high = list(self.point(self.a)), list(self.point(self.b))
        for k in {0, 1, 2} - {self.axis}:
            low[k] -= self.d / 2
            high[k] += self.d / 2
        return low, high


@dataclass(frozen=True)
class Bar:
    """An outline as the front view shows it, corners (x, z) against the clock, and how deep it goes."""
    corners: tuple
    deep: float

    def _sums(self):
        """Its area, and the area times its middle."""
        area = u = v = 0
        for (a, b), (c, d) in zip(self.corners, self.corners[1:] + self.corners[:1]):
            two = a * d - b * c
            area, u, v = area + two / 2, u + (a + c) * two / 6, v + (b + d) * two / 6
        return area, u, v

    def volume(self):
        return self._sums()[0] * self.deep

    def middle(self):
        area, u, v = self._sums()
        return u / area, self.deep / 2, v / area

    def box(self):
        xs, zs = zip(*self.corners)
        return [min(xs), 0, min(zs)], [max(xs), self.deep, max(zs)]


@dataclass(frozen=True)
class Long:
    """A size between two points of the part. It stands `row` lines away from the view, on that side of it."""
    view: str
    a: tuple
    b: tuple
    side: str
    row: int = 0
    round: bool = False  # a diameter that is seen from the side
    sign: bool = True  # a diameter without its sign, as many sheets of turned parts have it
    said: float | None = None  # another number than it measures: a fault of the sheet
    letter: str = ""  # it stands there and no number; a table has the numbers
    old: tuple = ()  # (another number that stood there and is crossed out, the letter of the change)
    reference: bool = False  # in round brackets: it follows from the others


@dataclass(frozen=True)
class Round:
    """The size of a round at the end of a leader; `rod`: the round that it measures, one of the part's bodies or of its circles."""
    view: str
    rod: Rod
    way: str  # to which side its words go
    count: int = 1
    through: bool = False
    wide: Rod | None = None  # its counterbore
    deep: bool = False  # it says how deep it goes
    note: str = ""  # a word behind it
    letter: str = ""  # as above
    old: tuple = ()  # as above


@dataclass(frozen=True)
class Part:
    title: str
    unit: str
    material: str
    views: tuple
    adds: tuple  # they touch each other and share no room
    cuts: tuple = ()  # each lies in the part, and they share no room
    sizes: tuple = ()
    about: str = field(default="")
    section: tuple = ()  # (the view that a section takes the place of, where it is cut: y for the front view, x for the side view)
    circles: tuple = ()  # rounds that are only drawn: the circle that holes stand on
    table: tuple = ()  # rows of words that stand beside the views, the first one is the head
    items: tuple = ()  # an assembly: a point on each of its parts, in the order of the table
    chains: tuple = ()  # chain lines of their own (middles.py): (view, point, point), a little longer at both ends, or by so many points as a fourth thing says
    notes: tuple = ()  # lines that stand among the notes of the sheet, behind those that the luck has given it (middles.py)

    def box(self):
        lows, highs = zip(*(a.box() for a in self.adds))
        return [min(n) for n in zip(*lows)], [max(n) for n in zip(*highs)]

    def truth(self):
        """What a built part is compared with: in mm, from the lower left front corner of its box."""
        mm = INCH if self.unit == "inch" else 1.0
        exact = lambda some: [round(n * mm, 9) for n in some]
        volume = sum(a.volume() for a in self.adds) - sum(c.volume() for c in self.cuts)
        middle = [(sum(a.volume() * a.middle()[k] for a in self.adds) - sum(c.volume() * c.middle()[k] for c in self.cuts)) / volume for k in range(3)]
        low, high = self.box()
        assert max(map(abs, low)) < 1e-9, "a part begins at its corner"
        holes = [{"diameter": round(c.d * mm, 9), "from": exact(c.point(c.a)), "to": exact(c.point(c.b))} for c in self.cuts if isinstance(c, Rod)]
        return {"title": self.title, "unit": self.unit, "volume_mm3": round(volume * mm**3, 6), "box_mm": exact(high),
                "center_of_mass_mm": exact(middle), "holes_mm": holes}


def washer():
    ring, hole = Rod(1, (17, 17), 34, 0, 4), Rod(1, (17, 17), 13, 0, 4)
    return Part("WASHER", "mm", "STEEL", ("front", "side"), (ring,), (hole,), (
        Round("front", ring, "right"), Round("front", hole, "left", through=True),
        Long("side", (0, 0, 0), (0, 4, 0), "below")), "a flat ring", ("side", 17))


def bushing():
    r = 1.875 / 2
    collar, tube, bore = Rod(0, (r, r), 1.875, 0, 0.25), Rod(0, (r, r), 1.25, 0.25, 2), Rod(0, (r, r), 0.75, 0, 2)
    return Part("BUSHING", "inch", "BRONZE", ("front", "side"), (collar, tube), (bore,), (
        Long("front", (0, 0, 0), (0.25, 0, 0), "below"), Long("front", (0, 0, 0), (2, 0, r - 0.625), "below", 1),
        Long("front", (0, 0, 0), (0, 0, 2 * r), "left", round=True),
        Long("front", (2, 0, r - 0.625), (2, 0, r + 0.625), "right", round=True),
        Round("side", bore, "right", through=True)), "a tube with a collar", ("front", r))


def pin():
    head, neck, tip = Rod(0, (12, 12), 24, 0, 18), Rod(0, (12, 12), 16, 18, 48), Rod(0, (12, 12), 10, 48, 62)
    return Part("STEPPED PIN", "mm", "STEEL", ("front", "side"), (head, neck, tip), (), (
        Long("front", (0, 0, 0), (18, 0, 0), "below"), Long("front", (18, 0, 0), (48, 0, 4), "below"),
        Long("front", (0, 0, 0), (62, 0, 7), "below", 1), Long("front", (0, 0, 0), (0, 0, 24), "left", round=True),
        Long("front", (62, 0, 7), (62, 0, 17), "right", round=True),
        Long("front", (48, 0, 4), (48, 0, 20), "right", 1, round=True)), "three diameters")


def plate():
    small = [Rod(1, (x, z), 0.281, 0, 0.375) for z in (0.5, 2.25) for x in (0.5, 4)]
    large = Rod(1, (1.75, 1.25), 0.875, 0, 0.375)
    return Part("BASE PLATE", "inch", "ALUMINUM", ("front", "side"),
                (Bar(((0, 0), (4.5, 0), (4.5, 2.75), (0, 2.75)), 0.375),), (*small, large), (
        Long("front", (0, 0, 0), (0.5, 0, 0.5), "below"), Long("front", (0.5, 0, 0.5), (4, 0, 0.5), "below"),
        Long("front", (0, 0, 0), (1.75, 0, 1.25), "below", 1), Long("front", (0, 0, 0), (4.5, 0, 0), "below", 2),
        Long("front", (4.5, 0, 0), (4, 0, 0.5), "right"), Long("front", (4, 0, 0.5), (4, 0, 2.25), "right"),
        Long("front", (0, 0, 0), (0, 0, 2.75), "left", 1), Long("front", (0, 0, 0), (1.75, 0, 1.25), "left"),
        Long("side", (0, 0, 0), (0, 0.375, 0), "below"),
        Round("front", small[3], "right", count=4, through=True), Round("front", large, "left", through=True)),
                "a plate with four holes and a larger one", ("side", 1.75))


def bracket():
    foot = [Rod(2, (44, y), 7, 0, 8) for y in (12, 28)]
    wall = Rod(0, (14, 30), 11, 0, 8)
    return Part("ANGLE BRACKET", "mm", "STEEL", ("front", "side", "above"),
                (Bar(((0, 0), (60, 0), (60, 8), (8, 8), (8, 45), (0, 45)), 40),), (*foot, wall), (
        Long("front", (0, 0, 0), (60, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, 45), "left"),
        Long("front", (60, 0, 0), (60, 0, 8), "right"), Long("front", (0, 0, 45), (8, 0, 45), "above"),
        Long("side", (0, 0, 0), (0, 14, 30), "below"), Long("side", (0, 0, 0), (0, 40, 0), "below", 1),
        Long("side", (0, 40, 0), (0, 14, 30), "right"),
        Long("above", (0, 0, 0), (44, 12, 0), "below"), Long("above", (60, 0, 0), (44, 12, 0), "right"),
        Long("above", (44, 12, 0), (44, 28, 0), "right"),
        Round("side", wall, "right", through=True), Round("above", foot[1], "right", count=2, through=True)),
                "an angle with a hole beside the middle of its wall", ("front", 28))


def block():
    hole, wide = Rod(2, (1, 0.75), 0.406, 0, 0.875), Rod(2, (1, 0.75), 0.688, 0.875, 1.25)
    return Part("BLOCK", "inch", "STEEL", ("front", "side", "above"),
                (Bar(((0, 0), (3, 0), (3, 1.25), (0, 1.25)), 2),), (hole, wide), (
        Long("front", (0, 0, 0), (3, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, 1.25), "left"),
        Long("side", (0, 0, 0), (0, 2, 0), "below"), Long("above", (0, 0, 0), (1, 0.75, 0), "left"),
        Long("above", (0, 0, 0), (1, 0.75, 0), "below"), Round("above", hole, "right", through=True, wide=wide)),
                "a block with a counterbored hole beside its middle", ("front", 0.75))


def post():
    foot, shank, top = Rod(2, (20, 20), 40, 0, 11), Rod(2, (20, 20), 23, 11, 52), Rod(2, (20, 20), 15, 52, 67)
    bore = Rod(2, (20, 20), 6, 0, 67)
    return Part("STANDING POST", "mm", "STEEL", ("front", "above"), (foot, shank, top), (bore,), (
        Long("front", (0, 0, 0), (40, 0, 0), "below", round=True, sign=False),
        Long("front", (12.5, 0, 67), (27.5, 0, 67), "above", round=True, sign=False),
        Long("front", (8.5, 0, 52), (31.5, 0, 52), "above", 1, round=True, sign=False),
        Long("front", (40, 0, 0), (40, 0, 11), "right"), Long("front", (40, 0, 11), (31.5, 0, 52), "right"),
        Long("front", (40, 0, 0), (27.5, 0, 67), "right", 1), Round("above", bore, "right", through=True)),
                "a turned part that stands, its diameters without their sign")


PARTS = {"washer": washer, "bushing": bushing, "pin": pin, "plate": plate, "bracket": bracket, "block": block}
