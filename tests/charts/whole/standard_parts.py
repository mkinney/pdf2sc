"""The whole parts of the drawing standards (#301): each sheet has one way of writing that gives a wrong part when it is misread. STANDARDS.md has the
paragraphs. A sheet is a function that gives (the sheet, the part that is right, what else must hold). All parts are made up. Original code.

What else must hold: `must_ask`: no part without a question, and why; `says`: words of which one has to stand in the report or at a size;
`never`: words that no size may have; `quiet`: nothing was assumed, so the name has no "CHECK:" and the first line asks for nothing; `because`: what was
assumed, which the first line has to name.
"""

from lay import Sheet
from parts import INCH, Bar, Long, Part, Rod, Round

CASES = {}


def case(name, about):
    def keep(draw):
        CASES[name] = about, draw
        return draw
    return keep


def flat(title, wide, high, deep, *cuts, unit="mm", said=(None, None, None), sizes=(), views=("front", "side")):
    """A plate that is seen from the front, with its three sizes. `said`: their words, when they are no plain number."""
    words = [n or "" for n in said]
    return Part(title, unit, "STEEL", views, (Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep),), cuts, (
        Long("front", (0, 0, 0), (wide, 0, 0), "below", 1, letter=words[0]), Long("front", (0, 0, 0), (0, 0, high), "left", 1, letter=words[1]),
        Long("side", (0, 0, 0), (0, deep, 0), "below", letter=words[2]), *sizes))


def bored(title, wide, high, deep, x, z, d, words="", through=True, **more):
    """The same with one hole through it, whose place and size are given."""
    hole = Rod(1, (x, z), d, 0, deep)
    own = Long("front", (0, 0, 0), (x, 0, z), "below"), Long("front", (0, 0, 0), (x, 0, z), "left")
    return flat(title, wide, high, deep, hole, sizes=(*own, Round("front", hole, "right", through=through, letter=words)), **more)


def noted(name, sheet):
    """With the note that plain sizes are exact (#430), when the name of the case ends so. The note says a fact and assumes nothing."""
    if name.endswith("-basic"):
        sheet.words(40, 120, "NOTES:", "1. UNTOLERANCED DIMENSIONS ARE BASIC.")
    return sheet


# Units and numbers
@case("mm-on-an-inch-sheet", "a hole of 8 mm on a sheet in inches")
@case("mm-on-an-inch-sheet-basic", "a hole of 8 mm on a sheet in inches, and the note that plain sizes are exact")
def _(name):
    part = bored("PLATE", 3, 2, 0.375, 1, 0.75, 8 / INCH, "8 mm", unit="inch")
    return noted(name, Sheet(name, part)), part, {"quiet": True}


@case("inch-on-a-mm-sheet", "a hole of .375 IN on a sheet in mm")
@case("inch-on-a-mm-sheet-basic", "a hole of .375 IN on a sheet in mm, and the note that plain sizes are exact")
def _(name):
    part = bored("PLATE", 70, 45, 9, 25, 18, 0.375 * INCH, ".375 IN")
    return noted(name, Sheet(name, part)), part, {"quiet": True}


@case("point-at-half-height", "41·7, 8·5 and Ø9·5 with a raised point")
def _(name):
    part = bored("PLATE", 41.7, 32, 8.5, 15, 12, 9.5, "9·5", said=("41·7", None, "8·5"))
    return Sheet(name, part, scale=2), part, {}


@case("only-minus-on-an-inch-sheet", "a plate that is .640-.008 thick")
@case("only-minus-on-an-inch-sheet-basic", "a plate that is .640-.008 thick, and the note that plain sizes are exact")
def _(name):
    part = bored("PLATE", 2.5, 1.75, 0.64, 1, 0.75, 0.5, said=(None, None, ".640-.008"), unit="inch")
    return noted(name, Sheet(name, part)), part, {"quiet": True, "says": ["-0.008", "-.008"]}


# Notes
@case("untoleranced-is-basic", "a note says that plain sizes are exact, and the title block has a general tolerance")
def _(name):
    part = bored("PLATE", 60, 40, 8, 22, 16, 10)
    return noted(name, Sheet(name, part, general="±0.1")), part, {"quiet": True, "never": ["tolerance ±0.1", "tolerance +0.1"]}


@case("side-out-of-line", "the view from the side is drawn 6 points too high, and is taken as one of the part")
@case("side-out-of-line-basic", "the same, and the note that plain sizes are exact: the first line still names what was assumed")
def _(name):
    part = bored("PLATE", 60, 40, 8, 22, 16, 10)
    return noted(name, Sheet(name, part, off=6)), part, {"because": "Assumed: a view a little out of line belongs to the others"}


