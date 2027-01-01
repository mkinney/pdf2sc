"""Sheets of plates and blocks whose sizes run to a middle line of the part, where no edge and no hole is (#383).

python3 -I tests/sheets/middles.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/middles.py --list                              the forms, and what has to come out

An even seed is in mm, an odd one in inch, and two of four seeds have a view from the side too. A form that begins with `off-` is a
counterexample: something there is a little out of the middle, and the sheet does not say how much. So is `note-between`: there only a note
says it, and no line which place it is about. No part may come from them without a mark.
All shapes and sizes are made up here. Original code, no packages.
"""

import argparse
import dataclasses
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from make import PAPERS, SCALES, attempt, clear, save  # noqa: E402
from parts import Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402

# Per unit: how long, deep and high the plate is, a small and a larger hole, five ways from a middle line, and how far a thing is beside
# the middle in the forms that begin with `off-`: the least is less than a point on the paper. No number here has a half that a sheet rounds.
SIZES = {
    "mm": ([92, 100, 116], [58, 64, 70], [9, 12, 15], [7, 8], [11, 13], [17, 19], [26, 31], [12, 14], [18, 21], [9, 10], [0.3, 1, 2]),
    "inch": ([3.75, 4.25, 4.75], [2.5, 2.75, 3], [0.375, 0.5, 0.625], [0.266, 0.313], [0.438, 0.516], [0.688, 0.813], [1.125, 1.313],
             [0.563, 0.625], [0.75, 0.875], [0.375, 0.438], [0.01, 0.04, 0.08]),
}


# Less than a quarter of a point on the paper.
LITTLE = {"mm": 0.07, "inch": 0.003}
# How a note says how far apart the two holes are: two seeds after each other have the same one, in mm and in inch.
WORDINGS = ("HOLE PITCH {}", "{} BETWEEN HOLES", "HOLES {} CENTER TO CENTER", "HOLES {} O.C.", "{} CTR TO CTR", "HOLE DISTANCE {}", "HOLE CENTRE DISTANCE {}",
            "HOLES {} APART")
# Notes with a number that say nothing of a place.
ORDINARY = {"mm": (("BREAK SHARP EDGES 0.5 MAX", "INTERPRET PER ASME Y14.5-2018"), ("HARDEN TO 58-62 HRC", "ALL FILLETS R2", "SEE SHEET 1 OF 2")),
            "inch": (("BREAK SHARP EDGES .015 MAX", "MATERIAL: 6061-T6 ALUMINUM"), ("FINISH 125 RMS ALL OVER", "ALL CHAMFERS .03 X 45\u00b0", "REV 2"))}


class Plate:
    """The numbers of one sheet. `x`, `y`: where the middle of the outline is."""

    def __init__(self, unit, luck, seed=0):
        self.pair = seed // 2  # the same for two seeds after each other
        self.unit, self.views = unit, luck.pick([("front", "above"), ("front", "side", "above")])
        (self.long, self.deep, self.high, self.small, self.large, self.a, self.b, self.c, self.e, self.f, self.off) = (luck.pick(some) for some in SIZES[unit])
        self.x, self.y = self.long / 2, self.deep / 2

    def hole(self, x, y, d=None):
        return Rod(2, (x, y), d or self.small, 0, self.high)

    def upright(self, x=None):
        """The middle line from the front to the back in the view from above."""
        x = self.x if x is None else x
        return "above", (x, 0, 0), (x, self.deep, 0)

    def level(self, y=None):
        y = self.y if y is None else y
        return "above", (0, y, 0), (self.long, y, 0)

    def whole(self):
        return (Long("above", (0, 0, 0), (self.long, 0, 0), "below", 1), Long("above", (0, 0, 0), (0, self.deep, 0), "left", 1))

    def part(self, title, holes, sizes, chains, corners=None):
        box = corners or ((0, 0), (self.long, 0), (self.long, self.high), (0, self.high))
        high = Long("front", (0, 0, 0), (0, 0, self.high), "left")
        return Part(title, self.unit, "STEEL", self.views, (Bar(box, self.deep),), tuple(holes), (high, *sizes), chains=tuple(chains))


