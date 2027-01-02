"""Sheets whose numbers are rounded, as a CAD program writes them: 80 mm drawn true and written 3.15 in (#641).

python3 -I tests/sheets/rounded.py <form> <numbers> [--seed 0] [--slip 2] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/rounded.py --list                                                    the forms and the numbers

The lines are as long as the part is, and the numbers have few decimals. The truth is the part that the numbers say, for nobody can read
another one. Each size of a form is a number of its own, so the rounded ones never contradict each other. `--slip`: one size is wrong by so
many of its last decimals, and no part may come from it without a mark. All shapes and sizes are made up here. Original code, no packages.
"""

import argparse
import dataclasses
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from make import PAPERS, SCALES, attempt, clear, save  # noqa: E402
from paper import pen  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402

# The unit of the sheet and how many decimals its numbers have.
NUMBERS = {"inch1": ("inch", 1), "inch2": ("inch", 2), "inch3": ("inch", 3), "inch4": ("inch", 4), "mm0": ("mm", 0), "mm1": ("mm", 1)}
SEEDS = range(6)


class Sizes:
    """The sizes of one part by their names: as they are, or as they are written."""

    def __init__(self, unit, luck, times=1):
        # The part has its round sizes in the other unit: whole mm on a sheet in inch, sixteenths of an inch on one in mm.
        self.luck, self.times, self.all = luck, times, {}
        self.step, self.unit = (1.0, INCH) if unit == "inch" else (INCH / 16, 1.0)  # both in mm

    def __call__(self, name, low, high):
        """A size between these mm, in the unit of the sheet."""
        if name not in self.all:
            self.all[name] = round(self.times * self.luck.between(low, high) / self.step) * self.step / self.unit
        return self.all[name]


def corners(a, h):
    return ((0, 0), (a, 0), (a, h), (0, h))


def along(name, y, x1, x2, side="below", row=0):
    return name, Long("above", (x1, y, 0), (x2, y, 0), side, row)


def up(name, x, y1, y2, side="left", row=0):
    return name, Long("above", (x, y1, 0), (x, y2, 0), side, row)


def high(name, a, c, side="left", row=0):
    return name, Long("front", (a[0], 0, a[1]), (c[0], 0, c[1]), side, row)


def plate(s, holes, sizes, about):
    """A plate; `sizes`: [(the name of its number, the size)]."""
    a, b, h = s("long", 76, 130), s("deep", 44, 76), s("high", 6, 14)
    return Part("PLATE", "", "STEEL", ("front", "above"), (Bar(corners(a, h), b),), tuple(holes),
                (high("high", (0, 0), (0, h)), along("long", 0, 0, a, row=2), up("deep", 0, 0, b, row=1), *sizes), about)


def four(count):
    """Four equal holes; the size says how many there are, or stands at one of them alone."""
    def form(s):
        x, y, u, v, d, h = s("x", 8, 12), s("y", 8, 12), s("u", 45, 58), s("v", 18, 26), s("d", 5, 8), s("high", 6, 14)
        holes = [Rod(2, (p, q), d, 0, h) for q in (y, y + v) for p in (x, x + u)]
        return plate(s, holes, (along("x", 0, 0, x), along("u", 0, x, x + u), up("y", 0, 0, y), up("v", 0, y, y + v),
                                ("d", Round("above", holes[3], "right", count=count, through=True))), "a plate with four equal holes")
    return form


def unlike(s):
    """Two unlike holes, each with its place."""
    x, y, u, v, d, e, h = s("x", 14, 22), s("y", 12, 18), s("u", 50, 60), s("v", 22, 30), s("d", 6, 9), s("e", 12, 18), s("high", 6, 14)
    one, two = Rod(2, (x, y), d, 0, h), Rod(2, (u, v), e, 0, h)
    return plate(s, (one, two), (along("x", 0, 0, x), along("u", 0, 0, u, row=1), up("y", 0, 0, y), up("v", s("long", 76, 130), 0, v, "right"),
                                 ("d", Round("above", one, "left", through=True)), ("e", Round("above", two, "right", through=True))), "a plate with two unlike holes")


def step(s):
    """A block with a step, and a hole in its lower part."""
    a, b, h, w, t = s("long", 76, 130), s("deep", 34, 60), s("high", 28, 44), s("w", 24, 40), s("t", 10, 18)
    x, y, d = s("x", 12, 24), s("y", 10, 20), s("d", 6, 10)
    hole = Rod(2, (a - x, y), d, 0, t)
    return Part("STEPPED BLOCK", "", "STEEL", ("front", "above"), (Bar(((0, 0), (a, 0), (a, t), (w, t), (w, h), (0, h)), b),), (hole,), (
        high("long", (0, 0), (a, 0), "below"), high("high", (0, 0), (0, h)), high("t", (a, 0), (a, t), "right"), high("w", (0, h), (w, h), "above"),
        up("deep", 0, 0, b), up("y", a, 0, y, "right"), along("x", 0, a - x, a), ("d", Round("above", hole, "right", through=True))), "a block with a step and a hole")


