"""Sheets of blocks that look like a flat plate from above and are none, and of real plates beside them (#382).

python3 -I tests/sheets/plates.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/plates.py --list                              the forms, and what has to come out

No sheet has a note that forbids to scale it. An even seed is in mm, an odd one in inch. Two of four seeds leave out the hidden lines, as
many sheets do. A flat plate is tried only when the views alone make no part. So each form that is no plate is there four times: with all
its sizes, with one missing (`-unsaid`), with one that contradicts the others (`-odd`), and with a letter for one (`-letter`).
`plain-odd` is a real plate that only this way builds. The truth has `flat_plate_mm3` too, the volume of the wrong part: the same outline
from above, as thick as the block all over. All shapes and sizes are made up here. Original code, no packages.
"""

import argparse
import dataclasses
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from grooves import between, both  # noqa: E402
from make import PAPERS, SCALES, attempt, clear, save  # noqa: E402
from parts import INCH, Bar, Long, Part, Rod, Round  # noqa: E402
from styles import Luck, looks  # noqa: E402

UNSAID, ODD, LETTER = "-unsaid", "-odd", "-letter"
# Per unit: how long, deep and high the block is, its hole, how far that is from the front (and twice as far from the left), how far a form reaches along the block,
# how deep it goes, and the same two for a slope that is only one short line. The inches
# are such that neither three decimals nor a sixteenth, which a measured size is rounded to, changes them.
SIZES = {
    "mm": ([96, 104, 118], [52, 58, 64], [14, 17, 20], [7, 9, 11], [16, 18, 21], [34, 38, 42], [4, 5, 6], [7, 8, 9], [2, 3]),
    "inch": ([3.75, 4.25, 4.5], [2, 2.25, 2.5], [0.5, 0.625, 0.75], [0.266, 0.344, 0.406], [0.5, 0.625, 0.75], [1.5, 2],
             [0.125, 0.25], [0.25, 0.375, 0.5], [0.125]),
}


@dataclasses.dataclass(frozen=True)
class Along:
    """What is cut away along x, from one end to the other: a triangle or a box with these corners (y, z), against the clock."""
    corners: tuple
    long: float

    def _bar(self):
        return Bar(self.corners, self.long)

    def volume(self):
        return self._bar().volume()

    def middle(self):
        y, x, z = self._bar().middle()
        return x, y, z

    def ray(self, p, way):
        found = [between(p[0], way[0], 0, self.long)]
        for (a, b), (c, d) in zip(self.corners, self.corners[1:] + self.corners[:1]):
            # How far inside of this side the ray begins, and how fast it goes in.
            far, fast = (c - a) * (p[2] - b) - (d - b) * (p[1] - a), (c - a) * way[2] - (d - b) * way[1]
            if abs(fast) < 1e-12:
                found.append((-math.inf, math.inf) if far > 0 else None)
            else:
                found.append((-far / fast, math.inf) if fast > 0 else (-math.inf, -far / fast))
        return both(*found)

    def lines(self, eye):
        out = [((0, *c), (self.long, *c)) for c in self.corners]
        return out + [((x, *a), (x, *b)) for x in (0, self.long) for a, b in zip(self.corners, self.corners[1:] + self.corners[:1])]

    def arcs(self):
        return []