def along(y, x1, x2, side="below", row=0):
    """A size from left to right in the view from above."""
    return Long("above", (x1, y, 0), (x2, y, 0), side, row)


def up(x, y1, y2, side="left", row=0):
    return Long("above", (x, y1, 0), (x, y2, 0), side, row)


def named(rod, way="right", count=1):
    return Round("above", rod, way, count=count, through=True)


def to_hole(p, rod, side, row=0):
    """From a point of a middle line or an edge to a hole."""
    return Long("above", (*p, 0), (*rod.at, 0), side, row)


def one_line(p):
    """Two unlike holes, left and right of one middle line; their other way is from the edge."""
    one, two = p.hole(p.x - p.a, p.c), p.hole(p.x + p.b, p.e, p.large)
    return p.part("PLATE", (one, two), (*p.whole(), to_hole((p.x, 0), one, "below"), to_hole((p.x, 0), two, "below"),
                                        to_hole((0, 0), one, "left"), to_hole((p.long, 0), two, "right"), named(one, "left"), named(two)), (p.upright(),))


def two_lines(p):
    """The same with both ways from middle lines."""
    one, two = p.hole(p.x - p.a, p.y - p.c), p.hole(p.x + p.b, p.y + p.f, p.large)
    return p.part("PLATE", (one, two), (*p.whole(), to_hole((p.x, 0), one, "below"), to_hole((p.x, 0), two, "below"),
                                        to_hole((0, p.y), one, "left"), to_hole((p.long, p.y), two, "right"), named(one, "left"), named(two)),
                  (p.upright(), p.level()))


def in_middle(p):
    """One hole where two middle lines cross: it needs no other size."""
    one = p.hole(p.x, p.y, p.large)
    return p.part("PLATE", (one,), (*p.whole(), named(one)), (p.upright(), p.level()))


def on_line(p):
    """A hole on the middle line, and one beside it."""
    one, two = p.hole(p.x, p.c, p.large), p.hole(p.x + p.b, p.deep - p.c)
    return p.part("PLATE", (one, two), (*p.whole(), to_hole((0, 0), one, "left"), to_hole((p.x, p.deep), two, "above"),
                                        to_hole((p.long, p.deep), two, "right"), named(one, "left"), named(two)), (p.upright(),))


def to_edge(p):
    """No size goes across the whole plate: one runs from the middle line to its right end."""
    one = p.hole(p.x - p.a, p.c)
    return p.part("PLATE", (one,), (p.whole()[1], along(0, p.x, p.long, row=1), to_hole((p.x, 0), one, "below"), to_hole((0, 0), one, "left"),
                                    named(one)), (p.upright(),))


def front(a, c, side, row=0):
    """A size in the front view, between two of its places (x, z)."""
    return Long("front", (a[0], 0, a[1]), (c[0], 0, c[1]), side, row)


def stepped(p, sizes, less=0):
    """A block with a step at both ends. `sizes`: those from left to right. `less`: the left step is so much nearer to the middle line."""
    x, z, left = p.b, 2 * p.high, p.x - p.b + less
    corners = ((0, 0), (p.long, 0), (p.long, p.high), (p.x + x, p.high), (p.x + x, z), (left, z), (left, p.high), (0, p.high))
    # How high the whole block is; the size of the plate goes to its step.
    high = front((p.long, 0), (p.x + x, z), "right")
    return p.part("STEPPED BLOCK", (), (*sizes, high, p.whole()[1]), (("front", (p.x, 0, 0), (p.x, 0, z)),), corners)


def half_sizes(p, less=0):
    """Only the right half has sizes."""
    return stepped(p, (front((p.x, 2 * p.high), (p.x + p.b, 2 * p.high), "above"), front((p.x, 0), (p.long, 0), "below")), less)


def between_steps(p):
    """One size from step to step and one across the whole, and nothing from one to the other."""
    return stepped(p, (front((p.x - p.b, 2 * p.high), (p.x + p.b, 2 * p.high), "above"), front((0, 0), (p.long, 0), "below")))


