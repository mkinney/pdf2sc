"""The views of a made-up turned part (lathe.py), from its side and from its end, with sizes that only such parts have: two limits at one
diameter, and the radius of a round (#376, #377). The pen, the dimension lines and the leaders are those of drawn.py. Original code,
no packages.
"""

import math
from dataclasses import dataclass

from drawn import View, number
from lathe import Arc
from paper import CAP, DIA
from parts import Long, Rod

SAME = 1e-9
SINK = "\u2335"  # the sign of a countersink; it is drawn here, as the pen does not know it


@dataclass(frozen=True)
class Limits(Long):
    """A diameter given as two limits. `upper`, `lower`: as they are written; `form`: "slash" is one row, "stack" is two."""
    upper: float = 0
    lower: float = 0
    places: int = 3
    form: str = "slash"


@dataclass(frozen=True)
class Radius:
    """A radius at the end of a leader, in one row or more; `rod`: the round of the front view as a rod along y. `hollow`: the round of a shoulder, whose
    leader comes from outside through its middle."""
    rod: Rod
    text: str
    value: float
    way: str = "right"
    hollow: bool = False
    view: str = "front"
    count: int = 1
    wide: None = None
    kind: str = "radius"  # or what else its text is, such as the note of a hole


def outline(lathe):
    """The lines and arcs of the front view above and below the axis: (p, q, seen) and (middle, radius, seen, from, to)."""
    lines, rounds, r = [], [], lathe.widest()
    for piece, hollow in zip(lathe.pieces, lathe.hollow):
        if isinstance(piece, Arc):
            low, high = sorted((piece.start, piece.end))
            low, high = (low + 360, high + 360) if low < 0 else (low, high)
            x, y = piece.middle
            rounds += [((x, r + y), piece.radius, not hollow, low, high), ((x, r - y), piece.radius, not hollow, 360 - high, 360 - low)]
            continue
        (a, b), (c, d) = piece
        if a != c and (b or d):  # the lines across the part come from `across`
            lines += [((a, r + b), (c, r + d), not hollow), ((a, r - b), (c, r - d), not hollow)]
    return lines, rounds


def rims(lathe):
    """The circles in which two faces of the part meet: (x, r, of the hollow, a round begins there)."""
    out = []
    for i, piece in enumerate(lathe.pieces):
        x, r = piece.at(piece.start) if isinstance(piece, Arc) else piece[0]
        smooth = isinstance(lathe.pieces[i - 1], Arc) or isinstance(piece, Arc)
        hollow = lathe.hollow[i] or lathe.hollow[i - 1]
        if r > SAME:
            out.append((round(x, 9), round(r, 9), hollow, smooth))
    return out


def across(lathe, smooth):
    """The upright lines of the front view: ((x, low), (x, high), seen). A round has a line where it begins when the sheet shows that."""
    found, r = {}, lathe.widest()
    for x, rim, hollow, is_smooth in rims(lathe):
        if smooth or not is_smooth:
            found[x, hollow] = max(found.get((x, hollow), 0), rim)
    for piece, hollow in zip(lathe.pieces, lathe.hollow):  # a face has its line, also when it lies between two rounds
        if not isinstance(piece, Arc) and abs(piece[0][0] - piece[1][0]) < SAME:
            x, high = round(piece[0][0], 9), max(piece[0][1], piece[1][1])
            found[x, hollow] = max(found.get((x, hollow), 0), high)
    at_end = lambda x: x < SAME or x > lathe.long() - SAME
    return [((x, r - high), (x, r + high), not hollow) for (x, hollow), high in found.items() if not (hollow and at_end(x))]


def ends(lathe, smooth, name):
    """The circles of the view of an end: (radius, seen). What stands nearer to the eye and is wider hides the outside behind it; a
    hollow is seen as far as it gets narrower. The widest and the narrowest place are seen also when rounds begin there."""
    found, end = {lathe.widest(): True}, lathe.long() if name == "right" else 0
    if lathe.bores():
        found[min(a[1] for a, _ in lathe.bores())] = True
    away = lambda x: abs(x - end)
    for x, r, hollow, is_smooth in rims(lathe):
        if is_smooth and not smooth:
            continue
        before = [o[1] for o in rims(lathe) if o[2] == hollow and away(o[0]) < away(x) - SAME]
        seen = all(o > r - SAME for o in before) if hollow else all(o < r + SAME for o in before)
        found[r] = found.get(r, False) or seen
    return list(found.items())