class Block:
    """The numbers of one sheet. `hole`: a slope from end to end has none, because its hole would end in a slanted face."""

    def __init__(self, unit, luck):
        self.unit, self.views = unit, luck.pick([("front", "above"), ("front", "side", "above")])
        (self.long, self.deep, self.high, self.d, self.at, self.reach, self.down, self.short, self.low) = (luck.pick(some) for some in SIZES[unit])
        self.hole = Rod(2, (2 * self.at, self.at), self.d, 0, self.high)

    def part(self, title, corners, sizes, cuts=None, rounds=None):
        """`corners`: its outline from the front; `sizes`: those of the form. The others are the same for each."""
        long, deep, high, at = self.long, self.deep, self.high, self.at
        same = [Long("front", (0, 0, 0), (long, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, high), "left"),
                Long("above", (0, 0, 0), (0, deep, 0), "left", 1)]
        if self.hole:
            same += [Long("above", (0, 0, 0), (2 * at, at, 0), "left"), Long("above", (0, 0, 0), (2 * at, at, 0), "below"),
                     *(rounds or [Round("above", self.hole, "right", through=True)])]
        holes = (self.hole,) if self.hole else ()
        return Part(title, self.unit, "STEEL", self.views, (Bar(corners, deep),), cuts or holes, (*same, *sizes))

    def box(self):
        return (0, 0), (self.long, 0), (self.long, self.high), (0, self.high)

    def flat(self):
        """The volume of the flat plate that this block is not, in mm3."""
        hole = self.hole.volume() if self.hole else 0
        return (Bar(self.box(), self.deep).volume() - hole) * (INCH if self.unit == "inch" else 1.0) ** 3


def slope(b):
    """The top falls from one end to the other: from above nothing shows it."""
    b.hole, z = None, b.high - b.down
    return b.part("SLOPED BLOCK", ((0, 0), (b.long, 0), (b.long, z), (0, b.high)), (Long("front", (b.long, 0, 0), (b.long, 0, z), "right"),))


def cut_end(b, reach, down, title):
    """The top falls towards the right end, from there on."""
    x, z = b.long - reach, b.high - down
    corners = (0, 0), (b.long, 0), (b.long, z), (x, b.high), (0, b.high)
    return b.part(title, corners, (Long("front", (x, 0, b.high), (b.long, 0, z), "above"), Long("front", (b.long, 0, 0), (b.long, 0, z), "right")))


def part_slope(b):
    return cut_end(b, b.reach, b.down, "SLOPED BLOCK")


def short_slope(b):
    return cut_end(b, b.short, b.low, "BLOCK WITH A CUT EDGE")


def channel(b):
    """A channel from the front to the back, open at the top."""
    left = b.long - b.reach
    right, z = left + b.reach / 2, b.high - b.down
    corners = (0, 0), (b.long, 0), (b.long, b.high), (right, b.high), (right, z), (left, z), (left, b.high), (0, b.high)
    return b.part("BLOCK WITH A CHANNEL", corners, (
        Long("front", (0, 0, b.high), (left, 0, b.high), "above", 1), Long("front", (left, 0, b.high), (right, 0, b.high), "above"),
        Long("front", (right, 0, z), (right, 0, b.high), "right")))


def step(b):
    """The right end is lower."""
    x, z = b.long - b.reach, b.high - b.down
    corners = (0, 0), (b.long, 0), (b.long, z), (x, z), (x, b.high), (0, b.high)
    return b.part("STEPPED BLOCK", corners, (Long("front", (x, 0, b.high), (b.long, 0, z), "above"), Long("front", (b.long, 0, 0), (b.long, 0, z), "right")))


def from_side(b, title, corners, sizes):
    """The same forms, from one end to the other: only the view from the side has their outline."""
    b.views = ("front", "side", "above")
    return b.part(title, b.box(), sizes, (*([b.hole] if b.hole else []), Along(corners, b.long)))


def side_end(b, reach, down, title, is_step=False):
    y, z, top = b.deep - reach, b.high - down, b.high
    corners = ((y, z), (b.deep, z), (b.deep, top), (y, top)) if is_step else ((y, top), (b.deep, z), (b.deep, top))
    along = (Long("side", (0, y, top), (0, b.deep, z), "above"),) if y else ()
    return from_side(b, title, corners, (*along, Long("side", (0, b.deep, 0), (0, b.deep, z), "right")))


def side_slope(b):
    b.hole = None
    return side_end(b, b.deep, b.down, "SLOPED BLOCK")


def side_short_slope(b):
    return side_end(b, b.short, b.low, "BLOCK WITH A CUT EDGE")


