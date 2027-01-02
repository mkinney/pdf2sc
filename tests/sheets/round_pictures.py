"""Sheets of round parts with a picture of the part beside the views, and sheets with a size at a dashed circle (#637).

python3 -I tests/sheets/round_pictures.py <part>-<eye>-<lines> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/round_pictures.py --list                                            the sheets, and what has to come out

In a picture of a round part each circle is an ellipse. Where the eye stands says how its long way lies, and programs write it as curves, as
one line of many steps, or each step as a line of its own. Even seeds are in third angle, odd ones in first. The parts are made up, simple
shapes with sizes of our own. School geometry: what an eye sees comes from solid.py, as for the views. Original code, no packages.
"""

import dataclasses
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import laid  # noqa: E402
from drawn import View  # noqa: E402
from parts import Long, Part, Rod, Round, washer  # noqa: E402
from solid import cross, dot, edges, go, seen, span, unit  # noqa: E402
from styles import Luck, looks  # noqa: E402


def lying(angle, long):
    """Where a place along a part is, counted from the end that the view of the end does not show."""
    return (lambda n: n) if angle == "third" else (lambda n: long - n)


def rod(x, r, d, a, b):
    return Rod(0, (r, r), d, *sorted((x(a), x(b))))


def disc(angle):
    r, x = 31, lying(angle, 9)
    plate, bore, circle = rod(x, r, 62, 0, 9), rod(x, r, 18, 0, 9), rod(x, r, 44, 0, 9)
    small = [Rod(0, (r + u, r + v), 7, 0, 9) for u, v in ((22, 0), (0, 22), (-22, 0), (0, -22))]
    return Part("DISC", "mm", "STEEL", ("front", "side"), (plate,), (bore, *small), (
        Long("front", (0, 0, 0), (9, 0, 0), "below"), Round("side", plate, "left"), Round("side", bore, "right", through=True),
        Round("side", small[1], "left", count=4, through=True), Round("side", circle, "right", note="BC")),
                "a disc with four holes around its bore", ("front", r), (circle,))


def cap(angle):
    r, long, deep, x = 19, 24, 17, lying(angle, 24)
    here = "left" if angle == "third" else "right"
    return Part("CAP", "mm", "STEEL", ("front", "side"), (rod(x, r, 38, 0, long),), (rod(x, r, 26, long - deep, long),), (
        Long("front", (0, 0, 0), (long, 0, 0), "below"), Long("front", (x(long), 0, r - 13), (x(long - deep), 0, r - 13), "above"),
        Long("front", (x(0), 0, 0), (x(0), 0, 38), here, round=True), Round("side", rod(x, r, 26, long - deep, long), "right")),
                "a cap with a blind bore")


def shaft(angle):
    """Its narrow end is behind the flange, so the view of the other end has it as a dashed circle, and its size stands there."""
    r, long, x = 20, 58, lying(angle, 58)
    steps = rod(x, r, 15, 0, 16), rod(x, r, 40, 16, 25), rod(x, r, 24, 25, long)
    there = "right" if angle == "third" else "left"
    return Part("FLANGED SHAFT", "mm", "STEEL", ("front", "side"), steps, (), (
        Long("front", (x(0), 0, r - 7.5), (x(16), 0, 0), "below"), Long("front", (x(16), 0, 0), (x(25), 0, 0), "below", 1),
        Long("front", (x(0), 0, r - 7.5), (x(long), 0, r - 12), "below", 2), Long("front", (x(long), 0, 8), (x(long), 0, 32), there, round=True),
        Long("front", (x(25), 0, 0), (x(25), 0, 40), there, 1, round=True), Round("side", steps[0], "left")),
                "a shaft whose narrow end is behind its flange")


def bushing(angle):
    r, long, x = 23, 36, lying(angle, 36)
    there = "right" if angle == "third" else "left"
    here = "left" if angle == "third" else "right"
    bore = rod(x, r, 20, 0, long)
    return Part("BUSHING", "mm", "BRONZE", ("front", "side"), (rod(x, r, 46, 0, 7), rod(x, r, 30, 7, long)), (bore,), (
        Long("front", (x(0), 0, 0), (x(7), 0, 0), "below"), Long("front", (x(0), 0, 0), (x(long), 0, 8), "below", 1),
        Long("front", (x(0), 0, 0), (x(0), 0, 46), here, round=True), Long("front", (x(long), 0, 8), (x(long), 0, 38), there, round=True),
        Round("side", bore, "right", through=True)), "a tube with a collar")


