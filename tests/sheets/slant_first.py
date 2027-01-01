"""Sheets with sizes from one zero edge whose bent line begins its slant at the hole or at the edge itself (#533).

python3 -I tests/sheets/slant_first.py <form> [--seed 0] [--out folder]    the PDF and the truth of its part
python3 -I tests/sheets/slant_first.py --list                              the forms, and what has to come out

A plate in two views with three holes that go through. Each place has a thin line without an arrow that ends at a number, and FORMS says
how the lines of one or more numbers are drawn. What has to come out follows from the sheet alone: the place of a number is where its line
ends at the part. An odd seed is in inch; seeds 2 and 3 of each four bend the numbers below the view and not those left of it; from seed 4
on the lines bend to the other side. All shapes and sizes are made up here. Original code, no packages.
"""

import argparse
import dataclasses
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "drawings")]
from drawn import number  # noqa: E402
from parts import Bar, Part, Rod  # noqa: E402
from pen import INCH, MM, Sheet  # noqa: E402

SEEDS = 8
FRONT, SIDE = (230, 240), (620, 240)  # the lower left corners of the views, in points of the page
FAR, BEND = 34, 12  # from the view to the end of a line at its number, and to its last bend
# Per unit: points for one, the plate, its holes, their diameter, a small step to the side, the cut corner, how near the holes of a fan are.
SIZES = {
    "mm": (MM, (96, 13, 64), ((20, 12), (45, 28), (70, 40)), 3, 3, 8, 3),
    "inch": (INCH, (3.75, 0.5, 2.5), ((0.75, 0.5), (1.75, 1.125), (2.75, 1.625)), 0.125, 0.125, 0.375, 0.125),
}
SECOND = {"mm": (12, 16), "inch": (0.5, 0.625)}  # the second cut corner, along and up: its numbers need room beside the others


@dataclasses.dataclass(frozen=True)
class Form:
    """`way`: how a bent line is drawn (`path`); `at`: which place has it: a hole, the far edge, the zero, or all; `times`: so many steps aside;
    `fan`: the holes stand close, and the second and the third line step aside by one and by two steps; `says`: another number than that of
    its place; `cut`: the upper right corner is cut off; `second`: the upper left one too, by SECOND; `comes`: part, mark
    or open. Open: a part that is right, or a question."""
    about: str
    way: str = "centre"
    at: str = "hole"
    times: float = 1
    fan: bool = False
    comes: str = "part"
    says: str = ""
    cut: bool = False
    second: bool = False
    both: bool = False


FORMS = {
    "straight": Form("no line bends", "straight"),
    "level-first": Form("a level piece at the hole, then the slant", "level"),
    "centre": Form("the slant begins in the middle of the hole"),
    "small": Form("the same, and it steps aside by half as much", times=0.5),
    "near": Form("a short slant at the hole, then a long level piece", "near"),
    "steep": Form("the same, and the slant is nearly upright to the line", "steep"),
    "rim": Form("the slant leads to the middle of the hole and ends at its rim", "rim"),
    "gap": Form("the same, and it ends a little before the rim", "gap"),
    "pin": Form("the slant begins at the point of the rim that is level with the middle", "pin"),
    "twice": Form("a slant at the hole, and a second one before the number", "twice"),
    "cross": Form("the middle of the hole is drawn as four strokes that meet there", "cross"),
    "pieces": Form("the file draws the slant in two pieces", "pieces"),
    "both": Form("the lines of both rows begin in the middle of one hole", both=True),
    "fan": Form("three holes close together, and each bent line ends level with the next one or beyond it", fan=True),
    "fan-level-first": Form("the same with a level piece at the hole", "level", fan=True),
    "fan-rim": Form("a fan whose lines end at the rims", "rim", fan=True),
    "fan-gap": Form("a fan whose lines end before the rims", "gap", fan=True),
    "edge": Form("the slant begins at the corner of the plate", at="edge"),
    "edge-gap": Form("it leads to the corner and ends a little before it", "gap", at="edge"),
    "edge-beside": Form("it begins a little beside the corner, level with the edge", "beside", at="edge"),
    "zero": Form("the line of the 0 begins with a slant at the corner", at="zero"),
    "zero-beside": Form("the same a little beside the corner", "beside", at="zero"),
    "all": Form("each line of the row has a slant at its hole or edge", at="all"),
    "dashed": Form("the bent line is dashed", "dashed", comes="open"),
    "curve": Form("the bend is a small curve", "curve", comes="open"),
    "cut-corner": Form("no line bends, and two lines touch the ends of the slanted side of a cut corner", "straight", cut=True),
    "cut-corners": Form("the same with two cut corners, and one is larger", "straight", cut=True, second=True),
    "says-bend": Form("the number is that of the bend, and the line leads to another place", says="bend", comes="mark"),
    "fan-says-next": Form("the same in a fan: the number is that of the next hole", fan=True, says="bend", comes="mark"),
}


