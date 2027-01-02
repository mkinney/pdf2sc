"""The styles of the made-up sheets as data (#266). A style is what it changes of BASE: a pair of numbers is a range and a list is a
choice, and the seed takes one of each. So two sheets of one style differ as much as two programs do. What is usual was looked up on the
published sheets in tests/public and is written down in docs/decisions/266-made-up-sheets.md. Original code, no packages.
"""

import math
import random


class Luck:
    """Chance that is the same for the same words, on each computer: only `random()` is promised to stay as it is."""

    def __init__(self, words):
        self.chance = random.Random(words)

    def between(self, low, high):
        return round(low + (high - low) * self.chance.random(), 3)

    def pick(self, some):
        return some[int(self.chance.random() * len(some))]

    def take(self, said):
        if isinstance(said, tuple) and len(said) == 2 and not isinstance(said[0], str):
            return self.between(*said)
        return self.pick(said) if isinstance(said, list) else said


# Not by hand: also for a sheet that has a look of its own, as the charts have (paper.py).
BY_MACHINE = {"by_hand": False, "fractions": False, "marks": "", "zeros": True, "ruled": 0, "crossed": False}
BASE = {
    # Lines, in points of 1/72 inch
    "thick": (1.0, 1.9), "thin_share": (0.35, 0.5), "dash": ["4 2", "5 2.5", "6 3"], "chain": ["10 2 2 2", "12 3 3 3", "8 2 1 2"],
    # Arrows: their form, how long they are, and half of their angle
    "arrows": ["fill", "fill", "fill", "open", "slash"], "arrow": (6.5, 10), "spread": (0.14, 0.24),
    # Letters and numbers
    "size": (8.5, 12), "signs": ["text", "drawn"], "words": ["above", "gap"], "upright": [True, True, False], "lead": [".", ".", "0."],
    "through": ["THRU", "THRU", "THRU ALL"],
    # Dimensions: the gap at the outline, how far lines go over, the first line, the next ones; leaders
    "gap": (0.8, 4), "over": (3, 7), "first": (25, 36), "step": (20, 27), "lift": (22, 34), "shoulder": (8, 18), "from_middle": [True, False],
    # The sheet. "papers" is not used; without it each sheet would get another look.
    "papers": ["usual"], "space": (16, 44), "zones": [False, False, True], "title": ["rows", "cells", "strip"], "border": (0.7, 1.6), "digits": [2, 3],
    "ink": (0, 0, 0), "ink_hidden": (0, 0, 0), "ink_centre": (0, 0, 0), "ink_sizes": (0, 0, 0),
    # What it says of itself
    "angle": "third", "names_angle": True, "angle_symbol": [True, False], "names_unit": True, "tolerance": [True, True, False],
    # What else is on it, by its name in ASIDES (asides.py); how often each
    "asides": (),
    # Its letters. "font": of our own (letters.py), inside of the PDF; "lines": strokes, "filled": shapes, and no text. `hand`: whose hand it is,
    # none is a plotter; `pen`: how wide its line is, in sizes. `named`: does the PDF say which letter each shape of the font is, and
    # `own_table`: does the font itself? `block_letters`: another kind in the title block.
    "letters": "helvetica", "hand": None, "pen": (0.07, 0.11), "named": True, "own_table": True, "block_letters": None,
    # What it does with its views (cuts.py): a section, with the way and the distance of its hatching, and whether its line runs through the
    # other view; a detail, so many times larger; a view that is broken. `clear`: more room for that beside a view. `strokes`: each dash is a line; "anywhere": and
    # the pattern does not always begin with a whole dash.
    "section": False, "hatch": (5, 9), "hatch_turn": [45, 45, 135], "cut_across": [True, False], "detail": None, "broken": False,
    "break": ["wave", "zigzag"], "clear": 0, "strokes": False,
    # A sheet as people made them before there were computers. `by_hand`: its sizes are written by hand, in the words of that time (script.py, byhand.py,
    # wording.py): with fractions or not, with which marks for feet and inches, with zeros behind a number or not. `ruled`: how far lines by ruler
    # and compass miss (ruler.py), 0 is a machine. `crossed`: somebody changed a size or two.
    **BY_MACHINE,
    # Is the sheet a picture (raster.py)? "screen": a clean screenshot; "grey", "two": a scan in grey, or in black and white only. `tilt`: how it lay on
    # the glass, in degrees; `pull`: how much longer the scan is than the sheet; `soft`: over how many dots an edge fades.
    "picture": None, "dpi": 150, "tilt": (-1.1, 1.1), "pull": (-0.004, 0.004), "soft": (1.2, 2.0),
    # A colour in all faces of the views, and how the sheet says how many holes are alike.
    "filled": None, "count": "4X",
    # Why no part may come from the sheet (unfit.py): the name of what is changed; or it shows an assembly.
    "wrong": None, "assembly": False,
    # An old sheet as a picture ("picture": "old", aged.py). Each trouble is a switch, 0 is none and 1 is much. The paper: `yellow`, and `uneven` light.
    # The ink: it `ran`, or thin lines are `faint` and break. `dust`, `creases`, a `torn` corner, `stains`, the `back` of the sheet shines through, and `atop` a size
    # stands a stamp or a pencil note. `bent`: how much it curved on the glass, in points. `hard`: black and white only; `copies`: so many copies of
    # copies; `blue`: a blueprint. `lost`: nobody can read one of its sizes.
    "yellow": 0, "uneven": 0, "ran": 0, "faint": 0, "dust": 0, "creases": 0, "torn": 0, "stains": 0, "back": 0, "atop": None, "bent": 0, "hard": False,
    "copies": 0, "blue": 0, "lost": None,
    # Large pale words in wide strokes that lie under the whole drawing (asides.py): how dark they are, 0 is none.
    "watermark": 0,
    # Each second filled arrow head is worn to a lump, grown together with the line at its tip.
    "worn": False,
    # Are the lengths counted from one zero edge, at lines without arrows (zero_edge.py), and is the 0 at the low or at the high end of a row?
    "zero_edge": None,
    # Are the edges drawn that something hides? Many sheets leave them out (plates.py).
    "hidden": True,
    # A picture of the screen keeps its colours (raster.py); and a red stamp was pressed over the first view (asides.py).
    "colours": False, "pressed": False,
}