def side_step(b):
    return side_end(b, b.reach / 4, b.down, "STEPPED BLOCK", True)


def side_channel(b):
    right, z = b.deep - b.short, b.high - b.down
    y = right - b.reach / 4
    return from_side(b, "BLOCK WITH A CHANNEL", ((y, z), (right, z), (right, b.high), (y, b.high)), (
        Long("side", (0, right, b.high), (0, b.deep, b.high), "above", 1), Long("side", (0, y, b.high), (0, right, b.high), "above"),
        Long("side", (0, right, z), (0, right, b.high), "right")))


def below(form):
    """The same block with its form at the bottom: from above it is dashed, or nothing shows it."""
    def turned_over(b):
        part = form(b)
        flip = lambda corners: tuple((x, b.high - z) for x, z in reversed(corners))
        up = {"above": "below", "below": "above"}
        point = lambda p: (*p[:2], b.high - p[2])
        size = lambda one: one if one.view == "above" else dataclasses.replace(one, a=point(one.a), b=point(one.b), side=up.get(one.side, one.side))
        adds = tuple(dataclasses.replace(bar, corners=flip(bar.corners)) for bar in part.adds)
        cuts = tuple(dataclasses.replace(cut, corners=flip(cut.corners)) if isinstance(cut, Along) else cut for cut in part.cuts)
        return dataclasses.replace(part, adds=adds, cuts=cuts, sizes=tuple(size(one) for one in part.sizes))
    return turned_over


def tall(form):
    """The same block as high as it is deep: its view from the front is as large as the one from above, and is not its other face."""
    def as_high(b):
        b.high = b.deep
        b.hole = Rod(2, b.hole.at, b.d, 0, b.high)
        return form(b)
    return as_high


def plain(b):
    return b.part("PLATE", b.box(), ())


def counterbored(b):
    """The wide end of the hole is dashed from the front, and no reason to doubt the plate."""
    z = b.high - b.down
    hole, wide = Rod(2, b.hole.at, b.d, 0, z), Rod(2, b.hole.at, round(b.d * 1.5, 3), z, b.high)
    return b.part("PLATE", b.box(), (), (hole, wide), (Round("above", hole, "right", through=True, wide=wide),))


def chamfered(b):
    """Both upper edges are cut, and both cuts have their sizes."""
    c, high, long = 2 * b.low, b.high, b.long
    corners = (0, 0), (long, 0), (long, high - c), (long - c, high), (c, high), (0, high - c)
    return b.part("PLATE", corners, (
        Long("front", (0, 0, high), (c, 0, high), "above"), Long("front", (long - c, 0, high), (long, 0, high), "above"),
        Long("front", (long, 0, 0), (long, 0, high - c), "right"), Long("front", (0, 0, 0), (0, 0, high - c), "left", 1)))


# For each form: what it is, the part, and whether it is a real plate.
SHAPES = {
    "slope": ("the top falls from end to end", slope, False),
    "part-slope": ("the top falls towards one end", part_slope, False),
    "short-slope": ("a slope that is only one short line", short_slope, False),
    "short-slope-below": ("the same at the bottom", below(short_slope), False),
    "channel": ("a channel through the top", channel, False),
    "channel-below": ("a channel through the bottom", below(channel), False),
    "step": ("one end is lower", step, False),
    "step-below": ("one end is cut from below", below(step), False),
    "side-slope": ("the top falls from the front to the back", side_slope, False),
    "side-short-slope-below": ("a short slope along the bottom", below(side_short_slope), False),
    "side-channel-below": ("a channel along the bottom", below(side_channel), False),
    "side-step-below": ("the back is cut from below", below(side_step), False),
    "slope-tall": ("as high as deep, and the top falls from end to end", tall(slope), False),
    "side-slope-tall": ("as high as deep, and the top falls to the back", tall(side_slope), False),
    "side-step-below-tall": ("as high as deep, and the back is cut from below", tall(below(side_step)), False),
    "plain": ("a plate with a hole", plain, True),
    "counterbore": ("a plate with a counterbored hole", counterbored, True),
    "chamfer": ("a plate with two chamfers", chamfered, True),
}
FORMS = {name + end: shape for name, shape in SHAPES.items() for end in ("", UNSAID, ODD, LETTER) if not (end and shape[2])}
FORMS["plain" + ODD] = SHAPES["plain"]


