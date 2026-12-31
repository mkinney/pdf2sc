"""Turned parts with round edges (#377): a disc with one and with four of them, a round at the shoulder of a shaft, an end and a rim that
are round from side to side; with and without the lines and circles where a round begins. All parts and numbers are made up. Original
code, no packages.
"""

from drawn import number
from lathe import TurnedPart, turned
from turned_view import long, radius_of, wide

BOTH = ("front", "side")
# The sizes of each part, in mm and in inches.
DISC = {"mm": (64, 14, 4), "inch": (2.5, 0.5, 0.125)}  # outside, thickness, radius
RING = {"mm": (64, 26, 18, 3), "inch": (2.5, 1, 0.75, 0.125)}  # outside, bore, thickness, radius
SHAFT = {"mm": ((24, 34), (46, 16), 5), "inch": ((1, 1.25), (1.75, 0.625), 0.18)}  # two steps, and the radius between them
PIN = {"mm": (22, 50), "inch": (0.75, 2)}  # diameter, length
RIM = {"mm": (60, 12), "inch": (2.5, 0.5)}  # diameter, thickness
LACKS = "a round has no size"


def part(title, unit, lathe, sizes, views, smooth):
    return TurnedPart(title, unit, "STEEL", views, (), (), tuple(sizes), "", lathe=lathe, smooth=smooth)


def across(lathe):
    return long("front", (0, 0, 0), (lathe.long(), 0, 0), "below", 1)


def text(unit, r, before="", behind=""):
    return f"{before}R{number(r, unit, {'lead': '.'})}{behind}"


def disc(unit, views=BOTH, smooth=True, said=None, sized=True):
    """One round edge. `said`: another number than it measures."""
    d, thick, r = DISC[unit]
    body = turned([(d, thick)], rounds={1: r})
    sizes = [across(body), wide(body, 0, "left")] + ([radius_of(body, 0, unit, text(unit, said or r))] if sized else [])
    return part("ROUND DISC", unit, body, sizes, views, smooth)


def ring(unit, views=BOTH, smooth=True, before="", behind="", count=1, other=0):
    """A disc with a bore and four round edges, two outside and two inside. `other`: the radius of the edges inside, without a size."""
    d, bore, thick, r = RING[unit]
    body = turned([(d, thick)], bore, {0: r, 1: r, 2: other or r, 3: other or r})
    r_out = d / 2
    hole = long("front", (thick, 0, r_out - bore / 2), (thick, 0, r_out + bore / 2), "right")
    sizes = [across(body), wide(body, thick / 2, "left"), type(hole)(**{**vars(hole), "round": True}),
             radius_of(body, 1, unit, text(unit, r, before, behind), count=count)]
    return part("ROUND RING", unit, body, sizes, views, smooth)


def shaft(unit, views=BOTH, smooth=True, edge=False):
    """A round at the shoulder. `edge`: the outer edge behind it is round too, with half of that radius and a size of its own."""
    (d, a), (e, b), r = SHAFT[unit]
    body = turned([(d, a), (e, b)], rounds={1: r, **({3: r / 2} if edge else {})})
    middle = body.widest()
    sizes = [long("front", (0, 0, middle - d / 2), (a, 0, 0), "below"), across(body), wide(body, 0, "left"), wide(body, a + b / 2, "right"),
             radius_of(body, 0, unit, way="left")]
    return part("ROUND SHOULDER", unit, body, sizes + ([radius_of(body, 1, unit)] if edge else []), views, smooth)


def pin(unit, views=BOTH, smooth=True):
    d, whole = PIN[unit]
    body = turned([(d, whole)], rounds={1: d / 2})
    return part("ROUND END", unit, body, [across(body), wide(body, 0, "left"), radius_of(body, 0, unit)], views, smooth)


def rim(unit, views=BOTH, smooth=True):
    d, thick = RIM[unit]
    body = turned([(d, thick)], rounds={0: thick / 2, 1: thick / 2})
    return part("ROUND RIM", unit, body, [across(body), wide(body, thick / 2, "left"), radius_of(body, 1, unit)], views, smooth)


def cases():
    """As in turned_limits.py."""
    out = {}
    for unit in ("mm", "inch"):
        for name, what, make in (("disc", "one round edge of a disc", disc), ("shoulder", "a round at the shoulder of a shaft", shaft),
                                 ("end", "an end that is a half ball", pin)):
            for how, smooth in (("", True), ("-bare", False)):
                about = f"{what}, {'without' if how else 'with'} the lines and circles where it begins"
                out[f"round-{name}{how}-{unit}"] = about, "part", make(unit, smooth=smooth), None
            out[f"round-{name}-alone-{unit}"] = f"{what}, and no view of the end", "part", make(unit, ("front",)), None
        for how, smooth in (("", True), ("-bare", False)):
            about = f"four round edges of a ring, {'without' if how else 'with'} the lines and circles where they begin"
            out[f"round-four{how}-{unit}"] = f"{about}, and 4X", "part", ring(unit, smooth=smooth, before="4X ", count=4), None
            out[f"round-four-once{how}-{unit}"] = f"{about}, and one radius", "marked", ring(unit, smooth=smooth), "one radius stands at one of four round edges"
        out[f"round-four-typ-{unit}"] = "four round edges of a ring, and TYP", "part", ring(unit, behind=" TYP"), None
        out[f"round-four-other-{unit}"] = f"4X, and two of the four are drawn half as large: {LACKS}", "marked", ring(unit, before="4X ", count=4, other=RING[unit][3] / 2), LACKS
        out[f"round-rim-{unit}"] = "a disc whose rim is a half circle", "marked", rim(unit), "one radius stands at one of two round edges"
        out[f"round-two-{unit}"] = "a round at the shoulder and another one at the edge", "part", shaft(unit, edge=True), None
        out[f"round-wrong-{unit}"] = "the radius is not the one that is drawn", "question", disc(unit, said=1.5 * DISC[unit][2]), "the radius does not fit its round"
        out[f"round-missing-{unit}"] = f"one round edge of a disc, and {LACKS}", "marked", disc(unit, sized=False), LACKS
    return out