class Turned(View):
    """The front view, or the view of an end, of a turned part."""

    def __init__(self, s, part, name, asked, k):
        self.s, self.part, self.name, self.asked, self.k, self.look = s, part, name, asked, k, s.look
        body = part.lathe
        r = body.widest()
        if name in ("front", "above"):
            self.lines, self.rounds = outline(body)
            self.lines += across(body, part.smooth)
            wide = body.long()
        else:
            self.lines = []
            self.rounds = [((r if name == "right" else -r, r), radius, seen) for radius, seen in ends(body, part.smooth, name)]
            wide = 2 * r
        for cut in part.across:
            cut.draw(self)
        if not part.hidden:
            self.lines = [one for one in self.lines if one[2]]
            self.rounds = [one for one in self.rounds if one[2]]
        self.low = (0 if name != "left" else -wide), 0
        self.size = wide, 2 * r
        self.x = self.y = 0.0

    def words(self, one):
        if isinstance(one, Limits):
            said = [self.limit(one, n) for n in (one.upper, one.lower)]
            return DIA + "/".join(said)
        return super().words(one)

    def limit(self, one, value):
        words = f"{value:.{one.places}f}"
        return words[1:] if self.part.unit == "inch" and value < 1 and self.look["lead"] == "." else words

    def value(self, one):
        return one.upper if isinstance(one, Limits) else super().value(one)

    def takes(self, one, words):
        rows = words.split("/") if isinstance(one, Limits) and one.form == "stack" else [words]
        return max(super(Turned, self).takes(one, row) for row in rows)

    def write(self, one, x, y, words, turn=0):
        """Two limits above each other stand as two texts, the larger one on top."""
        if not isinstance(one, Limits) or one.form != "stack":
            return super().write(one, x, y, words, turn)
        s, size = self.s, self.look["size"]
        rows, boxes = words.split("/"), []
        for text, up in zip(rows, (0.62 * size, -0.62 * size)):
            a = math.radians(turn)
            boxes.append(s.put(x - up * math.sin(a), y + up * math.cos(a), text, None, turn))
        box = min(b[0] for b in boxes), min(b[1] for b in boxes), max(b[2] for b in boxes), max(b[3] for b in boxes)
        return box, turn, None

    def round(self, one, rows, nth):
        if not isinstance(one, Radius):
            return super().round(one, rows, nth)
        s, size = self.s, self.look["size"]
        said = one.text.split("\n")
        x, y = self.leader(one, rows, nth, one.hollow, len(said))
        wide = [s.wide(row.removeprefix(SINK)) + size * row.startswith(SINK) for row in said]
        x += 3 if one.way == "right" else -3 - max(wide)
        middle = self.flat(one.rod.point(one.rod.a))
        for i, row in enumerate(said):
            u, v = x, y - CAP / 2 * size - i * 1.5 * size
            if row.startswith(SINK):
                s.path([(u + a * size, v + b * size) for a, b in ((0.1, 0.6), (0.45, 0.02), (0.8, 0.6))], 0.5)
                u += size
            put = s.put(u, v, row.removeprefix(SINK))
            s.is_size(row, None if i else one.value, one.kind, put, {"circle": [*s.shown(*middle), round(one.rod.d / 2 * self.k, 2)]}, count=one.count)


def long(view, a, b, side, row=0):
    return Long(view, a, b, side, row)


def wide(lathe, x, side, row=0, **more):
    """The diameter at x, across the front view."""
    r, own = lathe.widest(), lathe.reaches(x)
    return Long("front", (x, 0, r - own), (x, 0, r + own), side, row, round=True, **more)


def radius_of(lathe, n, unit, look_text=None, **more):
    """The size of the round with this number along the outline."""
    arc = [p for p in lathe.pieces if isinstance(p, Arc)][n]
    r = lathe.widest()
    text = look_text or f"R{number(arc.radius, unit, {'lead': '.'})}"
    hollow = math.sin(math.radians((arc.start + arc.end) / 2)) < 0  # its arc lies below its middle
    return Radius(Rod(1, (arc.middle[0], r + arc.middle[1]), 2 * arc.radius, 0, 1), text, arc.radius, hollow=hollow, **more)