SHAPES = {"disc": disc, "washer": lambda angle: washer(), "cap": cap, "shaft": shaft, "bushing": bushing}
# Where the eye stands: how far beside the axis of the part, before its end, and above it.
EYES = {
    "corner": ("as most programs have it, equally far along all three ways", (1, 1, 1)),
    "aside": ("from another place at a corner", None),
    "level": ("from above its end, so that each ellipse lies level", (0, 1, 0.7)),
}
LINES = {"curves": "four curves for an ellipse", "short": "many short curves", "arcs": "parts of circles that follow each other",
         "steps": "one line of many steps", "pieces": "each step a line of its own"}
CURVES = {"curves": 4, "short": 32, "arcs": 16}  # so many for a whole ellipse
# How the dashed circle is drawn, and whether the view from the side agrees with its size.
DASHES = {
    "pattern": ("the circle has a dash pattern", "part"),
    "strokes": ("each dash is a line of its own", "part"),
    "arcs": ("each dash is a curve of its own", "part"),
    "strokes-other": ("each dash is a line, and the step in the view from the side is wider than its size says", "question"),
    "pattern-other": ("the same with a dash pattern", "question"),
}
ROUNDS = {f"shaft-round-{how}": ("shaft", None, how) for how in DASHES}
EVERY = {f"{shape}-{eye}-{lines}": (shape, eye, lines) for shape in SHAPES for eye in EYES for lines in LINES} | ROUNDS
# Those that the tests open: each part in each kind of line, from one of the three places.
SHEETS = {f"{shape}-{eye}-{lines}": (shape, eye, lines) for i, shape in enumerate(SHAPES) for k, lines in enumerate(LINES)
          for n, eye in enumerate(EYES) if n == (i + k + 1) % 3} | ROUNDS


def about(name):
    shape, eye, how = EVERY[name]
    words = SHAPES[shape]("third").about
    if not eye:
        return f"{words}: {DASHES[how][0]}: a {DASHES[how][1]}"
    return f"{words}, and its picture {EYES[eye][0]}, drawn as {LINES[how]}: a part"


def eye_at(part, eye, luck):
    """The way to the eye: in front of the end of the part that its view shows, or of the other one."""
    beside, before, above = EYES[eye][1] or (luck.between(0.4, 0.9), 1.0, luck.between(0.35, 0.8))
    beside, before = beside * luck.pick([1, -1]), before * luck.pick([1, -1])
    return unit((before, beside, above) if part.adds[0].axis == 0 else (beside, -abs(before), above))


def visible(part, at, along, eye, whole, steps=72):
    """From where to where the eye sees an edge; `at` gives its points from 0 to 1, `along` its way there. Both ends are sought closely."""
    near = span(part) * 1e-4
    sees = lambda t: seen(part, at(t), along(t), eye, near)
    looks = [sees((i + 0.5) / steps) for i in range(steps)]
    if all(looks) or not any(looks):
        return [(0.0, 1.0)] if looks[0] else []

    def change(i):
        low, high = (i + 0.5) / steps, (i + 1.5) / steps
        for _ in range(18):
            middle = (low + high) / 2
            low, high = (middle, high) if sees(middle) == looks[i] else (low, middle)
        return low
    first = next(i for i in range(steps) if not looks[i]) if whole else 0
    out, start = [], None if whole or not looks[0] else 0.0
    for i in range(first, first + steps - (0 if whole else 1)):
        a, b = looks[i % steps], looks[(i + 1) % steps]
        if a != b:
            t = change(i % steps) + i // steps
            if b:
                start = t
            else:
                out.append((start, t))
                start = None
    return out + ([(start, 1.0)] if start is not None else [])


def round_of(middle, axis, r):
    """The points of a circle, once around for 0 to 1, and its way at each of them."""
    i, j = [n for n in range(3) if n != axis]

    def at(t, start):
        p, turn = list(start), math.tau * t
        p[i] += r * math.cos(turn)
        p[j] += r * math.sin(turn)
        return tuple(p)
    return lambda t: at(t, middle), lambda t: at(t + 0.25, (0, 0, 0))


def bent(p, q, way, there, turn):
    """The two handles of a curve from p to q that is this much of a circle which is seen aslant; `way`, `there`: its ways at both ends."""
    far = 4 / 3 * math.tan(turn / 4)
    return (p[0] + far * way[0], p[1] + far * way[1]), (q[0] - far * there[0], q[1] - far * there[1])


def bulged(p, q, m):
    """The same for the part of a circle on the paper that runs from p over m to q."""
    c, d = q[0] - p[0], q[1] - p[1]
    long = math.hypot(c, d)
    high = ((m[1] - p[1]) * c - (m[0] - p[0]) * d) / long  # how far m is beside the straight way, to its left
    half = 2 * math.atan(2 * high / long)  # so much the way turns from p to the middle, to the right
    radius = long / 2 / math.sin(abs(half)) if abs(half) > 1e-9 else 1e9
    turned = lambda by: (radius * (c * math.cos(by) - d * math.sin(by)) / long, radius * (c * math.sin(by) + d * math.cos(by)) / long)
    return bent(p, q, turned(half), turned(-half), 2 * abs(half))