# What a sheet needs that becomes a picture: raster.py paints lines and shapes, no text and no dashes of the PDF.
PAINTED = {"letters": ["filled", "filled", "lines"], "hand": [None, None, None, 0.5], "pen": (0.09, 0.13), "strokes": True}

# Sizes by hand; then the lines too; then such a sheet after fifty years.
WRITTEN = {"by_hand": True, "letters": "written", "hand": (0, 1), "pen": (0.07, 0.105), "size": (12.5, 16), "arrows": ["fill", "open"], "arrow": (7, 11.5), "spread": (0.11, 0.2),
           "words": ["above", "gap", "gap"], "upright": [True, False, False], "fractions": [True, True, False], "marks": ["", "inch", "inch", "feet"], "zeros": [True, False],
           "step": (27, 34), "zones": False, "angle_symbol": False}
INKED = {**WRITTEN, "ruled": (0.6, 1.3), "thick": (1.3, 2.3), "thin_share": (0.32, 0.45), "chain": ["18 3 3 3", "24 4 2 4", "14 3 4 3"], "dash": ["5 2.5", "7 3", "4 2.5"],
         "border": (1.0, 2.2), "section": [True, False, False]}
AGED = {**INKED, "same": "inked", "picture": "old", "dpi": [110, 125, 150, 150], "tilt": (-2, 2), "soft": (1.2, 2), "bent": [0, 1, 2, 3], "yellow": (0, 1), "uneven": (0.1, 1), "ran": [0, 0.4, 0.9],
        "faint": [0, 0.4, 0.9], "dust": [0.2, 0.5, 1], "creases": [0, 0, 0.5, 1], "torn": [0, 0, 0.5, 1], "stains": [0, 0, 0.5, 1], "back": [0, 0, 0.5, 1],
        "atop": [None, None, "stamp", "pencil"]}