@case("shown-and-opposite", "-1 is as drawn, and -2 is its mirror image")
def _(name):
    part = bored("PLATE", 60, 40, 8, 22, 16, 10)
    s = Sheet(name, part)
    s.words(40, 120, "-1 SHOWN", "-2 OPPOSITE")
    return s, part, {"must_ask": "the sheet is for two parts, one the mirror image of the other"}


def counterbored(name, words, both):
    """A plate with a counterbore whose note says on which faces it is. The side view shows them as hidden lines."""
    x, z, deep = 24, 20, 20
    hole = Rod(1, (x, z), 8, 5 if both else 0, 15)
    wide = [Rod(1, (x, z), 16, 15, 20)] + ([Rod(1, (x, z), 16, 0, 5)] if both else [])
    places = Long("front", (0, 0, 0), (x, 0, z), "below"), Long("front", (0, 0, 0), (x, 0, z), "left")
    part = flat("PLATE", 60, 42, deep, hole, *wide, sizes=places)
    s = Sheet(name, part, scale=1.5)
    s.at_hole("front", x, z, 16 if both else 8, 55, 120 if both else 137, "Ø8 THRU", words)
    return s, part, {}


@case("both-sides", "a counterbore BOTH SIDES")
def _(name):
    return counterbored(name, "⌴ Ø16 ↧ 5 BOTH SIDES", both=True)


@case("far-side", "a counterbore FAR SIDE")
def _(name):
    return counterbored(name, "⌴ Ø16 ↧ 5 FAR SIDE", both=False)


# Holes
@case("table-with-x-and-y", "three holes with letters, their places and sizes in a table")
def _(name):
    some = (("A1", 12, 10, 6), ("A2", 48, 30, 6), ("B1", 30, 20, 11))
    part = flat("PLATE", 60, 40, 8, *(Rod(1, (x, y), d, 0, 8) for _, x, y, d in some))
    s = Sheet(name, part, scale=1.5, space=70)
    for letter, x, y, d in some:
        u, v = s.on("front", x, y)
        s.words(u + d / 2 * s.k + 5, v + d / 2 * s.k + 3, letter, kind="hole letter")
    u, v = s.on("front", 0, 0)
    s.words(u - 22, v - 9, "0,0", size=8, kind="zero")
    s.table(570, 520, (45, 45, 45, 80), [("HOLE", "X", "Y", "SIZE"), *((n, str(x), str(y), f"Ø{d} THRU") for n, x, y, d in some)])
    return s, part, {}


def threaded(name, words, deep=19, d=6.8, big=8, **more):
    """A block with a threaded hole from its front face, which only the note explains; the side view has its hidden lines."""
    x, z = 26, 20
    hole = Rod(1, (x, z), d, 0, deep)
    part = flat("BLOCK", 60, 40, 30, hole, sizes=(Long("front", (0, 0, 0), (x, 0, z), "below"), Long("front", (0, 0, 0), (x, 0, z), "left")))
    s = Sheet(name, part, scale=1.5)
    s.s.ring(*s.on("front", x, z), big / 2 * s.k, 0.5, start=100, end=370)
    s.at_hole("front", x, z, big, 55, 105, words)
    return s, part, more


@case("thread-and-drill-with-a-stroke", "M8 x 14/Ø6,8 x 19: thread 14 deep, drill 6.8 and 19 deep")
def _(name):
    return threaded(name, "M8 x 14/Ø6,8 x 19", says=["M8"])


@case("thread-and-depth-with-a-stroke", "M8 x 14/19: thread 14 deep, hole 19 deep")
def _(name):
    return threaded(name, "M8 x 14/19", says=["M8"])


@case("left-hand-thread", "M10 LH THRU")
def _(name):
    return threaded(name, "M10 LH THRU", deep=30, d=8.5, big=10, says=["left-hand", "LEFT-HAND", "LH"])


@case("right-hand-thread", "M10 THRU: the same block without LH, to compare with")
def _(name):
    return threaded(name, "M10 THRU", deep=30, d=8.5, big=10, says=["M10"])


