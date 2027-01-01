"""Sheets that must not give a part in silence (#266): a size is missing, two sizes do not agree, a table has the sizes of three parts, or the
sheet shows several parts put together. What each of them lacks stands as `must_ask` in its truth. The assemblies and their lists are made up.
Original code, no packages.
"""

import dataclasses

from drawn import half_round
from parts import Bar, Long, Part, Rod, Round


# The parts with a middle line across a whole view, and along which ways (x, y, z) their two sides are even about it. One length that way
# follows from the others and the line, so the right part needs no question (#383). A wrong part is a fault there as on any sheet.
EVEN = {"CLAMP HALF": (0, 1)}


def missing(part, luck):
    """One of the sizes is not on the sheet. Each part has only those that it needs, but for a length that a middle line gives."""
    out = int(luck.chance.random() * len(part.sizes))
    one = part.sizes[out]
    given = isinstance(one, Long) and way(one) in EVEN.get(part.title, ())
    return dataclasses.replace(part, sizes=part.sizes[:out] + part.sizes[out + 1:]), None if given else f"one size is missing: {told(one)}"


def told(one):
    if isinstance(one, Round):
        return f"the size of a round of {one.rod.d:g}"
    return f"the {'diameter' if one.round else 'length'} of {length(one):g}"


def beside_it(value, unit, luck):
    """Another number, too far away for a tolerance."""
    step = 0.125 if unit == "inch" else max(1, round(0.07 * value))
    return round(value + (step if value <= 2 * step else luck.pick([1, -1]) * step), 6)


def contradicting(part, luck):
    """The last piece of a row of sizes, with a number that does not add up to the whole; or the whole width again in another view."""
    axis = {"front": 0, "side": 1, "above": 0}
    found = []
    for view in part.views:
        row = [(sorted((one.a, one.b), key=lambda p: p[axis[view]]), one) for one in part.sizes if isinstance(one, Long) and one.view == view and one.side == "below"]
        ends = sorted({(b[axis[view]], b) for (_, b), _ in row}, key=lambda e: e[0])
        if len(ends) < 2:
            continue
        rest, there = Long(view, ends[-2][1], ends[-1][1], "below"), {(a[axis[view]], b[axis[view]]) for (a, b), _ in row}
        # Not a piece that has its size already, and none that is too short for its words.
        if (ends[-2][0], ends[-1][0]) not in there and length(rest) > 0.14 * part.box()[1][axis[view]]:
            found.append(rest)
    if found:
        more = luck.pick(found)
        why = "a row of sizes does not add up to the whole"
    elif "above" in part.views:
        rows = [one.row for one in part.sizes if isinstance(one, Long) and one.view == "above" and one.side == "below"]
        more, why = Long("above", (0, 0, 0), (part.box()[1][0], 0, 0), "below", max(rows, default=-1) + 1), "two views give another width"
    else:
        _, deep, high = part.box()[1]
        more, why = Long("side", (0, 0, high), (0, deep, high), "above"), "one thickness has two numbers"
    return dataclasses.replace(part, sizes=(*part.sizes, dataclasses.replace(more, said=beside_it(length(more), part.unit, luck)))), why


def lettered(part, luck):
    """Two sizes are letters, and a table has their numbers for three parts."""
    may = [i for i, one in enumerate(part.sizes) if isinstance(one, Long) or not (one.wide or one.deep)]
    first = may[int(luck.chance.random() * len(may))]
    second = luck.pick([i for i in may if i != first])
    sizes, columns = list(part.sizes), []
    for letter, i in zip("AB", sorted((first, second))):
        one = sizes[i]
        value = length(one) if isinstance(one, Long) else one.rod.d / 2 if half_round(one.rod) else one.rod.d
        said = (lambda n: f"{n:g}") if part.unit == "mm" else (lambda n: f"{n:.3f}")
        step = 0.0625 if part.unit == "inch" else max(1, round(0.08 * value))
        columns.append([letter, *(said(value + n * step) for n in range(3))])
        sizes[i] = dataclasses.replace(one, letter=letter)
    rows = tuple(zip(["NO", "-1", "-2", "-3"], *columns))
    return dataclasses.replace(part, sizes=tuple(sizes), table=rows), "a table has the sizes of three parts"