def path(way, foot, aside, r):
    """A line from the part to its number, as (how far from the view, how far beside the place) in points. `foot`: where the place is."""
    bend = (BEND, aside), (FAR, aside)
    long = math.hypot(BEND - foot, aside)
    on = lambda far: (foot + (BEND - foot) * far / long, aside * far / long)
    return {
        "straight": lambda: [(foot, 0), (FAR, 0)],
        "level": lambda: [(foot, 0), (5, 0), (17, aside), (FAR, aside)],
        "near": lambda: [(foot, 0), (foot + 6, aside), (FAR, aside)],
        "steep": lambda: [(foot, 0), (foot + 1.5, aside), (FAR, aside)],
        "rim": lambda: [on(r), *bend],
        "gap": lambda: [on(r + 4), *bend],
        "pin": lambda: [(foot + r, 0), *bend],
        "beside": lambda: [(foot + 3, 0), *bend],
        "twice": lambda: [(foot, 0), (foot + 10, -aside), (4, -aside), (16, aside), (FAR, aside)],
        "pieces": lambda: [(foot, 0), on(long / 2), *bend],
    }.get(way, lambda: [(foot, 0), *bend])()


class Plate:
    def __init__(self, form, seed):
        self.form, self.unit = FORMS[form], "inch" if seed % 2 else "mm"
        self.bent_row, self.sign = seed % 4 // 2, 1 if seed % 8 < 4 else -1  # 0: the numbers left of the view, 1: those below it
        self.k, (self.wide, self.deep, self.high), self.holes, self.d, self.step, self.cut, close = SIZES[self.unit]
        if self.form.fan:
            # The one that stays straight is at the end from which the others bend away.
            i, first = 1 - self.bent_row, self.holes[0][1 - self.bent_row] + (0 if self.sign > 0 else 2 * close)
            self.holes = tuple(tuple(first + self.sign * n * close if j == i else p[j] for j in (0, 1)) for n, p in enumerate(self.holes))

    def part(self):
        wide, high, cut, (left, down) = self.wide, self.high, self.cut, SECOND[self.unit]
        upper = ((left, high), (0, high - down)) if self.form.second else ((0, high),)
        corners = ((0, 0), (wide, 0), (wide, high - cut), (wide - cut, high), *upper) if self.form.cut else ((0, 0), (wide, 0), (wide, high), (0, high))
        return Part("PLATE", self.unit, "STEEL", ("front", "side"), (Bar(corners, self.deep),), tuple(Rod(1, p, self.d, 0, self.deep) for p in self.holes))

    def places(self, row):
        """Of one row: (the place, how far its line begins inside of the view, how many steps its line goes aside)."""
        i, end = 1 - row, (self.wide, self.high)[1 - row]
        form, bent, steps = self.form, self.form.both or row == self.bent_row, {}
        if bent and form.fan:
            steps = {n: n for n in range(1, 3)}
        elif bent and form.way != "straight":
            steps = {1: 1} if form.at == "hole" else dict.fromkeys(range(3), 1) if form.at == "all" else {}
        out = [(p[i], p[1 - i], self.sign * steps.get(n, 0) * form.times * self.step) for n, p in enumerate(self.holes)]
        aside = lambda *of: self.sign * self.step if bent and form.at in of else 0
        out += [(0, 0, aside("zero", "all")), (end, 0, aside("edge", "all"))]
        if form.second:
            left, down = SECOND[self.unit]
            # The upper edge begins behind the cut, and another line touches the lower end of the cut.
            out[-1:] = [(left, self.high, 0), out[-1]] if row else [(end, left, 0), (end - down, 0, 0)]
        if form.cut:
            out.append((end - self.cut, (self.wide, self.high)[row], 0))  # its line runs through the view to the cut corner
        return out

    def line(self, s, row, place, inside, aside):
        """One line with its number."""
        form, k, corner = self.form, self.k, inside == 0
        foot = 0 if corner else -inside * k
        straight = aside == 0
        if straight and corner and not form.cut:
            foot = 3
        points = path("straight" if straight else form.way, foot, aside * k, 0 if corner else self.d / 2 * k)
        x0, y0 = FRONT
        on = lambda p: (x0 + place * k + p[1], y0 - p[0]) if row else (x0 - p[0], y0 + place * k + p[1])
        if form.way == "curve" and not straight:
            (a, b), (_, c) = points[0], points[1]
            x, r = BEND - 3, 6.0
            turn = math.atan2(c - b, x - a)  # the slant, and a round of radius r that goes over into the level piece
            x2, up = x + r * math.tan(abs(turn) / 2), math.copysign(1, turn)
            slant = x - r * math.tan(abs(turn) / 2) * math.cos(turn), c - r * math.tan(abs(turn) / 2) * math.sin(turn)
            ring = [(x2 + r * math.sin(t) * -1, c - up * r + up * r * math.cos(t)) for t in (abs(turn) * (1 - n / 8) for n in range(9))]
            points = [(a, b), slant, *ring[1:], points[-1]]
        for a, b in zip(points, points[1:]):
            s.line(*on(a), *on(b), 0.25, "4 2" if form.way == "dashed" and not straight else "")
        if form.way == "cross" and not straight:
            (x, y), r = on((foot, 0)), self.d / 2 * k + 3
            for u, v in ((r, 0), (-r, 0), (0, r), (0, -r)):
                s.line(x, y, x + u, y + v, 0.25)
        value = place + (aside if form.says and not straight else 0)
        words = "0" if value == 0 else number(round(value, 4), self.unit, {"lead": "."})
        x, y = on(points[-1])
        if row:
            s.text(x + 0.35 * s.size, y - 3 - s.wide(words), words, turn=90)
        else:
            s.text(x - 3 - s.wide(words), y - 0.35 * s.size, words)

    def sheet(self):
        s = Sheet(unit=self.k)
        s.frame([("TITLE", "PLATE"), ("DIMENSIONS IN", "MILLIMETERS" if self.unit == "mm" else "INCHES"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")],
                notes=("MADE UP. NO REAL PART.",))
        (body,), r = self.part().adds, self.d / 2
        s.view(*FRONT).edge(body.corners, close=True)
        for p in self.holes:
            s.hole(*p, self.d, centre=False)
        for row in (0, 1):
            for one in self.places(row):
                self.line(s, row, *one)
        size = number(self.d, self.unit, {"lead": "."})
        s.leader(*self.holes[2], r, 40, 50, f"3X \u00d8{size} THRU", self.d, drop=60)
        s.view(*SIDE).edge([(0, 0), (self.deep, 0), (self.deep, self.high), (0, self.high)], close=True)
        for _, y in self.holes:
            for v in (y - r, y + r):
                s.edge([(0, v), (self.deep, v)], width=0.35, dash="4 2")
        if self.form.cut:
            s.edge([(0, self.high - self.cut), (self.deep, self.high - self.cut)])
        if self.form.second:
            s.edge([(0, self.high - SECOND[self.unit][1]), (self.deep, self.high - SECOND[self.unit][1])], width=0.35, dash="4 2")
        s.across((0, 0), (self.deep, 0), -34, number(self.deep, self.unit, {"lead": "."}), self.deep)
        return s


def truth(form, seed):
    more = {"must_ask": "the number and the end of its line at the part say two places"} if FORMS[form].comes == "mark" else {}
    return {**Plate(form, seed).part().truth(), **more}


def write(out, form, seed=0):
    """The PDF and its truth; gives the path of the PDF."""
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    to = out / f"{form}-{seed}.pdf"
    to.write_bytes(Plate(form, seed).sheet().pdf())
    to.with_suffix(".truth.json").write_text(json.dumps(truth(form, seed), indent=1) + "\n", encoding="utf-8")
    return to


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet with bent lines from a zero edge.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("--seed", type=int, default=0, help="0 to 7: the unit, the row that bends, and to which side")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        for name, form in FORMS.items():
            print(f"{name:16} {form.about}: {({'part': 'the part', 'mark': 'a question, or a part with a mark', 'open': 'the part, or a question'})[form.comes]}")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