class NoRoom(ValueError):
    """The sizes of this seed fit on no paper without lying on each other."""


def height_of(part):
    """The size that says how far the form goes down: the last upright one at the right."""
    *_, its = (one for one in part.sizes if isinstance(one, Long) and one.side == "right")
    return its


def troubled(form, block):
    """(what the sheet shows, why it must ask)"""
    part = SHAPES[form.removesuffix(UNSAID).removesuffix(ODD).removesuffix(LETTER)][1](block)
    if form.endswith(UNSAID):
        gone = height_of(part)
        return dataclasses.replace(part, sizes=tuple(one for one in part.sizes if one is not gone)), "the size that says how far the block goes down is not on the sheet"
    if form.endswith(LETTER):
        its = height_of(part)
        return dataclasses.replace(part, sizes=tuple(dataclasses.replace(its, letter="H") if one is its else one for one in part.sizes)), "the size that says how far the block goes down is a letter, and nothing says what it stands for"
    if form == "plain" + ODD:
        # The view from the side says once more how deep the plate is, with a wrong number: the views alone make no part.
        wrong = Long("side", (0, 0, 0), (0, block.deep, 0), "below", said=round(block.deep + block.low, 3))
        return dataclasses.replace(part, views=("front", "side", "above"), sizes=(*part.sizes, wrong)), "two views say another depth"
    if form.endswith(ODD):
        its = height_of(part)
        low, high = sorted((its.a, its.b), key=lambda p: p[2])
        # The rest of the height beside it, with a wrong number: the two are not as high as the block.
        a, b = (high, (*high[:2], block.high)) if low[2] < 1e-9 else ((*low[:2], 0), low)
        said = round((b[2] - a[2]) + block.low, 3)
        return dataclasses.replace(part, sizes=(*part.sizes, Long(its.view, a, b, "right", 1, said=said))), "its heights do not add up"
    return part, None


def sheet(form, seed=0):
    """(the sheet, the truth of its part)"""
    words = f"plates/{form}/{seed}"
    luck = Luck(words)
    look, block = looks("tidy", luck), Block("inch" if seed % 2 else "mm", luck)
    look["sheet"], look["hidden"] = words, seed % 4 < 2 or SHAPES.get(form, (0, 0, False))[2]
    part, must_ask = troubled(form, block)
    truth = {**part.truth(), "flat_plate_mm3": round(block.flat(), 6), **({"must_ask": must_ask} if must_ask else {})}
    for paper in PAPERS[part.unit]:
        for scale in SCALES[part.unit]:
            if scale[0] < 1 and paper == PAPERS[part.unit][0]:
                continue  # larger paper before a smaller scale
            # No size may lie on another one: nobody could read it, and a question would prove nothing.
            if (s := attempt(part, look, words, paper, scale, {"form": form, "seed": seed})) and clear(s.labels):
                return s, truth
    raise NoRoom(f"{words}: no paper has room for it")


def write(out, form, seed=0):
    """The three files; gives the path of the PDF."""
    return save(out, f"{form}-{seed}", *sheet(form, seed))


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet of a block that is no flat plate, or of a real plate.")
    ask.add_argument("form", nargs="?", choices=FORMS)
    ask.add_argument("--seed", type=int, default=0, help="another number, another block of the same form; an odd one is in inch")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        for name, (about, _, is_plate) in FORMS.items():
            comes = f"the plate{', with a mark' * name.endswith(ODD)}" if is_plate else "a question, or the block with a mark" if name.endswith((UNSAID, ODD, LETTER)) else "the block, or a question"
            print(f"{name:20} {about}: {comes}")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