# Views
@case("broken-view-full-length", "a shaft that is 640 long and drawn with a piece left out")
def _(name):
    r = 15
    bodies = Rod(0, (r, r), 20, 0, 40), Rod(0, (r, r), 30, 40, 600), Rod(0, (r, r), 20, 600, 640)
    part = Part("LONG SHAFT", "mm", "STEEL", ("front", "side"), bodies, (), (
        Long("front", (0, 0, 5), (40, 0, 5), "below"), Long("front", (600, 0, 5), (640, 0, 5), "below"), Long("front", (0, 0, 5), (640, 0, 5), "below", 1),
        Long("front", (0, 0, 5), (0, 0, 25), "left", round=True), Long("front", (640, 0, 5), (640, 0, 25), "right", round=True), Round("side", bodies[1], "right")))
    return Sheet(name, part, scale=0.5, at=(100, 280), large=True, space=130, cut=True), part, {}


@case("crossed-lines-are-flat", "thin crossed lines on the square end of a shaft")
def _(name):
    square = Bar(((40, 0), (62, 0), (62, 20), (40, 20)), 20)
    part = Part("SHAFT WITH A SQUARE", "mm", "STEEL", ("front", "side"), (Rod(0, (10, 10), 16, 0, 40), square), (), (
        Long("front", (0, 0, 2), (40, 0, 0), "below"), Long("front", (0, 0, 2), (62, 0, 0), "below", 1), Long("front", (0, 0, 2), (0, 0, 18), "left", round=True),
        Long("side", (0, 0, 0), (0, 20, 0), "below"), Long("side", (0, 20, 0), (0, 20, 20), "right")))
    s = Sheet(name, part, scale=2)
    s.cross("front", 40, 0, 62, 20)
    return s, part, {}


def half(name, words, whole):
    """The left half of a plate with a notch in each side, up to its middle line."""
    w, h, deep = 40, 44, 10
    drawn = Part("LINK", "mm", "STEEL", ("front", "side"), (Bar(((0, 0), (w, 0), (w, h), (0, h), (0, 32), (12, 32), (12, 12), (0, 12)), deep),), (), (
        Long("front", (0, 0, h), (12, 0, 32), "above"), Long("front", (0, 0, 0), (0, 0, 12), "left"), Long("front", (0, 0, 0), (0, 0, 32), "left", 1),
        Long("front", (0, 0, 0), (0, 0, h), "left", 2), Long("side", (0, 0, 0), (0, deep, 0), "below")))
    both = ((0, 0), (80, 0), (80, 12), (68, 12), (68, 32), (80, 32), (80, h), (0, h), (0, 32), (12, 32), (12, 12), (0, 12))
    right = Part("LINK", "mm", "STEEL", (), (Bar(both, deep),))
    s = Sheet(name, drawn, scale=1.5, at=(170, 250), space=80, gone=lambda p, q: p[0] == q[0] == w)
    s.middle("front", w, 0, h)
    a, b = s.on("front", 0, 0), s.on("front", w, 0)
    s.level(a, (b[0], b[1] - 10), a[1] - 30, words, arrows=(True, not whole), over=14 if whole else 0, extend=(True, False))
    return s, right, {}


@case("half-with-strokes-whole-size", "half a part with two strokes on its middle line; the size is that of the whole, with one arrow")
def _(name):
    return half(name, "80", True)


@case("half-with-strokes-half-size", "the same, and the size goes from the edge to the middle line")
def _(name):
    return half(name, "40", False)


def angled(name, angle):
    """A block with a step at one end and a hole nearer to its front face: its mirror image is another part."""
    hole = Rod(2, (15, 9), 8, 0, 14)
    outline = ((0, 0), (56, 0), (56, 32), (40, 32), (40, 14), (0, 14))
    part = Part("STEP BLOCK", "mm", "STEEL", ("front", "side", "above"), (Bar(outline, 30),), (hole,), (
        Long("front", (0, 0, 0), (56, 0, 0), "below"), Long("front", (56, 0, 0), (56, 0, 32), "right"), Long("front", (0, 0, 0), (0, 0, 14), "left"),
        Long("front", (40, 0, 32), (56, 0, 32), "above"), Long("side", (0, 0, 0), (0, 30, 0), "below"),
        Long("above", (0, 0, 0), (15, 9, 0), "left"), Long("above", (0, 0, 0), (15, 9, 0), "below"), Round("above", hole, "right", through=True)))
    first = angle == "first"
    return Sheet(name, part, at=(120, 380) if first else (120, 180), space=100, angle=angle, names_angle=False, angle_symbol=True), part, {}


@case("third-angle", "a part that is not its own mirror image, in third angle, with the sign")
def _(name):
    return angled(name, "third")


@case("first-angle", "the same part in first angle, with the sign")
def _(name):
    return angled(name, "first")