def off_half_sizes(p):
    """The left step has no size, and is a little nearer to the middle line than the right one."""
    return half_sizes(p, p.off)


def half_holes(p):
    """Two equal holes, and only the right one has a size from the middle line."""
    two = [p.hole(p.x + way * p.b, p.c) for way in (-1, 1)]
    return p.part("PLATE", two, (*p.whole(), to_hole((p.x, 0), two[1], "below"), to_hole((0, 0), two[0], "left"), named(two[1], count=2)), (p.upright(),))


def between(p):
    """Two equal holes, one size from one to the other, and nothing from an edge."""
    two = [p.hole(p.x + way * p.b, p.c) for way in (-1, 1)]
    return p.part("PLATE", two, (*p.whole(), along(p.c, two[0].at[0], two[1].at[0]), to_hole((0, 0), two[0], "left"), named(two[1], count=2)), (p.upright(),))


def between_four(p):
    """Four equal holes with one size each way."""
    four = [p.hole(p.x + u * p.b, p.y + v * p.e) for v in (-1, 1) for u in (-1, 1)]
    return p.part("PLATE", four, (*p.whole(), to_hole(four[0].at, four[1], "below"), to_hole(four[0].at, four[2], "left"), named(four[3], count=4)),
                  (p.upright(), p.level()))


def said(way):
    """As half-holes, but the left hole is farther from the line by so little that it looks even. A size for reference says so."""
    def form(p):
        two = p.hole(p.x - p.b - LITTLE[p.unit], p.c), p.hole(p.x + p.b, p.c)
        one = {"end": to_hole((0, 0), two[0], "below", 1), "line": to_hole((p.x, 0), two[0], "below"), "between": to_hole(two[0].at, two[1], "above")}[way]
        return p.part("PLATE", two, (*p.whole(), to_hole((p.x, 0), two[1], "below"), dataclasses.replace(one, reference=True),
                                     to_hole((0, 0), two[0], "left"), named(two[1], count=2)), (p.upright(),))
    return form


def note_between(p):
    """As said-between, and a note among the others says it."""
    two = p.hole(p.x - p.b - LITTLE[p.unit], p.c), p.hole(p.x + p.b, p.c)
    far = f"{two[1].at[0] - two[0].at[0]:.3f}"
    part = p.part("PLATE", two, (*p.whole(), to_hole((p.x, 0), two[1], "below"), to_hole((0, 0), two[0], "left"), named(two[1], count=2)), (p.upright(),))
    return dataclasses.replace(part, notes=(WORDINGS[p.pair % len(WORDINGS)].format(far if p.unit == "inch" else far.rstrip("0")),))


def plain_notes(p):
    """As half-holes, with notes that have numbers and say nothing of a place."""
    some = ORDINARY[p.unit]
    return dataclasses.replace(half_holes(p), notes=some[p.pair % len(some)])


def beside(form):
    """The same sheet, and its upright middle line is a little beside the middle of the outline, with all that is measured from it."""
    def moved(p):
        p.x += p.off
        return form(p)
    return moved


def off_between(p):
    """The two holes with one size between them are a little out of the middle, and the middle line is not."""
    two = [p.hole(p.x + p.off + way * p.b, p.c) for way in (-1, 1)]
    return p.part("PLATE", two, (*p.whole(), to_hole(two[0].at, two[1], "below"), to_hole((0, 0), two[0], "left"), named(two[1], count=2)), (p.upright(),))


def off_half(p):
    """Only the right hole has a size from the middle line, and the left one is not as far from it."""
    two = p.hole(p.x - p.b + p.off, p.c), p.hole(p.x + p.b, p.c)
    return p.part("PLATE", two, (*p.whole(), to_hole((p.x, 0), two[1], "below"), to_hole((0, 0), two[0], "left"), named(two[1], count=2)), (p.upright(),))


def off_in_middle(p):
    """The hole is a little beside the place where the two middle lines cross."""
    one = p.hole(p.x + p.off, p.y, p.large)
    return p.part("PLATE", (one,), (*p.whole(), named(one)), (p.upright(), p.level()))