def way(one):
    """Along x, y or z, as its view and its side say."""
    if one.side in ("below", "above"):
        return 1 if one.view == "side" else 0
    return 1 if one.view == "above" else 2


def length(one):
    """What a size measures."""
    return abs(one.a[way(one)] - one.b[way(one)])


CHANGES = {"missing": missing, "contradicting": contradicting, "lettered": lettered}


def listed(*rows):
    return (("ITEM", "QTY", "NAME", "MATERIAL"), *((str(i), *row) for i, row in enumerate(rows, 1)))


def collars():
    """It has the outline of a turned part with two collars, and is three parts."""
    r = 20
    rods = [Rod(0, (r, r), d, a, b) for d, a, b in ((20, 0, 20), (40, 20, 42), (20, 42, 78), (36, 78, 98), (20, 98, 112))]
    low = [r - rod.d / 2 for rod in rods]
    return Part("SHAFT WITH COLLARS", "mm", "AS LISTED", ("front", "side"), tuple(rods), (), (
        Long("front", (0, 0, low[0]), (20, 0, 0), "below"), Long("front", (20, 0, 0), (42, 0, 0), "below"), Long("front", (42, 0, 0), (78, 0, 2), "below"),
        Long("front", (78, 0, 2), (98, 0, 2), "below"), Long("front", (0, 0, low[0]), (112, 0, low[4]), "below", 1),
        Long("front", (0, 0, low[0]), (0, 0, low[0] + 20), "left", round=True), Long("front", (20, 0, 0), (20, 0, 40), "left", 1, round=True),
        Long("front", (98, 0, 2), (98, 0, 38), "right", round=True)), "an assembly: a shaft with two collars",
                table=listed(("1", "SHAFT", "STEEL"), ("1", "COLLAR", "BRONZE"), ("1", "RING", "BRONZE")),
                items=((58, 0, 26), (29, 0, 34), (88, 0, 32)))


def pins():
    """A plate with two pins that stand out behind it."""
    some = [Rod(1, (x, 25), 8, 10, 32) for x in (15, 65)]
    return Part("PIN PLATE", "mm", "AS LISTED", ("front", "side"), (Bar(((0, 0), (80, 0), (80, 50), (0, 50)), 10), *some), (), (
        Long("front", (0, 0, 0), (15, 0, 25), "below"), Long("front", (15, 0, 25), (65, 0, 25), "below"), Long("front", (0, 0, 0), (80, 0, 0), "below", 1),
        Long("front", (0, 0, 0), (15, 0, 25), "left"), Long("front", (0, 0, 0), (0, 0, 50), "left", 1),
        Long("side", (0, 0, 0), (0, 10, 0), "below"), Long("side", (0, 0, 0), (0, 32, 21), "below", 1),
        Long("side", (0, 32, 21), (0, 32, 29), "right", round=True)), "an assembly: a plate and two pins",
                table=listed(("1", "PLATE", "STEEL"), ("2", "PIN", "HARD STEEL")), items=((36, 0, 38), (65, 0, 25)))


def capped():
    """A base and a wider cap on it, each a plain bar."""
    base, cap = Bar(((0.5, 0), (3.5, 0), (3.5, 1), (0.5, 1)), 1.5), Bar(((0, 1), (4, 1), (4, 1.375), (0, 1.375)), 1.5)
    return Part("BASE WITH CAP", "inch", "AS LISTED", ("front", "side"), (base, cap), (), (
        Long("front", (0, 0, 1), (0.5, 0, 0), "below"), Long("front", (0.5, 0, 0), (3.5, 0, 0), "below"), Long("front", (0, 0, 1), (4, 0, 1), "below", 1),
        Long("front", (0.5, 0, 0), (0, 0, 1), "left"), Long("front", (0.5, 0, 0), (0, 0, 1.375), "left", 1), Long("side", (0, 0, 0), (0, 1.5, 0), "below")),
                "an assembly: a base and a cap", table=listed(("1", "BASE", "STEEL"), ("1", "CAP", "ALUMINUM")), items=((1.2, 0, 0.5), (2.4, 0, 1.2)))


ASSEMBLIES = {"collars": collars, "pins": pins, "capped": capped}
