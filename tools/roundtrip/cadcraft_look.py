"""How a sheet by CADCraft looks (#566): the choices, the few looks in which each two of them stand together at least once, and what each choice
is in CADCraft's dimension styles. The names of the variables (DIMTAD, DIMBLK, ...) are those that CADCraft v0.22.1 prints with its command
`commands`. Original code."""

import dataclasses
import functools
import itertools
import random
import re

from sheet_look import Look

# The first of each row is the usual one.
ENDS = {"filled": ("", "filled arrows"), "closed": ("_CLOSED", "closed arrows"), "blank": ("_CLOSEDBLANK", "closed arrows, empty"), "open": ("_OPEN", "open arrows"),
        "open-30": ("_OPEN30", "open arrows of 30 degrees"), "dot": ("_DOT", "dots"), "circle": ("_DOTBLANK", "empty circles"), "slash": ("_OBLIQUE", "slashes"),
        "tick": ("_ARCHTICK", "thick slashes"), "no-ends": ("_NONE", "nothing at the ends of the lines")}
MORE_ENDS = {"open-90": ("_OPEN90", "open arrows of 90 degrees"), "small-dot": ("_DOTSMALL", "small dots"), "origin": ("_ORIGIN", "circles for an origin"), "origin-2": ("_ORIGIN2", "double circles for an origin"), "box": ("_BOXFILLED", "filled boxes"),
             "box-blank": ("_BOXBLANK", "empty boxes"), "datum": ("_DATUMFILLED", "filled triangles of a datum"), "datum-blank": ("_DATUMBLANK", "empty triangles of a datum"),
             "integral": ("_INTEGRAL", "integral signs")}
FONTS = {"sans": ("DejaVu Sans", "DejaVu Sans"), "serif": ("DejaVu Serif", "DejaVu Serif"), "liberation": ("Liberation Sans", "Liberation Sans"),
         "stroke": ("CADCraft Stroke", "CADCraft's own font of strokes, as in a new drawing")}
ROWS = {
    "ends": {k: about for k, (_, about) in ENDS.items()},
    "font": {k: about for k, (_, about) in FONTS.items()},
    "number": {"point": "decimal point", "comma": "decimal comma", "fraction": "inch fractions, one digit above the other", "feet": "feet and inches: 0'-4 1/2\""},
    "tolerance": {"plain": "no tolerance", "plus-minus": "each size with ±", "uneven": "each size with + and - that differ", "limits": "each size as two limits"},
    "turn": {"along": "texts along their lines", "level": "all texts level", "level-rounds": "lengths along, rounds level"},
    "pen": {"black": "black, two widths", "colour": "each kind of line in its colour", "one-pen": "black, one width for all lines"},
    "place": {"above": "text above its line", "in-line": "text in a gap of its line"},
    "sheet": {"scaled": "a layout with a scale", "fitted": "the model as it is, fitted to the page, no scale"},
    "call": {"dimension": "holes with a diameter dimension", "leader": "holes with a leader and a typed text"},
    "second": {"one": "one unit", "brackets": "the second unit in brackets"},
}
USUAL = {row: next(iter(choices)) for row, choices in ROWS.items()}
ABOUT = {name: about for choices in ROWS.values() for name, about in choices.items()} | {name: about for name, (_, about) in MORE_ENDS.items()}
ROW_OF = {name: row for row, choices in ROWS.items() for name in choices} | dict.fromkeys(MORE_ENDS, "ends")
# CADCraft v0.22.1 prints two fractions above each other wrongly, also those of feet: of +1/32 over -1/64 it makes +1 over 32^-1/64. Nobody can read that.
IMPOSSIBLE = {frozenset((("number", n), ("tolerance", t))) for n in ("fraction", "feet") for t in ("uneven", "limits")}
TRIES = 40  # lists of looks that pairs() tries
FEET = re.compile(r"(?:(\d+)'-)?(\d+ \d+/\d+|\d+/\d+|\d+)\"")