BESIDE = "the middle line is not in the middle of the outline, and no size says where it is"
# For each form: what it is, the part, and why it must ask.
FORMS = {
    "one-line": ("two holes with sizes from one middle line", one_line, None),
    "two-lines": ("two holes with sizes from two middle lines", two_lines, None),
    "in-middle": ("one hole where two middle lines cross", in_middle, None),
    "on-line": ("a hole on the middle line, and one beside it", on_line, None),
    "to-edge": ("a size from the middle line to an outer edge, and none across the whole", to_edge, None),
    "half-sizes": ("a stepped block with half sizes on one side", half_sizes, None),
    "between-steps": ("the same block with one size from step to step, and one across the whole", between_steps, None),
    "half-holes": ("two equal holes, one of them with a size from the middle line", half_holes, None),
    "between": ("two equal holes with one size between them", between, None),
    "between-four": ("four equal holes with one size each way", between_four, None),
    "said-end": ("two holes that look even, and a size for reference from the end to the left one says that they are not", said("end"), None),
    "said-line": ("the same with a size for reference from the left hole to the middle line", said("line"), None),
    "said-between": ("the same with a size for reference between the holes", said("between"), None),
    "plain-notes": ("as half-holes, and notes with a number that is about something else", plain_notes, None),
    "note-between": ("two holes that look even, and a note says how far apart they are", note_between, "a note says how far apart the holes are, and that is not even about the line"),
    "off-one-line": ("as one-line, the middle line a little off the middle", beside(one_line), BESIDE),
    "off-on-line": ("as on-line, the middle line a little off the middle", beside(on_line), BESIDE),
    "off-two-lines": ("as two-lines, the upright line a little off the middle", beside(two_lines), BESIDE),
    "off-half-sizes": ("as half-sizes, the left step a little nearer to the middle line", off_half_sizes, "the left step has no size, and is not as far from the middle line as the right one"),
    "off-between": ("as between, the two holes a little off the middle line", off_between, "the two holes are not even about the middle line, and no size says where they are"),
    "off-half": ("as half-holes, the left hole a little nearer to the middle line", off_half, "the left hole has no size, and is not as far from the middle line as the right one"),
    "off-in-middle": ("as in-middle, the hole a little beside the crossing", off_in_middle, "the hole is not in the middle, and no size says where it is"),
}


def made(words, seed, form, must_ask, hidden=True):
    """(the sheet, the truth of its part) of this form, a function that takes a Plate. It gives a part, or the one that is drawn and the one that is meant."""
    luck = Luck(words)
    look, plate = looks("tidy", luck), Plate("inch" if seed % 2 else "mm", luck, seed)
    look["sheet"], look["hidden"] = words, hidden
    given = form(plate)
    part, meant = given if isinstance(given, tuple) else (given, given)
    part = dataclasses.replace(part, views=("front", "side", "above") if seed % 4 > 1 else ("front", "above"))
    truth = {**meant.truth(), **({"must_ask": must_ask} if must_ask else {})}
    for paper in PAPERS[part.unit]:
        for scale in SCALES[part.unit]:
            if scale[0] < 1 and paper == PAPERS[part.unit][0]:
                continue  # larger paper before a smaller scale
            # No size may lie on another one: nobody could read it, and a question would prove nothing.
            if (s := attempt(part, look, words, paper, scale, {"form": words.split("/")[1], "seed": seed})) and clear(s.labels):
                return s, truth
    raise ValueError(f"{words}: no paper has room for it")


def sheet(form, seed=0):
    return made(f"middles/{form}/{seed}", seed, *FORMS[form][1:])


def write(out, form, seed=0):
    """The three files; gives the path of the PDF."""
    return save(out, f"middle-{form}-{seed}", *sheet(form, seed))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet with sizes that run to a middle line.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("--seed", type=int, default=0, help="another number, another plate of the same form; an odd one is in inch")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        for name, (about, _, must_ask) in FORMS.items():
            print(f"{name:14} {about}: {'a question, or the part with a mark' if must_ask else 'the part'}")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
