"""Sheets of one block with tapped holes whose note says the usual thing in other words (#372): one form each.

python3 -I tests/sheets/worded.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/worded.py --list                              the forms, and what has to come out

A thread without the letters of its series, the class glued to the series, the limit number of the tap in brackets, "Tapped Hole" in
place of the series, and a font that is set so loosely that a program finds a blank in the middle of a word. Beside each stands the same
part with the usual note. The parts and their sizes are made up; the drawing of the hole is that of tapped.py. Original code, no packages.
"""

import pathlib
import sys
from dataclasses import dataclass

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from letters import DEEP  # noqa: E402
from notes import Note  # noqa: E402
from paper import Paper  # noqa: E402
from parts import INCH, Bar, Long, Part  # noqa: E402
from styles import Luck  # noqa: E402
from tapped import SIZES, Hole, Sizes, Tapped, laid, main, save  # noqa: E402

# An inch thread on a sheet in mm: outside and drill are those of the inch one.
IN_MM = Sizes("1/4-20 UNC-2B", 0.25 * INCH, 0.201 * INCH, 1.3, 12, 18, (), *(getattr(SIZES["mm"], n) for n in ("block", "at", "wide")))
FAR = {"inch": 1, "mm": 25}  # from the first hole to the second
LOOSE, UNEVEN = 0.105, 0.03  # in sizes of the letters: how far two letters stand apart more than usual, and how much that differs


@dataclass(frozen=True)
class Form:
    unit: str
    words: str  # of the note, with {depth}
    what: str
    inches: bool = True  # an inch thread, also on a sheet in mm
    through: bool = True
    end: str = "even"  # as in tapped.py
    twice: bool = False
    loose: bool = False
    comes: str = "part"  # as in tapped.py; "question": no part
    body = "block"
    point = False
    wide = ""

    @property
    def sizes(self):
        return IN_MM if self.inches and self.unit == "mm" else SIZES[self.unit]

    @property
    def about(self):
        hole = f"{'two holes' if self.twice else 'one hole'} {'through' if self.through else 'with a floor'}"
        return f"{self.what}; {hole}, {self.unit}"


def forms():
    out = {}
    for unit in SIZES:
        metric = unit == "mm"
        name = "M10X1.5" if metric else "1/4-20"
        full = name if metric else "1/4-20 UNC-2B"
        said = {
            "usual": (full, "the usual note", {}),
            "bare": ("1/4-20", "a fraction without the letters of its series", {}),
            "glued": ("1/4-20 UNC2B", "the class glued to the series", {}),
            "limit": (f"{full} (H3 TAP)", "the limit number of the tap in brackets", {}),
            "said": (f"{name} Tapped Hole", "Tapped Hole in place of the series", {}),
            "loose": (full, "a font that is set loosely", {"loose": True}),
        }
        for n, (words, what, more) in said.items():
            inches = not metric or n in ("bare", "glued")
            for twice in (False, True):
                for through in (True, False):
                    end = f"{unit}-{n}-{'thru' if through else 'deep'}{'-twice' if twice else ''}"
                    out[end] = Form(unit, f"{'2X ' if twice else ''}{words} {{depth}}", what, inches, through, twice=twice, comes="part" if through else "mark", **more)
        more = {
            "said-open": Form(unit, f"{name} Tapped Hole", "Tapped Hole, and no word says how deep", not metric, False, "short", comes="mark"),
            "said-open-thru": Form(unit, f"{name} Tapped Hole", "Tapped Hole, and only the lines say that it goes through", not metric),
            "loose-words": Form(unit, f"2X {name} TAPPED HOLE (H3 TAP) {{depth}}", "many words in a font that is set loosely", not metric, twice=True, loose=True),
            "no-pitch": Form(unit, f"{'M10X1.4' if metric else '1/4-22'} {{depth}}", "a pitch that is in no table", not metric, comes="mark"),
            "no-class": Form(unit, "1/4-20 UNC9B {depth}", "a class that does not exist", comes="question"),
            "outside": Form(unit, "1/4-20 UNC2A {depth}", "the class of a screw at a hole", comes="question"),
            "places-behind": Form(unit, f"TAP THRU {name} (2 places)", "TAP and THRU before the thread, and how many behind it", not metric, twice=True),
            "times-behind": Form(unit, f"{name} tap thru (x2)", "how many behind the note, with an x before the number", not metric, twice=True),
            "bottom": Form(unit, f"{name} BOTTOM TAP", "a blind hole, and no word says how deep", not metric, False, "short", comes="question"),
            "other-word": Form(unit, f"{full} (H3 PIN) {{depth}}", "another word in brackets", not metric, comes="question"),
        }
        out |= {f"{unit}-{n}": form for n, form in more.items()}
    return out