def turned(s):
    """Three diameters and a bore."""
    wide, body, tip, bore = s("wide", 44, 60), s("body", 28, 38), s("tip", 16, 24), s("bore", 6, 10)
    one, two, whole, r = s("one", 9, 16), s("two", 34, 48), s("whole", 64, 90), wide / 2
    rods = Rod(0, (r, r), wide, 0, one), Rod(0, (r, r), body, one, two), Rod(0, (r, r), tip, two, whole)
    hole = Rod(0, (r, r), bore, 0, whole)
    across = lambda name, x, d, side, row=0: (name, Long("front", (x, 0, r - d / 2), (x, 0, r + d / 2), side, row, round=True))
    return Part("SHAFT", "", "STEEL", ("front", "side"), rods, (hole,), (
        high("one", (0, 0), (one, 0), "below"), high("two", (0, 0), (two, r - body / 2), "below", 1), high("whole", (0, 0), (whole, r - tip / 2), "below", 2),
        across("wide", 0, wide, "left"), across("tip", whole, tip, "right"), across("body", two, body, "right", 1),
        ("bore", Round("side", hole, "right", through=True))), "a turned part with three diameters")


FORMS = {"four": four(4), "four-one-note": four(1), "unlike": unlike, "step": step, "turned": turned}


def sheet(form, numbers, seed=0, slip=0):
    """(the sheet, the truth of its part). `off` in the truth: the number that is wrong, in mm."""
    (unit, decimals), words = NUMBERS[numbers], f"rounded/{form}/{numbers}/{seed}"
    exact = Sizes(unit, Luck(f"rounded/{form}/{seed}"), 2 if seed % 3 == 2 else 1)  # a large part is small on its sheet
    drawn = FORMS[form](exact)
    written = Sizes(unit, None)
    written.all = {name: round(round(value, 6) + 1e-9, decimals) for name, value in exact.all.items()}
    meant = dataclasses.replace(FORMS[form](written), unit=unit, sizes=())
    sizes, more = list(drawn.sizes), {}
    if slip:
        last = 10**-decimals
        at = seed % sum(isinstance(one, Long) for _, one in sizes)  # the lengths stand before the rounds
        name, one = sizes[at]
        wrong = round(written.all[name] + (slip if seed % 2 else -slip) * last, decimals)
        sizes[at] = name, dataclasses.replace(one, said=wrong)
        more = {"must_ask": "one number is not as long as its line", "off": round(wrong * (INCH if unit == "inch" else 1), 6)}
    drawn = dataclasses.replace(drawn, unit=unit, sizes=tuple(one for _, one in sizes))
    # Larger paper before a smaller scale, and another look when two sizes meet in each of them.
    ways = [(paper, scale) for paper in PAPERS[unit] for scale in SCALES[unit] if scale[0] >= 1 or paper != PAPERS[unit][0]]
    for again in range(20):
        look = looks("tidy", Luck(f"{words}/{again}"))
        look.update(sheet=words, hidden=True, decimals=decimals, angle="third", angle_symbol=True)
        for paper, scale in ways:
            if (s := attempt(drawn, look, words, paper, scale, {"form": form, "numbers": numbers, "seed": seed})) and clear(s.labels):
                if slip:  # how far the line is from every number that rounds to the wrong one, in points
                    more["seen"] = round((slip - 0.5) * 10**-decimals * scale[0] * (pen.INCH if unit == "inch" else pen.MM), 3)
                return s, {**meant.truth(), **more}
    raise ValueError(f"{words}: no paper has room for it")


def write(out, form, numbers, seed=0, slip=0):
    """The three files; gives the path of the PDF."""
    return save(out, f"rounded-{form}-{numbers}-{seed}-{slip}", *sheet(form, numbers, seed, slip))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet whose numbers are rounded.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("numbers", nargs="?", choices=NUMBERS)
    ask.add_argument("--seed", type=int, default=0, help="another part of the same form")
    ask.add_argument("--slip", type=int, default=0, help="one size is wrong by so many of its last decimals")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms and the numbers")
    said = ask.parse_args()
    if said.list:
        print("Forms:", *FORMS, "\nNumbers:", *(f"{name}: {unit}, {n} decimals;" for name, (unit, n) in NUMBERS.items()))
    elif said.form and said.numbers:
        print(write(said.out, said.form, said.numbers, said.seed, said.slip))
    else:
        ask.error("name a form and its numbers, or --list")


if __name__ == "__main__":
    main()