class Picture:
    """The part as an eye beside it sees it: its edges, and where a round turns away."""

    def __init__(self, part, eye, lines, luck):
        self.lines, self.width = lines, luck.pick([1.0, 1.0, 0.6])  # a share of the width of the edges: mostly the same pen
        self.k, self.steps = luck.between(95, 150) / span(part), luck.pick([48, 72, 120])
        right = unit(cross((0, 0, 1), eye))
        up = cross(eye, right)
        flat = lambda p: (dot(p, right) * self.k, dot(p, up) * self.k)
        self.straight, self.round = [], []
        straight, rings = edges(part, eye)
        for a, b in straight:
            way = tuple(v - u for u, v in zip(a, b))
            for s, t in visible(part, lambda n: go(a, way, n), lambda n: way, eye, False):
                self.straight.append((flat(go(a, way, s)), flat(go(a, way, t))))
        for middle, axis, r, _, _ in rings:
            on, way = round_of(middle, axis, r)
            for s, t in visible(part, on, way, eye, True):
                self.round.append((lambda n, on=on: flat(on(n)), lambda n, way=way: flat(way(n)), s, t))

    def draw(self, s, x, y):
        wide, move = s.look["thick"] * self.width, lambda p: (x + p[0], y + p[1])
        for a, b in self.straight:
            s.line(*move(a), *move(b), wide)
        for on, way, begin, end in self.round:
            n = max(1, math.ceil((end - begin) * CURVES.get(self.lines, self.steps) - 1e-9))
            at = [begin + (end - begin) * i / n for i in range(n + 1)]
            places = [move(on(t)) for t in at]
            if self.lines == "pieces":
                for p, q in zip(places, places[1:]):
                    s.line(*p, *q, wide)
            elif self.lines == "steps":
                s.path(places, wide)
            else:
                said = "{:.3f} {:.3f} m".format(*places[0])
                for p, q, t, u in zip(places, places[1:], at, at[1:]):
                    near = bulged(p, q, move(on((t + u) / 2))) if self.lines == "arcs" else bent(p, q, way(t), way(u), math.tau * (u - t))
                    said += " {:.3f} {:.3f} {:.3f} {:.3f} {:.3f} {:.3f} c".format(*near[0], *near[1], *q)
                s.out.append(f"{wide:.2f} w [] 0 d {said} S")
                s.reaches(*(move(on(begin + (end - begin) * i / 64)) for i in range(65)))


class Dashed(View):
    """A view whose dashed circle is drawn dash by dash, each as a curve."""

    def draw(self):
        ring = self.s.ring

        def arcs(x, y, r, width, dash="", *turns):
            if not dash:
                return ring(x, y, r, width, dash, *turns)
            on, off = (float(n) for n in dash.split())
            n = round(math.tau * r / (on + off))
            for i in range(n):
                ring(x, y, r, width, "", 360 / n * i, 360 / n * (i + on / (on + off)))
        self.s.ring = arcs
        try:
            super().draw()
        finally:
            del self.s.ring


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    shape, eye, how = EVERY[name]
    luck = Luck(f"round_pictures/{name}/{seed}")
    look = looks("tidy", luck)
    look["angle"] = ("third", "first")[seed % 2]
    part = SHAPES[shape](look["angle"])
    made = {"round_picture": name, "seed": seed, "comes": "part" if eye else DASHES[how][1]}
    if eye:
        picture = Picture(part, eye_at(part, eye, luck), how, luck)
        plain = lambda on, n, asked, k: View(on, part, n, asked, k)
        return laid.sheet(part, look, luck, made, plain, beside=[("line picture", picture.draw)]), part.truth()
    if how.startswith("strokes"):
        look["strokes"] = "anywhere"
    other = dataclasses.replace(part.adds[0], d=part.adds[0].d + 3)  # what the view from the side shows then
    drawn = dataclasses.replace(part, adds=(other, *part.adds[1:])) if how.endswith("other") else part
    kind = Dashed if how == "arcs" else View
    s = laid.sheet(part, look, luck, made, lambda on, n, asked, k: kind(on, drawn if n == "front" else part, n, asked, k))
    return s, part.truth() | ({"must_ask": DASHES[how][0]} if made["comes"] == "question" else {})


def write(out, name, seed=0):
    return laid.save(out, f"round-pictures-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    laid.main("Makes one made-up test sheet with a picture of a round part, or with a size at a dashed circle.", {n: about(n) for n in EVERY}, write)
