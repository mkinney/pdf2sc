"""More sheets for causes.py (#360): a hatched section beside the front view, two parts that could be two views of one, and a view that is drawn
shorter than its size says. Each has one trouble that hid a view or a doubt. The parts are made up. Original code, no packages.
"""

from cuts import Cut
from drawn import View
from parts import Bar, Long, Part
from solid import VIEWS

CUT_AT = 20  # mm from the left end of the bar, beside its slot
HATCH = 8.5  # points between two lines of the hatching: 3 mm


def cut_bar():
    """A bar with a small slot. How wide and how deep the slot is stands at the detail, when there is one."""
    outline = (0, 0), (76, 0), (76, 30), (50, 30), (50, 25), (44, 25), (44, 30), (0, 30)
    return Part("CUT BAR", "mm", "STEEL", ("front", "side"), (Bar(outline, 18),), (), (
        Long("front", (0, 0, 0), (76, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, 30), "left"),
        Long("front", (0, 0, 30), (44, 0, 30), "above"), Long("side", (0, 0, 0), (0, 18, 0), "below"),
        Long("detail", (44, 0, 30), (50, 0, 30), "above"), Long("detail", (50, 0, 25), (50, 0, 30), "right")), "a bar with a small slot")


def steps(name, long, first, second):
    """A part that shows only its front, with all sizes of that: two steps, at 12 and at 26 mm of 40."""
    outline = (0, 0), (long, 0), (long, 12), (second, 12), (second, 26), (first, 26), (first, 40), (0, 40)
    return Part(name, "mm", "STEEL", ("front",), (Bar(outline, 20),), (), (
        Long("front", (0, 0, 0), (long, 0, 0), "below", 1), Long("front", (0, 0, 0), (second, 0, 0), "below"),
        Long("front", (0, 0, 40), (first, 0, 40), "above"), Long("front", (0, 0, 0), (0, 0, 40), "left", 1),
        Long("front", (0, 0, 0), (0, 0, 26), "left"), Long("front", (long, 0, 0), (long, 0, 12), "right")), "one of two parts whose steps are equally high")


def steps_a():
    return steps("STEPS A", 60, 18, 41)


def steps_b():
    return steps("STEPS B", 35, 10, 22)


def shortened():
    """A block that is drawn 80 mm long, and its size says 140."""
    return Part("SHORT BLOCK", "mm", "STEEL", ("front", "side"), (Bar(((0, 0), (80, 0), (80, 40), (0, 40)), 20),), (), (
        Long("front", (0, 0, 0), (80, 0, 0), "below", said=140), Long("front", (0, 0, 0), (0, 0, 40), "left"),
        Long("side", (0, 0, 0), (0, 20, 0), "below")), "a block that is drawn shorter than it is")


def look_of(cause, look, seed):
    """Thick edges and a fine hatching, which leans the other way on each second sheet."""
    if not cause.startswith("hatched"):
        return look
    return {**look, "thick": 1.2, "thin": 0.25, "hatch": HATCH, "hatch_turn": (45, 135)[seed % 2], "ruled": None}


def view_of(cause):
    """What draws the view from the side: a section on the hatched sheets."""
    def cut(s, part, name, asked, k):
        return Cut(s, part, name, asked, k, CUT_AT * VIEWS[name][0][0], "A")
    return cut if cause in ("hatched", "hatched-detail") else View


PARTS = {"cut-bar": cut_bar, "steps-a": steps_a, "shortened": shortened}