STYLES = {
    "tidy": {"about": "nothing but the views, their sizes, a frame and a title block that names all"},
    "marks": {"about": "a logo, a stamp and small symbols beside the views",
              "asides": [("logo", "stamp", "small symbol"), ("logo", "small symbol", "small symbol"), ("stamp", "small symbol", "small symbol")]},
    "pictures": {"about": "a picture of the part in lines, a shaded one, or both, beside the views",
                 "asides": [("line picture",), ("shaded picture",), ("line picture", "shaded picture")]},
    "no-unit": {"about": "no word names the unit; the numbers are written as in mm or as in inches", "names_unit": False},
    "angle": {"about": "first or third angle, and only a symbol says which, or nothing does", "angle": ["first", "first", "third"], "names_angle": False},
    "colour": {"about": "coloured sizes, and short notes that are not level", "asides": ("aslant note", "aslant note"),
               "ink_sizes": [(0, 0, 0.8), (0.8, 0, 0), (0, 0.45, 0.1), (0.6, 0, 0.6)], "ink_centre": [(0, 0, 0), (0.8, 0, 0), (0.4, 0.4, 0.4)],
               "ink_hidden": [(0, 0, 0), (0, 0, 0), (0.4, 0.4, 0.4)]},
    "hand": {"about": "a font that looks like lettering by hand", "letters": "font", "hand": (0, 1)},
    "no-table": {"about": "a font whose letters the PDF does not name: a person reads them, a copy of the text is nonsense", "letters": "font", "named": False,
                 "hand": [None, None, 0.5], "own_table": [True, False]},
    "lines": {"about": "letters as strokes or as filled shapes, plain or by hand, and no text; sometimes the title block is text",
              "letters": ["lines", "lines", "filled"], "hand": [None, None, 0.25, 0.75], "block_letters": [None, None, "helvetica"]},
    "strokes": {"about": "each dash of a hidden line or a centre line is a line of its own, and the pattern begins anywhere", "strokes": "anywhere"},
    "section": {"about": "one view is a section with hatching, and a line with two letters says where it is cut", "section": True, "clear": 24, "first": (48, 56),
                "lift": (36, 46), "over": (3, 5)},
    "detail": {"about": "a small place stands beside the views again, larger, and only there with its size", "detail": [2, 2, 4]},
    "broken": {"about": "a piece of a long view is left out, so that some sizes are longer than their lines", "broken": True},
    "filled": {"about": "the faces of the views are painted in a light colour", "filled": [(0.88, 0.88, 0.88), (0.82, 0.9, 1), (1, 0.95, 0.78), (0.72, 0.76, 0.8)]},
    "count": {"about": "the number of holes stands behind the size, as 4 PLCS, or there is only TYP", "count": ["4 PLCS", "4 PLACES", "TYP"]},
    "missing": {"about": "one size is not on the sheet: no part without a question", "wrong": "missing"},
    "contradicting": {"about": "two sizes do not agree: no part without a question", "wrong": "contradicting"},
    "table": {"about": "two sizes are letters, and a table has their numbers for three parts: no part without a question", "wrong": "lettered", "asides": ("table",)},
    "assembly": {"about": "several parts put together, with numbers in circles and a list: no part without a question", "assembly": True, "asides": ("table",)},
    "screenshot": {"about": "a clean picture of the screen, a PNG and no PDF", "picture": "screen", "dpi": [110, 130, 150, 200], **PAINTED},
    "scan": {"about": "a rough scan of the same sheet as in screenshot: a PDF that holds only a picture, turned a little, with noise and dust", "same": "screenshot",
             "picture": ["grey", "grey", "two"], "dpi": [150, 150, 200, 200], **PAINTED},
    "written": {"about": "sizes and notes written by hand, no sign like the next one: fractions, DIA. and DRILL in words", **WRITTEN},
    "inked": {"about": "all of it by hand: lines by ruling pen and compass that miss a little, and sizes as in written", **INKED},
    "old-scan": {"about": "a scan or copy of a sheet as in inked, after many years: yellow, worn, stained, torn, bent, copied", **AGED, "hard": [False, False, True], "copies": [0, 0, 1, 2]},
    "blueprint": {"about": "white lines on uneven blue, of a sheet as in inked", **AGED, "blue": (0.3, 1), "atop": [None, None, "pencil"], "creases": [0, 0.5, 1]},
    "crossed": {"about": "by hand, and one size or two are crossed out: the new number beside it counts; some of them are scans", **INKED, "crossed": True, "picture": [None, None, "old"],
                "dpi": [125, 150], "tilt": (-1, 1), "yellow": (0, 1), "uneven": (0, 0.6), "dust": (0.1, 0.4)},
    "unreadable": {"about": "an old scan on which nobody can read one of the sizes: no part without a question", **AGED, "same": "unreadable", "hard": [False, True],
                   "copies": [0, 1], "stains": [0.5, 1], "creases": [0.5, 1], "torn": [0.5, 1], "lost": ["blot", "hole", "rubbed"]},
    "one-pen": {"about": "the lines of the sizes are drawn with the pen of the edges: no width tells them apart", "thin_share": (1.0, 1.0)},
    "large-arrows": {"about": "arrows as long as those of a large sheet that was printed small", "arrow": (16.5, 19)},
    "zero-edge": {"about": "each length is counted from one zero edge: a row of numbers at thin lines without arrows, and one of them is 0", "zero_edge": ["low", "low", "high"]},
    "wrong-unit": {"about": "the title block names the other unit, left over from its template, and the scale that it names fits the lines only in the right one", "names_unit": "other"},
    "one-pen-strokes": {"about": "one-pen and strokes at once: each dash is a line of its own, in a pen as wide as the edges or nearly so, which draws the sizes too",
                        "strokes": "anywhere", "thin_share": [0.82, 0.9, 1.0, 1.0]},
    "no-ends": {"about": "dimension lines and leaders with nothing at their ends: no arrow, no slash and no dot", "arrows": "none"},
}

