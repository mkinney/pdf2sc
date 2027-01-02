"""Sheets whose narrow size has its number away from its place, at the end of a bent line (#419).

python3 -I tests/sheets/bent.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/bent.py --list                              the forms, and what has to come out

The line of the size goes on over one arrow, bends, and ends 0.3 to 1.5 letter heights before its number: `beside` it, `shoulder` with a short
level piece before it, `under` the middle of it, or over the middle where the line goes down. `-two`: two rows of numbers, the largest size, which
is the one that the plate is drawn with, over the smallest one; `-units`: the size over the same one in the other unit. The part is a plate, and
its thickness is that size. An even seed is in mm, an odd one in inch; in two of four seeds the number stands to the left. The other forms are
plates with two grooves whose widths have such lines, which end near to each other. All shapes and sizes are made up here. Original code, no
packages.
"""

import argparse
import dataclasses
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from drawn import number  # noqa: E402
from make import PAPERS, SCALES, attempt, clear, save  # noqa: E402
from paper import CAP, around  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402

GAPS = 0.3, 0.6, 0.9, 1.2, 1.5  # from the end of the line to the number, in heights of its letters
WAYS = "beside", "shoulder", "under"
ROWS = {"": "", "-two": ", two rows of limits", "-units": ", two rows with both units"}
# Per unit: how long, deep and thick the plate is, its hole, how far that is from the front (and twice as far from the left), how far
# the two limits are apart, and the widths of two grooves and how deep they are.
SIZES = {
    "mm": ([90, 96, 104], [55, 58, 62], [10, 11, 12], [7, 9, 11], [16, 18, 21], 0.2, [(6, 8), (7, 9), (8, 6)], [4, 5]),
    "inch": ([3.75, 4.25], [2, 2.25, 2.5], [0.375, 0.438, 0.5], [0.266, 0.344, 0.406], [0.5, 0.625, 0.75], 0.01, [(0.25, 0.375), (0.313, 0.25)], [0.125, 0.188]),
}


