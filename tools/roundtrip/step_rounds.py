"""The round things of a part as a shop names them, for the second maker of drawings (#415): holes with their depth, counterbore and
countersink, bosses and radii; and which of them share one note such as "4X". Plain geometry. Original code."""

import math

from build123d import Edge, Vector
from step_part import ROUND, SAME, plus

BESIDE = 0.02  # mm beside a face it is asked where the material is
DRILL = math.tan(math.radians(59))  # the point of a usual drill: nobody writes it down


class Round:
    """Round faces with one axis and one radius. `low`, `high`: where they end along the axis."""

    def __init__(self, face):
        self.axis, self.at, self.r, self.name, self.faces = face.axis, face.at, face.r, face.own["r"], [face]
        self.hole = face.out < 0
        self.floors, self.through, self.wide, self.cone, self.tip = (), False, None, None, None

    def close(self):
        ends = [f.low_high(self.axis) for f in self.faces]
        self.low, self.high = min(e[0] for e in ends), max(e[1] for e in ends)
        spans = {}  # two halves of one round, or two pieces of it behind each other
        for f, (a, b) in zip(self.faces, ends):
            for c in {round(a, 2), round(b, 2)}:
                spans[c] = spans.get(c, 0.0) + f.turn
        self.turn = min(2 * math.pi, max(spans.values()))
        self.full = self.turn > ROUND
        return self

    def point(self, along, off=0.0, turn=0.0):
        b, c = [a for a in range(3) if a != self.axis]
        p = [0.0, 0.0, 0.0]
        p[self.axis], p[b], p[c] = along, self.at[b] + off * math.cos(turn), self.at[c] + off * math.sin(turn)
        return Vector(*p)

    @property
    def middle(self):
        """Its place on a view that looks along the axis."""
        return tuple(self.at[a] for a in range(3) if a != self.axis)


def rounds_of(part):
    """All rounds that lie along x, y or z; the holes among them know their floors, and what widens their mouth."""
    found = {}
    for f in part.faces:
        if f.kind == "cylinder" and f.axis is not None:
            found.setdefault((f.own["r"], f.out), []).append(f)
    rounds = []
    for faces in found.values():
        one = Round(faces[0])
        one.faces = faces
        rounds.append(one.close())
    is_in = lambda p: part.solid.is_inside(p)
    for r in rounds:
        if not (r.hole and r.full):
            continue
        turns = (0.4, 2.0, 3.6, 5.2)
        floors = []
        for way, end in ((-1, r.low), (1, r.high)):
            if all(is_in(r.point(end + way * BESIDE, r.r - BESIDE, t)) for t in turns):
                floors.append(way)
        r.floors = tuple(floors)
        r.through = not floors and is_free(part, r)
    turns = {}  # some programs cut a round into two halves
    for f in part.faces:
        if f.kind == "cone" and f.axis is not None and f.out < 0:
            turns.setdefault(f.own["high"], []).append(f)
    for cones in turns.values():
        f = cones[0]
        if sum(g.turn for g in cones) > ROUND:
            low, high = f.low_high(f.axis)
            for r in rounds:
                if r.hole and r.full and r.axis == f.axis and math.dist(r.middle, tuple(f.at[a] for a in range(3) if a != f.axis)) < SAME:
                    top = max(abs(z - f.at[f.axis]) * abs(f.tan) for z in (low, high))
                    meets = min(abs(low - r.high), abs(high - r.low)) < SAME
                    if meets and abs(top - r.r) < SAME:
                        r.tip = f  # what the drill leaves
                    elif meets and top > r.r:
                        r.cone = f
    for small in rounds:
        for large in rounds:
            if small.hole and large.hole and small.full and large.full and small.axis == large.axis and math.dist(small.middle, large.middle) < SAME:
                meets = min(abs(small.high - large.low), abs(small.low - large.high)) < SAME
                if meets and small.r < large.r < 3 * small.r and (large.high - large.low) < 4 * large.r and (small.wide is None or large.r < small.wide.r):
                    small.wide = large
    return rounds


def is_free(part, r):
    """Is the way of the hole free from one side of the part to the other, as wide as the hole is? The kernel says how near the material comes to
    the axis: a thin wall, a smaller hole in the next wall and a step inside of the bore all come nearer than the radius."""
    axis = Edge.make_line(r.point(-1.0), r.point(float(part.box[r.axis]) + 1.0))
    return part.solid.distance_to(axis) > r.r - BESIDE


class Word:
    """A piece of a note: `form` (diameter, radius, depth, wide, deep, sink, angle), its value in mm or degrees, and what it says of the unknowns."""

    def __init__(self, form, value, row):
        self.form, self.value, self.row = form, value, row


def words_of(part, r, station):
    """The note at a round. `station(axis, value)`: how that place moves."""
    words = [Word("diameter" if r.full or r.turn > 3.6 else "radius", 2 * r.r if r.full or r.turn > 3.6 else r.r, {r.name: 2.0 if r.full or r.turn > 3.6 else 1.0})]
    if not (r.hole and r.full):
        return words

    def deep(low, high, form):
        a, b = station(r.axis, low), station(r.axis, high)
        return Word(form, high - low, plus((1, b), (-1, a))) if a and b else None

    if len(r.floors) == 1 or r.tip is not None:
        if one := deep(r.low, r.high, "depth"):  # else it begins in a curved face, and a view has to say where it ends
            words.append(one)
        if r.tip is not None and abs(abs(r.tip.tan) - DRILL) > 1e-3:
            words.append(Word("point", 2 * math.degrees(math.atan(abs(r.tip.tan))), {r.tip.own["tan"]: math.copysign(2 * math.degrees(1) / (1 + r.tip.tan**2), r.tip.tan)}))
    if r.wide is not None:
        w = r.wide
        words += [Word("wide", 2 * w.r, {w.name: 2.0}), *filter(None, [deep(w.low, w.high, "deep")])]
    if r.cone is not None:
        f = r.cone
        z = max(f.low_high(r.axis), key=lambda z: abs(z - f.at[r.axis]))
        off, mouth = z - f.at[r.axis], station(r.axis, z)
        if mouth is None:
            return words
        sign = math.copysign(1, off * f.tan)
        rim = plus((2 * sign * f.tan, mouth), (2 * sign, {f.own["high"]: -f.tan, f.own["tan"]: off}))
        words += [Word("sink", 2 * abs(off * f.tan), rim), Word("angle", 2 * math.degrees(math.atan(abs(f.tan))), {f.own["tan"]: math.copysign(2 * math.degrees(1) / (1 + f.tan**2), f.tan)})]
    return words


def on_a_circle(group, rounds):
    """(middle round, radius, first angle) when three or more equal rounds lie evenly on a circle about another round, one of them at a plain angle."""
    if len(group) < 3:
        return None
    n = len(group)
    mean = [sum(r.middle[i] for r in group) / n for i in (0, 1)]
    hub = next((r for r in rounds if r.axis == group[0].axis and r.full and r not in group and math.dist(r.middle, mean) < SAME), None)
    if hub is None:
        return None
    far = [math.dist(r.middle, hub.middle) for r in group]
    if max(far) - min(far) > SAME or min(far) < SAME:
        return None
    turns = sorted(math.degrees(math.atan2(r.middle[1] - hub.middle[1], r.middle[0] - hub.middle[0])) % 360 for r in group)
    if any(abs((b - a) % 360 - 360 / n) > 0.02 for a, b in zip(turns, turns[1:] + turns[:1])):
        return None
    if not any(abs(t / 45 - round(t / 45)) < 1e-3 for t in turns):
        return None
    return hub, far[0]