COLOURED = {"picture": "screen", "dpi": [130, 150, 200], **PAINTED, "colours": True, "arrows": "fill", "thick": (0.5, 0.7), "thin_share": (1.0, 1.0)}
NAMED = {"blue": (0, 0.2, 0.9)}  # a single colour is no choice, and a triple would be one

# Troubles that only a picture has, each found on real pictures that may not be shown (#163): the kind of trouble, and no sheet. They are
# for the reader of pictures (reader/tests/made_pictures.rs), and are in no table of the sheets that SolidCraft opens.
PICTURES = {
    "slim-heads": {"about": "a small, soft picture of the screen: sizes drawn nearly as heavy as the edges, with short and slim arrow heads", "picture": "screen",
                   "dpi": [110, 130], **PAINTED, "thin_share": (0.75, 0.95), "arrows": "fill", "arrow": (6.5, 8.5), "spread": (0.16, 0.22), "soft": (2.0, 3.0)},
    "dots": {"about": "a clean picture of the screen whose dimension lines end in small filled rounds, not in arrow heads", "picture": "screen",
             "dpi": [130, 150, 200], **PAINTED, "arrows": "dot"},
    "wide-heads": {"about": "a clean picture of the screen whose arrow heads are filled, short and as wide as 80 to 90 degrees", "picture": "screen",
                   "dpi": [150, 200], **PAINTED, "arrows": "fill", "arrow": (3.6, 4.6), "spread": (0.72, 0.78)},
    "watermark": {"about": "a clean picture of the screen whose black drawing lies over large, pale words in wide strokes", "picture": "screen",
                  "dpi": [130, 150, 200], **PAINTED, "arrows": "fill", "watermark": (0.24, 0.32)},
    "worn-heads": {"about": "a clean picture of the screen on which one of the two arrow heads of each size is worn to a lump", "picture": "screen",
                   "dpi": [130, 150, 200], **PAINTED, "arrows": "fill", "worn": True},
    # Pictures in colours whose lines all have one width (#361): only their form and their colour tell the sizes from the edges.
    "coloured-sizes": {"about": "a clean picture of the screen: thin black edges, and sizes in one colour, all lines of one width", **COLOURED,
                       "ink_sizes": [(0, 0.7, 0), (0, 0.2, 0.9), (0.85, 0, 0), (0.7, 0, 0.7)]},
    "coloured-edges": {"about": "the same the other way round: the edges have a colour, and the sizes are black", **COLOURED,
                       "ink": [(0, 0.2, 0.9), (0.8, 0, 0), (0, 0.6, 0.6)]},
    "one-colour": {"about": "all lines of one width and of one colour: only their form tells them apart", **COLOURED, "same": "coloured-sizes",
                   **dict.fromkeys(("ink", "ink_hidden", "ink_centre", "ink_sizes"), "blue")},
    "red-stamp": {"about": "thin black edges, blue sizes, and a red stamp pressed over a view", **COLOURED, "ink_sizes": "blue", "pressed": True},
    "zero-edge-seen": {"about": "a clean picture of the screen of a sheet as in zero-edge", "picture": "screen", "dpi": [130, 150, 200], **PAINTED, "zero_edge": ["low", "low", "high"]},
}
ALL = {**STYLES, **PICTURES}


def sheet_name(part, style, seed):
    """What the luck of a sheet begins with. Two styles that show the same sheet have the same one."""
    return f"{part}/{ALL[style].get('same', style)}/{seed}"


def looks(style, luck):
    """What a sheet of this style looks like, with the luck of its seed."""
    said = {**BASE, **ALL[style]}
    # A colour, a triple, is no range; and all is taken in one order, so that a new entry at the end changes nothing before it.
    look = {name: luck.take(said[name]) for name in said if name not in ("about", "same")}
    look |= {name: NAMED[n] for name, n in look.items() if isinstance(n, str) and n in NAMED}
    look["thin"] = max(0.35, look["thick"] * look["thin_share"])
    # The rules of drawing ask for room for the number between two lines.
    look["step"] = max(look["step"], 1.9 * look["size"])
    look["spread"] = min(look["spread"], math.pi / 4)
    if look["by_hand"]:
        look["step"] = max(look["step"], 2.3 * look["size"])
        if look["section"]:  # its line and letters need room
            look["clear"], look["first"], look["lift"] = 24, max(48, look["first"]), max(36, look["lift"])
        if look["fractions"]:  # their small digits need more dots
            look["dpi"] = max(150, look["dpi"])
    return look