@dataclasses.dataclass(frozen=True)
class Bent(Long):
    """A narrow size with its number at the end of a bent line. `end`: over which arrow the line goes on, 1 is the right or upper one; `out`:
    to which side its number stands; `limits`: how far two rows of limits are apart; `units`: a second row has the other unit; `meet`: its line
    ends beside numbers between it and another line, (the point of the part that they stand over, the number in each row from the top, the row
    of this line); `bare`: another size writes them."""
    way: str = "beside"
    gap: float = 0.3
    end: int = 1
    out: int = 1
    limits: float = 0
    units: bool = False
    meet: tuple = ()
    bare: bool = False

    def rows(self, view):
        value, unit, look = view.value(self), view.part.unit, view.look
        rows = [number(value, unit, look)]
        if self.limits:  # both with the same number of digits behind the point
            rows = [f"{n:.1f}" if unit == "mm" else number(n, unit, look) for n in (value, value - self.limits)]
        if self.units:
            rows.append(f"[{number(value / INCH, 'inch', look)}]" if unit == "mm" else f"[{value * INCH:.2f}]")
        return rows

    def last(self, view, corner):
        """The bent pieces of the line, from the end of the straight one on."""
        look, level = view.look, self.side in ("below", "above")
        far, high = (9, 22) if level else (16, 12)
        path = [corner, (corner[0] + self.out * far, corner[1] + (1 if level else self.end) * high)]
        if self.meet:
            point, values, row = self.meet
            long = view.s.wide(number(values[row], view.part.unit, look))
            path[1] = view.flat(point)[0] - self.out * (long / 2 + self.gap * CAP * look["size"]), path[1][1] + (len(values) - 1 - row) * 1.6 * look["size"]
        if self.way == "shoulder":
            path.append((path[-1][0] + self.out * 0.6 * look["shoulder"], path[-1][1]))
        return path

    def draw(self, view):
        s, look = view.s, view.look
        level = self.side in ("below", "above")
        turned = lambda u, v: (u, v) if level else (v, u)
        away, box = 1 if self.side in ("above", "right") else -1, view.box()
        at = {"below": box[1], "above": box[3], "left": box[0], "right": box[2]}[self.side] + away * (look["first"] + self.row * look["step"])
        p, q = sorted((view.flat(self.a), view.flat(self.b)), key=lambda p: p[0 if level else 1])
        a, b = (r[0 if level else 1] for r in (p, q))
        for r in (p, q):
            u, v = view.start(r, self.side, away, level)
            s.line(*turned(u, v), *turned(u, at + away * look["over"]), look["thin"])
        tail, ahead = 2.2 * look["arrow"], 0 if level else 90
        inside = b - a > 3 * look["arrow"] or look["arrows"] == "slash"
        for u, side in ((a, -1), (b, 1)):
            if not inside or side == self.end:
                s.line(*turned(u, at), *turned(u + side * tail, at), look["thin"])
            s.tip(*turned(u, at), ahead + (180 if (side < 0) == inside else 0))
        if inside:
            s.line(*turned(a, at), *turned(b, at), look["thin"])
        path = self.last(view, turned((b if self.end > 0 else a) + self.end * tail, at))
        for one, two in zip(path, path[1:]):
            s.line(*one, *two, look["thin"])
        if not self.bare:
            self.write(view, path, [turned(a, at), turned(b, at)], [p, q])

    def write(self, view, path, line, ends):
        s, size, (x, y) = view.s, view.look["size"], path[-1]
        cap, step, rows = CAP * size, 1.25 * size, self.rows(view)
        long, high = max(map(s.wide, rows)), cap + step * (len(rows) - 1)
        if self.way == "under":
            up = 1 if y > path[0][1] else -1
            left, low = x - long / 2, y + self.gap * cap if up > 0 else y - self.gap * cap - high
        else:
            left, low = x + self.gap * cap if self.out > 0 else x - self.gap * cap - long, y - high / 2
        put = [s.put(left + (long - s.wide(words)) / 2, low + step * (len(rows) - 1 - i), words) for i, words in enumerate(rows)]
        s.is_size(" ".join(rows), view.value(self), "length", around(*put), {"points": [s.shown(*p) for p in ends]}, line)
        s.labels["sizes"][-1]["bent"] = [s.shown(*p) for p in path]


class Plate:
    """The numbers of one sheet."""

    def __init__(self, unit, luck):
        self.unit = unit
        self.long, self.deep, self.high, self.d, self.at = (luck.pick(some) for some in SIZES[unit][:5])
        self.limit, (self.one, self.two), self.down = SIZES[unit][5], luck.pick(SIZES[unit][6]), luck.pick(SIZES[unit][7])
        self.hole = Rod(2, (2 * self.at, self.at), self.d, 0, self.high)

    def part(self, title, corners, cuts, sizes):
        long, deep, at = self.long, self.deep, self.at
        same = Long("front", (0, 0, 0), (long, 0, 0), "below", 1), Long("above", (0, 0, 0), (0, deep, 0), "left", 1)
        if cuts:
            same += (Long("above", (0, 0, 0), (2 * at, at, 0), "left"), Long("above", (0, 0, 0), (2 * at, at, 0), "below"),
                     Round("above", self.hole, "right", through=True))
        return Part(title, self.unit, "STEEL", ("front", "above"), (Bar(corners, deep),), cuts, (*same, *sizes))

    def plain(self, seed, way, gap, rows):
        long, high = self.long, self.high
        out = -1 if seed % 4 > 1 else 1
        x = long if out > 0 else 0
        size = Bent("front", (x, 0, 0), (x, 0, high), "right" if out > 0 else "left", 0.5, way=way, gap=gap, end=1 if seed % 8 < 4 else -1, out=out,
                    limits=self.limit if rows == "-two" else 0, units=rows == "-units")
        return self.part("PLATE", ((0, 0), (long, 0), (long, high), (0, high)), (self.hole,), (size,))

    def grooved(self, form):
        """Two grooves in the top. The lines of their widths go on towards each other."""
        long, high, z = self.long, self.high, self.high - self.down
        one, two = self.one, self.one if form == "between-same" else self.two
        a = self.at
        b, c = a + one, a + one + (45 if self.unit == "mm" else 1.75)
        d = c + two
        corners = (0, 0), (long, 0), (long, high), (d, high), (d, z), (c, z), (c, high), (b, high), (b, z), (a, z), (a, high), (0, high)
        point = lambda x: (x, 0, high)
        middle = point((b + c) / 2)
        first, second = ({"meet": (middle, *meet), **more} for meet, more in GROOVES[form][1](one, two))
        width = lambda a, b, end, more: Bent("front", point(a), point(b), "above", **{"gap": 0.9, "end": end, "out": end, **more})
        return self.part("GROOVED PLATE", corners, (), (
            width(a, b, 1, first), width(c, d, -1, second), Long("front", (0, 0, 0), (0, 0, high), "left"),
            Long("front", (0, 0, high), point(a), "above", 3), Long("front", (0, 0, high), point(c), "above", 4),
            Long("front", (d, 0, z), (d, 0, high), "right")))


