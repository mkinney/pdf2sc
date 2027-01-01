"""Crowded made-up sheets by chance, sorted by the kind of trouble (#78): on which of them does the reader offer a size as fitting
that stands at another place? Each sheet has one kind of trouble, and its truth says where each number belongs.

python3 -I tests/sure/make.py <folder> [seeds]        so many sheets of each kind, 5 without a number

The same seed gives the same sheet. All are made up; none is a real part. Original code; draws with tests/drawings/pen.py.
"""

import json
import math
import pathlib
import random
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent / "drawings")]
import pen  # noqa: E402

LEFT, LOW = 130, 190
SCALES = {"1:1": 1, "1:2": 1 / 2, "1:5": 1 / 5, "1:10": 1 / 10, "2:1": 2}


class Luck(random.Random):
    unsaid = False  # the sheet says no scale
    mixed = False  # and it has the arrows and the places of the numbers that the other kinds have

    def some(self, low, high, step):
        """A whole number of steps between two lengths."""
        return round(self.randint(math.ceil(low / step), math.floor(high / step)) * step, 6)


def told(value):
    return f"{value:g}"


def new(luck, scales=("1:1", "1:2", "1:5")):
    said = luck.choice(scales)
    if luck.unsaid:
        # A sheet that says no scale need not have a usual one.
        more = {"arrows": luck.choice(("fill", "open", "slash")), "words": luck.choice(("above", "gap"))} if luck.mixed else {}
        sheet = pen.Sheet(unit=pen.MM, scale=SCALES[said] * luck.choice((1, 0.93, 0.81)), size=luck.choice((7, 9, 10)), digits=luck.choice((2, 3)), **more)
        sheet.frame([("TITLE", "CROWDED"), ("DIMENSIONS IN", "MILLIMETERS")], notes=("MADE UP. NO REAL PART.",))
        return sheet.view(LEFT, LOW)
    sheet = pen.Sheet(unit=pen.MM, scale=SCALES[said], size=luck.choice((7, 9, 10)), arrows=luck.choice(("fill", "fill", "open", "slash")),
                      words=luck.choice(("above", "above", "gap")), digits=luck.choice((2, 3)))
    sheet.frame([("TITLE", "CROWDED"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", said)], notes=("MADE UP. NO REAL PART.",))
    return sheet.view(LEFT, LOW)


def comb(sheet, places, high):
    """An outline with an upright edge at each of these places."""
    path, up = [(places[0], 0)], False
    for i, x in enumerate(places[:-1]):
        y = high if up else 0.7 * high
        path += [(x, y), (places[i + 1], y)]
        up = not up
    sheet.edge([*path, (places[-1], 0)], close=True)


def size(sheet, a, b, off, bare=False, side=1):
    """A length across, with its arrows from outside when the place is narrow. `bare`: its number is missing."""
    value = round(b - a, 6)
    long = value * sheet.unit
    words = "" if bare else told(value)
    narrow = long < sheet.wide(told(value)) + 24
    sheet.across((a, 0), (b, 0), off, words, value, narrow=narrow, side=side)
    if bare:
        sheet.sizes.pop()


def steps(luck, sheet, count, low, high):
    """Places from zero on, each so many points behind the one before it."""
    step = 0.5 if sheet.unit > 1.2 else 1
    out = [0.0]
    for _ in range(count):
        out.append(round(out[-1] + max(step, luck.some(low / sheet.unit, max(high, 2.1 * step * sheet.unit) / sheet.unit, step)), 6))
    return out


def chain(luck):
    """Sizes end to end on one line, many of them narrow: a number stands over the place beside it."""
    sheet = new(luck)
    places = steps(luck, sheet, luck.randint(4, 7), 12, 80)
    comb(sheet, places, 60 / sheet.unit)
    for a, b in zip(places, places[1:]):
        size(sheet, a, b, -30, side=luck.choice((1, -1)))
    size(sheet, places[0], places[-1], -58)
    return sheet


def gaps(luck):
    """The same, and some places have arrows and no number."""
    sheet = new(luck)
    places = steps(luck, sheet, luck.randint(4, 7), 12, 80)
    comb(sheet, places, 60 / sheet.unit)
    for a, b in zip(places, places[1:]):
        size(sheet, a, b, -30, bare=luck.random() < 0.3, side=luck.choice((1, -1)))
    size(sheet, places[0], places[-1], -58)
    return sheet


def rows(luck):
    """Sizes from one zero in rows close above each other, with places close to each other."""
    sheet = new(luck)
    places = steps(luck, sheet, luck.randint(4, 7), 3, 70)
    comb(sheet, places, 60 / sheet.unit)
    apart = sheet.size + luck.choice((3, 4, 6, 10))
    for i, b in enumerate(places[1:]):
        size(sheet, 0, b, -26 - apart * i)
    return sheet


def near(luck):
    """A large part on a small scale: some lengths differ by less on the paper than the reader lets pass."""
    sheet = new(luck, ("1:5", "1:10"))
    first = luck.some(60 / sheet.unit, 160 / sheet.unit, 1)
    places = [0.0, first]
    for _ in range(luck.randint(2, 4)):
        places.append(places[-1] + luck.choice((1, 1, 2, 3, luck.some(20 / sheet.unit, 60 / sheet.unit, 1))))
    places.append(places[-1] + luck.some(40 / sheet.unit, 90 / sheet.unit, 1))
    comb(sheet, places, 60 / sheet.unit)
    apart = sheet.size + luck.choice((3, 5, 9))
    some = luck.sample(places[1:], len(places) - 1)
    for i, b in enumerate(some):
        size(sheet, 0, b, -26 - apart * i)
    return sheet


def rounds(luck):
    """Rounds of nearly the same size beside each other and inside each other, each with a leader."""
    sheet = new(luck, ("1:1", "1:2"))
    k = sheet.unit
    wide, high = round(420 / k), 180 / k
    sheet.edge([(0, 0), (wide, 0), (wide, high), (0, high)], close=True)
    base = luck.some(16 / k, 40 / k, 1)
    count = luck.randint(3, 5)
    for i in range(count):
        x, y = (i + 0.5) * wide / count, luck.uniform(0.35, 0.6) * high
        d = base + luck.choice((0, 0.2, 0.5, 1, 2, 3))
        sheet.hole(x, y, d)
        all_ = [d]
        if luck.random() < 0.6:
            all_.append(d + luck.choice((0.5, 1, 2, 4)))
            sheet.hole(x, y, all_[1], centre=False)
        for j, one in enumerate(all_):
            angle = luck.uniform(35, 70) if j == 0 else luck.uniform(110, 145)
            sheet.leader(x, y, one / 2, angle, 10 if j == 0 else -10, "\u00d8" + told(round(one, 3)), round(one, 3), drop=luck.uniform(14, 40))
    size(sheet, 0, wide, -34)
    return sheet


def sides(luck):
    """Two views close to each other: a number between them can belong to either."""
    sheet = new(luck)
    k = sheet.unit
    step = 1 if k < 1.2 else 0.5
    wide = luck.some(90 / k, 150 / k, step)
    deep = luck.some(60 / k, 110 / k, step)
    highs = steps(luck, sheet, luck.randint(2, 4), 12, 60)
    apart = luck.uniform(50, 80)
    second = luck.choice((highs, [0.0, *(round(h + luck.choice((0, step, -step, 0)), 6) for h in highs[1:])]))
    for x, w, all_ in ((LEFT, wide, highs), (LEFT + wide * k + apart, deep, second)):
        sheet.view(x, LOW)
        sheet.edge([(0, 0), (w, 0), (w, all_[-1]), (0, all_[-1])], close=True)
        for h in all_[1:-1]:
            sheet.edge([(0, h), (w, h)])
        size(sheet, 0, w, -30)
        off = 18 if x == LEFT else luck.choice((14, 20))
        for a, b in zip(all_, all_[1:]):
            long = (b - a) * k
            value = round(b - a, 6)
            if value > 0:
                at = w if x == LEFT else 0
                sheet.across((at, a), (at, b), -off if x == LEFT else off, told(value), value, narrow=long < sheet.wide(told(value)) + 24, side=luck.choice((1, -1)))
    return sheet


def detail(luck):
    """A small view on the scale of the sheet, and a large detail that has most of the sizes. The scale of the detail stands below it,
    or nowhere, and then many sizes say it."""
    sheet = new(luck, ("1:1", "1:2"))
    k = sheet.unit
    said = luck.choice(("2:1", "4:1", "5:1"))
    named = luck.random() < 0.6
    few = luck.randint(1, 2) if named else luck.randint(3, 4)
    own = [0.0]
    for _ in range(few):
        own.append(own[-1] + luck.some(38 / k, 60 / k, 1))
    comb(sheet, own, luck.some(60 / k, 100 / k, 1))
    for one, two in zip(own, own[1:]):
        size(sheet, one, two, -26)
    large = pen.MM * float(said[0])
    sheet.view(LEFT + own[-1] * k + 60, LOW + 20, large)
    places = [0.0]
    for _ in range(few + 1 if named else 7):
        places.append(round(places[-1] + luck.some(36 / large, 48 / large, 0.1), 6))
    comb(sheet, places, 90 / large)
    for a, b in zip(places, places[1:]):
        size(sheet, a, b, -26)
    x, y = sheet.at(0, 0)
    sheet.text(x + 60, y + 130, "DETAIL B")
    if named:
        sheet.text(x + 60, y + 116, f"SCALE {said[0]} : 1")
    return sheet


def unsaid(luck):
    """Rows, or places that differ by little, on a sheet that says no scale: only its sizes can prove one. Each number stands over its line,
    and that of a narrow place beside it: then the numbers of the rows below can be read at the line above their own."""
    luck.unsaid = True
    return luck.choice((rows, near))(luck)


def mixed(luck):
    """The same with filled and open arrows or slashes, and numbers above the line or in its gap."""
    luck.mixed = True
    return unsaid(luck)


KINDS = {"chain": chain, "gaps": gaps, "rows": rows, "near": near, "rounds": rounds, "sides": sides, "detail": detail, "unsaid": unsaid, "mixed": mixed}


def sheet_of(kind, seed):
    return KINDS[kind](Luck(f"{kind}-{seed}"))


def write(folder, seeds, first=0):
    """name -> the sizes of the sheet, each with its number, its place and its two ends or its circle."""
    folder = pathlib.Path(folder)
    folder.mkdir(parents=True, exist_ok=True)
    truth = {}
    for kind in KINDS:
        for seed in range(first, first + seeds):
            sheet = sheet_of(kind, seed)
            truth[f"{kind}-{seed}"] = sheet.sizes
            (folder / f"{kind}-{seed}.pdf").write_bytes(sheet.pdf())
    (folder / "truth.json").write_text(json.dumps(truth, indent=1) + "\n", encoding="utf-8")
    return truth


if __name__ == "__main__":
    made = write(sys.argv[1], int(sys.argv[2]) if len(sys.argv) > 2 else 5)
    print(f"{len(made)} sheets, {sum(map(len, made.values()))} sizes")