FORMS = forms()


class Loose(Paper):
    """Each letter stands a little too far from the one before it, and not each as far as the others."""

    def step(self, a, b):
        return LOOSE + UNEVEN * ((7 * ord(a) + 13 * ord(b)) % 7 - 3) / 3

    def wide(self, words, size=None):
        own = size or self.size
        return super().wide(words, size) + sum(self.step(a, b) for a, b in zip(words, words[1:])) * own

    def text(self, x, y, words, size=None, turn=0):
        own, whole = size or self.size, Paper.wide
        co, si = self.turned(turn)
        u = 0
        for i, c in enumerate(words):
            if i:
                u += self.step(words[i - 1], c) * own
            if c != " ":
                super().text(x + u * co, y + u * si, c, size, turn)
            u += whole(self, c, size)

    @staticmethod
    def turned(turn):
        way = complex(0, 1) ** (turn / 90)
        return way.real, way.imag


def holes_of(form):
    x, y = form.sizes.at
    return [Hole(form, form.sizes, at) for at in ([(x, y), (x + FAR[form.unit], y)] if form.twice else [(x, y)])]


class Worded(Tapped):
    def holes(self):
        return holes_of(self.form)


def words(form):
    s = form.sizes
    deep = f"{s.threaded:g}".removeprefix("0") if form.unit == "inch" else f"{s.threaded:g}"
    return form.words.format(depth="THRU" if form.through else f"{DEEP}{deep}").strip()


def part_of(form):
    s, holes = form.sizes, holes_of(form)
    (wide, deep, high), (x, y) = s.block, s.at
    rods = [rod for hole in holes for rod in hole.rods()]
    sizes = [Long("front", (0, 0, 0), (wide, 0, 0), "below"), Long("front", (0, 0, 0), (0, 0, high), "left"),
             Long("side", (0, 0, 0), (0, deep, 0), "below"), Long("above", (0, 0, 0), (x, y, 0), "left"), Long("above", (0, 0, 0), (x, y, 0), "below")]
    if form.twice:  # two sizes side by side, each at a line of its own
        sizes.append(Long("above", (x, y, 0), (holes[1].at[0], y, 0), "below"))
    sizes.append(Note(rods[-1], words(form), None, kind="thread", count=len(holes)))
    return Part("TAPPED BLOCK", form.unit, "STEEL", ("front", "side", "above"), (Bar(((0, 0), (wide, 0), (wide, high), (0, high)), deep),), tuple(rods), tuple(sizes), form.about)


def views_of(s, part, k, form):
    names = ["right" if v == "side" else v for v in part.views]
    return {n: Worded(s, part, n, [one for one in part.sizes if one.view == v], k, form) for n, v in zip(names, part.views)}


def sheet(name, seed=0):
    """(the sheet, the truth of its part)"""
    form = FORMS[name]
    part = part_of(form)
    made = {"worded": name, "seed": seed, "comes": form.comes}
    s = laid(form, made, part, Luck(f"worded/{name}/{seed}"), views_of, Loose if form.loose else Paper)
    truth = part.truth()
    if form.comes != "part":
        truth |= {"must_ask": form.about, "asks": "part"}
    truth["threads_mm"] = [round(form.sizes.outside * (INCH if form.unit == "inch" else 1), 9)] * (2 if form.twice else 1)
    return s, truth


def write(out, name, seed=0):
    return save(out, f"worded-{name}-{seed}", *sheet(name, seed))


if __name__ == "__main__":
    main("Makes one made-up test sheet with a thread whose note says the usual thing in other words.", FORMS, write)
