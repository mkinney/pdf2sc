"""Sheets of plates with chain lines that are no axis of a hole (#384): a frame for a marking, lines that show that both sides are alike,
lines through rows of holes, and crossings where a hole is missing.

python3 -I tests/sheets/chains.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/chains.py --list                              the forms, and what has to come out

An even seed is in mm, an odd one in inch. In half of the seeds the lines go on beyond the view, in the others they end inside of it, and two
of four have a view from the side too. All holes that are drawn have their sizes. In a form that begins with `gone-` a hole of the part is not
drawn, and only its middle lines are: no part may come from it without a mark. The plates are those of middles.py. Original code, no packages.
"""

import argparse
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from make import save  # noqa: E402
from middles import made, named, to_hole  # noqa: E402

INSIDE = -3  # points: a line that ends inside of its view


def chain(p, a, b):
    """A chain line in the view from above, which goes on beyond its ends or stops before them."""
    return ("above", (*a, 0), (*b, 0), *([INSIDE] if p.inside else []))


def upright(p, x):
    return chain(p, (x, 0), (x, p.deep))


def level(p, y):
    return chain(p, (0, y), (p.long, y))


def two(p):
    """Two unlike holes at places that are even about nothing."""
    return p.hole(p.b, p.e), p.hole(p.long - p.e, p.deep - p.c, p.large)


def sizes_of_two(p, one, other):
    return (*p.whole(), to_hole((0, 0), one, "below"), to_hole((0, 0), one, "left"), to_hole((p.long, 0), other, "below"),
            to_hole((0, p.deep), other, "left"), named(one, "left"), named(other))


def plate(p, *chains):
    holes = two(p)
    return p.part("PLATE", holes, sizes_of_two(p, *holes), chains)


def box(p):
    """A closed box between the two holes, in which a marking stands."""
    x1, x2, y1, y2 = p.x - p.c / 2, p.x + p.c, p.y - p.f / 2, p.y + p.c / 2
    corners = [(x1, y1), (x2, y1), (x2, y2), (x1, y2)]
    return plate(p, *(("above", (*a, 0), (*b, 0), 0) for a, b in zip(corners, corners[1:] + corners[:1])))


def one_line(p):
    return plate(p, upright(p, p.x))


def two_lines(p):
    return plate(p, upright(p, p.x), level(p, p.y))


def row(p, y, count=3):
    """Equal holes in a line, not even about the middle of the plate."""
    return [p.hole(p.b + i * p.e, y) for i in range(count)]


def sizes_of_row(p, holes):
    first = holes[0]
    steps = [to_hole(a.at, b, side) for a, b, side in zip(holes, holes[1:], ("above", "below"))]
    return (*p.whole(), to_hole((0, 0), first, "below"), *steps, to_hole((0, 0), first, "left"), named(holes[-1], count=len(holes)))


def row_line(p):
    """A line through a row of holes from end to end of the plate."""
    holes = row(p, p.e)
    return p.part("PLATE", holes, sizes_of_row(p, holes), (level(p, p.e),))


def row_in_middle(p):
    """The same row on the middle line of the plate."""
    holes = row(p, p.y)
    return p.part("PLATE", holes, sizes_of_row(p, holes), (level(p, p.y),))


def pair_line(p):
    """Two equal holes at the left, and the line between them that shows that they are alike."""
    holes = row(p, p.e, 2)
    return p.part("PLATE", holes, sizes_of_row(p, holes), (upright(p, p.b + p.e / 2),))


def alone(p):
    """A line that is none of these."""
    return plate(p, upright(p, p.x + p.c / 2))


def gone_corner(p):
    """Lines through two rows and two columns, and no hole at one crossing."""
    xs, ys = (p.b, 2 * p.b), (p.e, 2 * p.e)
    four = [p.hole(x, y) for y in ys for x in xs]
    sizes = (*p.whole(), to_hole((0, 0), four[0], "below"), to_hole(four[0].at, four[1], "above"), to_hole((0, 0), four[0], "left"),
             to_hole(four[0].at, four[2], "left"), named(four[1], count=3))
    chains = (*(level(p, y) for y in ys), *(upright(p, x) for x in xs))
    return p.part("PLATE", four[:3], sizes, chains), p.part("PLATE", four, sizes, chains)


def without(p, lines):
    """Two holes with their sizes, and a third one that is not drawn. `lines`: the middle lines of it."""
    holes = two(p)
    third, sizes = p.hole(p.x + p.c / 2, p.y + p.f / 2), sizes_of_two(p, *holes)
    chains = lines(*third.at, third.d)
    return p.part("PLATE", holes, sizes, chains), p.part("PLATE", (*holes, third), sizes, chains)


def gone_cross(p):
    return without(p, lambda x, y, d: (("above", (x - d, y, 0), (x + d, y, 0)), ("above", (x, y - d, 0), (x, y + d, 0))))


def gone_lines(p):
    return without(p, lambda x, y, d: (upright(p, x), level(p, y)))


GONE = "middle lines cross where the part has no hole, and one is missing on the drawing"
# For each form: what it is, the part, and why it must ask.
FORMS = {
    "box": ("a box of chain lines, a frame for a marking", box, None),
    "one-line": ("a line through the middle of the plate, which shows that its sides are alike", one_line, None),
    "two-lines": ("the same with two lines, and no hole at their crossing", two_lines, None),
    "row-line": ("a line through a row of holes from end to end", row_line, None),
    "row-in-middle": ("the row on the middle line of the plate", row_in_middle, None),
    "pair-line": ("a line in the middle between two equal holes", pair_line, None),
    "alone": ("a line that shows nothing of these", alone, None),
    "gone-corner": ("lines through two rows and two columns of holes, and one crossing has none", gone_corner, GONE),
    "gone-cross": ("the cross of a hole that is not drawn", gone_cross, GONE),
    "gone-lines": ("the same with two lines from end to end", gone_lines, GONE),
}


def sheet(form, seed=0):
    _, part, must_ask = FORMS[form]

    def of(p):
        p.inside = seed // 4 % 2 != seed // 2 % 2
        return part(p)
    for again in range(9):  # another plate, when its sizes have no room beside each other
        try:
            return made(f"chains/{form}/{seed}" + f"/{again}" * (again > 0), seed, of, must_ask)
        except ValueError:
            pass
    raise ValueError(f"{form} {seed}: no plate has room for its sizes")


def write(out, form, seed=0):
    """The three files; gives the path of the PDF."""
    return save(out, f"chain-{form}-{seed}", *sheet(form, seed))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet with chain lines that are no axis of a hole.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("--seed", type=int, default=0, help="another number, another plate of the same form; an odd one is in inch")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        for name, (about, _, must_ask) in FORMS.items():
            print(f"{name:14} {about}: {'a question, or a part with a mark' if must_ask else 'the part'}")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