# For each form of the grooves: what it is, the numbers in the middle with the row and the changes of each line, and why it must ask.
MISSING = "one of the two grooves has no width"
GROOVES = {
    "between": ("one number in the middle between the ends of two bent lines", lambda a, b: ((((a,), 0), {}), (((a,), 0), {"bare": True})), MISSING),
    "between-other": ("the same, and it is the number of the other line", lambda a, b: ((((b,), 0), {"bare": True}), (((b,), 0), {})), MISSING),
    "between-same": ("the same, and both grooves are as wide", lambda a, b: ((((a,), 0), {}), (((a,), 0), {"bare": True})), MISSING),
    "nearer": ("the same, and the line without a number ends twice as far away", lambda a, b: ((((a,), 0), {"gap": 0.6}), (((a,), 0), {"gap": 1.2, "bare": True})), MISSING),
    "stacked": ("two numbers in two rows, a line to each from its own side", lambda a, b: ((((a, b), 0), {}), (((a, b), 1), {})), None),
    "stacked-near": ("the same, and the lines end at 0.3 letter heights", lambda a, b: ((((a, b), 0), {"gap": 0.3}), (((a, b), 1), {"gap": 0.3})), None),
}
FORMS = {f"{way}-{round(10 * gap):02}{rows}": (f"the number {gap} letter heights from the end, {way}{ROWS[rows]}", (way, gap, rows))
         for way in WAYS for rows in ROWS for gap in GAPS} | {name: (said[0], None) for name, said in GROOVES.items()}


def sheet(form, seed=0):
    """(the sheet, the truth of its part)"""
    words = f"bent/{form}/{seed}"
    luck = Luck(words)
    look, plate = looks("tidy", luck), Plate("inch" if seed % 2 else "mm", luck)
    look["sheet"] = words
    part = plate.grooved(form) if form in GROOVES else plate.plain(seed, *FORMS[form][1])
    must_ask = GROOVES[form][2] if form in GROOVES else None
    truth = {**part.truth(), **({"must_ask": must_ask} if must_ask else {})}
    for paper in PAPERS[part.unit]:
        for scale in SCALES[part.unit]:
            if scale[0] < 1 and paper == PAPERS[part.unit][0]:
                continue  # larger paper before a smaller scale
            if (s := attempt(part, look, words, paper, scale, {"form": form, "seed": seed})) and clear(s.labels):
                return s, truth
    raise ValueError(f"{words}: no paper has room for it")


def write(out, form, seed=0):
    """The three files; gives the path of the PDF."""
    return save(out, f"{form}-{seed}", *sheet(form, seed))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet with a number at the end of a bent line.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("--seed", type=int, default=0, help="another number, another plate; an odd one is in inch")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        for name, (about, _) in FORMS.items():
            print(f"{name:18} {about}: {'a question, or a mark' if name in GROOVES and GROOVES[name][2] else 'the part'}")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