@dataclasses.dataclass(frozen=True)
class CadLook(Look):
    ends: str = "filled"
    font: str = "sans"
    feet: bool = False
    turn: str = "along"
    pen: str = "black"
    in_line: bool = False
    fitted: bool = False
    leader: bool = False

    def plain(self, text):
        if self.feet and text:
            def inches(m):
                whole, _, rest = m[2].rpartition(" ")
                whole, rest = (m[2], "") if "/" not in m[2] else (whole, rest)
                return " ".join(filter(None, (str(int(m[1] or 0) * 12 + int(whole or 0)), rest)))
            text = FEET.sub(inches, text)
        if self.tolerance == "limits" and not self.fraction and text:
            text = text.replace("/", " – ")
        return super().plain(text)

    def style(self, room):
        """The variables of the dimension style. `room`: units of the model for a millimetre of the paper."""
        block = (ENDS | MORE_ENDS)[self.ends][0]
        step = 0.1 if self.unit == "mm" else 0.005
        out = {"DIMTXSTY": "NOTES", "DIMTXT": 3.5, "DIMASZ": 3.5, "DIMEXE": 1.5, "DIMEXO": 1, "DIMGAP": 1, "DIMSCALE": round(room, 9), "DIMTAD": 0 if self.in_line else 1,
               "DIMTIH": int(self.turn == "level"), "DIMTOH": int(self.turn != "along"), "DIMDEC": 3 if self.unit == "mm" else 4, "DIMZIN": 8, "DIMTZIN": 8,
               "DIMDSEP": self.marker, "DIMLUNIT": 2, "DIMCEN": 0, **({"DIMBLK": block} if block else {})}
        if self.fraction:  # 6: to 1/64. DIMFRAC 0: one digit above the other; 2: in one line. DIMZIN 1: also zero feet
            out |= {"DIMLUNIT": 4, "DIMFRAC": 2, "DIMDEC": 6, "DIMZIN": 1} if self.feet else {"DIMLUNIT": 5, "DIMFRAC": 0, "DIMDEC": 6, "DIMZIN": 0}
        if self.tolerance in ("even", "uneven"):
            out |= {"DIMTOL": 1, "DIMTP": 2 * step if self.tolerance == "uneven" else step, "DIMTM": step, "DIMTDEC": 3, "DIMTOLJ": 1}
        if self.tolerance == "limits":
            out |= {"DIMLIM": 1, "DIMTP": step, "DIMTM": step, "DIMTDEC": 4}
        if self.fraction and self.tolerance:  # a tolerance in the same fractions
            out |= {"DIMTP": 1 / 64, "DIMTM": 1 / 64, "DIMTDEC": 6}
        if self.second:
            out |= {"DIMALT": 1, "DIMALTF": 1 / 25.4 if self.unit == "mm" else 25.4, "DIMALTD": 4 if self.unit == "mm" else 2, "DIMALTU": 2, "DIMALTZ": 8}
        return out


def choices(name):
    """{row: choice} of a look, the usual choice where the name says nothing."""
    some = {} if name == "usual" else {ROW_OF[n]: n for n in name.split("+")}
    return USUAL | some


def look(name):
    """The look with this name: "usual", or the choices that are not as usual with a + between."""
    c = choices(name)
    exact = c["number"] in ("fraction", "feet")
    signs = {"point": 6, "comma": 6, "fraction": 6, "feet": 11}[c["number"]] + (0 if c["tolerance"] in ("plain", "limits") else 7)
    signs *= 2 if c["second"] == "brackets" else 1
    tall = {"limits": 1.5, "uneven": 1.5}.get(c["tolerance"], 1.0) * (1.25 if c["number"] == "fraction" else 1.0)
    return CadLook(
        about="; ".join(ABOUT[n] for r, n in c.items() if n != USUAL[r]) or "the usual look: filled arrows, DejaVu Sans, decimal point, a layout with a scale",
        unit="in" if exact else "own", fraction=exact, feet=c["number"] == "feet", marker="," if c["number"] == "comma" else ".", times="X ",
        tolerance={"plain": "", "plus-minus": "even"}.get(c["tolerance"], c["tolerance"]), second="brackets" if c["second"] == "brackets" else "",
        wide=1.5 if c["number"] == "feet" else 1.15, high=tall, side=(2.9 * signs + 6) / 8 / tall if c["turn"] != "along" else 1.0, ends=c["ends"], font=c["font"], turn=c["turn"], pen=c["pen"], in_line=c["place"] == "in-line",
        fitted=c["sheet"] == "fitted", leader=c["call"] == "leader")


def name_of(some):
    return "+".join(n for r, n in some.items() if n != USUAL[r]) or "usual"


@functools.cache
def pairs():
    """The names of the looks in which each two choices of two rows stand together at least once, but for the IMPOSSIBLE: the shortest list of TRIES."""
    return min((_covering(random.Random(n)) for n in range(TRIES)), key=len)


def _covering(chance):
    """One such list: always the choices that bring the most new pairs, and chance says which of the equal ones."""
    rows = list(ROWS)
    left = {frozenset(((r, a), (s, b))) for r, s in itertools.combinations(rows, 2) for a in ROWS[r] for b in ROWS[s]} - IMPOSSIBLE
    order = sorted(left, key=sorted)
    out = []
    while left:
        some = dict(chance.choice([p for p in order if p in left]))
        for r in chance.sample(rows, len(rows)):
            if r not in some:
                new = lambda a: sum(frozenset(((r, a), one)) in left for one in some.items())
                free = [a for a in ROWS[r] if all(frozenset(((r, a), one)) not in IMPOSSIBLE for one in some.items())]
                some[r] = max(free, key=lambda a: (new(a), sum((r, a) in p for p in left), chance.random()))
        left -= {frozenset(p) for p in itertools.combinations(some.items(), 2)}
        out.append(name_of({r: some[r] for r in rows}))
    return out


def singles():
    """Each choice alone, the rest as usual, and every other end of a line that CADCraft has."""
    return ["usual", *(n for r, some in ROWS.items() for n in some if n != USUAL[r]), *MORE_ENDS]


def parts(name):
    """The fifteen parts of a look, ten plates and five turned ones (numbers of look_parts.py). Only inch sizes can be written as fractions."""
    if look(name).fraction:
        return [*range(3, 60, 6), *range(5, 30, 6)]
    return [*range(0, 30, 3), *range(2, 15, 3)]
