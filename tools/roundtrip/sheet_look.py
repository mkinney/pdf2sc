"""How a sheet of SolidCraft looks (#554): each choice of its settings that the round trip tries, and what a printed text says in that look. The names
and values of the settings are those of SolidCraft's own commands (drawing.create, drawing.set, drawing.sheet.set, drawing.dimension.add,
drawing.export; Apache-2.0, crates/engine/src/schema). Original code."""

import dataclasses
import random
import re
from fractions import Fraction

INCH = 25.4
MOST = {"mm": 3, "in": 4}  # decimals
SIGNS = {"diameter": "Ø", "radius": "R"}
NAMED = {"mm": "mm", "in": "inches"}


@dataclasses.dataclass(frozen=True)
class Look:
    """The usual look, and what is different in another one."""

    about: str = "the usual look: ISO with a point, third angle, filled arrows, black"
    unit: str = "own"  # of the sheet; "own" is that of the part
    first: bool = False  # first angle
    create: dict = dataclasses.field(default_factory=dict)  # for drawing.create
    drawing: dict = dataclasses.field(default_factory=dict)  # for drawing.set
    sheet: dict = dataclasses.field(default_factory=dict)  # for drawing.sheet.set
    export: dict = dataclasses.field(default_factory=dict)  # for drawing.export
    papers: tuple = ()  # [(name, width, height)]: papers that no template has
    times: str = "× "
    marker: str = "."
    zero: bool = True  # 0.5 and not .5
    least: int = 0  # decimals: 2 writes 40.00
    fraction: bool = False
    second: str = ""  # "brackets" or "below"
    tolerance: str = ""  # "even", "uneven", "limits" or "fit"
    role: str = ""  # "auxiliary" for one more size, "exact" for the lengths
    sets: str = ""  # "chain", "baseline" or "ordinate"
    block: str = "iso-7200"
    wide: float = 1.0  # how much wider the texts are than usual
    high: float = 1.0  # and how much more room the rows of sizes need
    side: float = 1.0  # and how much more those of upright lines: level texts stand beside them

    def on(self, inch):
        """This look on the sheet of a part with inch sizes or with millimetres."""
        unit = ("in" if inch else "mm") if self.unit == "own" else self.unit
        drawing = dict(self.drawing)
        if self.second:
            other = "in" if unit == "mm" else "mm"
            drawing["alternate_unit"] = {"unit": other, "decimals": MOST[other], "place": self.second}
        return dataclasses.replace(self, unit=unit, drawing=drawing)

    # --- what stands on the sheet

    def decimals(self, value):
        """The fewest decimals that say these millimetres in the unit of the sheet."""
        shown, most = value / self.scale, MOST[self.unit]
        return max(self.least, next((d for d in range(most) if abs(round(shown, d) - shown) < 1e-6), most))

    @property
    def scale(self):
        return INCH if self.unit == "in" else 1.0

    def number(self, value):
        """Millimetres as this sheet writes them."""
        if self.fraction:
            whole, rest = divmod(Fraction(round(value / INCH * 64), 64), 1)
            return " ".join(filter(None, (str(whole) if whole or not rest else "", str(rest) if rest else "")))
        text = f"{value / self.scale:.{self.decimals(value)}f}"
        return (text if self.zero or not text.startswith("0.") else text[1:]).replace(".", self.marker)

    def text(self, size):
        """About what stands at this size, for the room that it takes."""
        times = f"{size['count']}{self.times}" if size["count"] > 1 else ""
        depth = f" x {self.number(size['depth'])} DEEP" if size["depth"] else ""
        more = {"brackets": 9, "fit": 3, "even": 5, "uneven": 6}.get(self.second if self.second == "brackets" else self.tolerance, 0)
        text = f"{times}{SIGNS.get(size['kind'], '')}{self.number(size['value'])}{' ' + size['words'] if size['words'] else ''}{depth}{' ' * more}"
        return text + " " * round(len(text) * (self.wide - 1))

    def typed(self, size):
        """The text of a callout that SolidCraft does not write by itself, with {value} for its number. SolidCraft puts Ø or R before it."""
        times = f"{size['count']}{self.times}" if size["count"] > 1 else ""
        depth = f" x {self.number(size['depth'])} DEEP" if size["depth"] else ""
        return f"{times}{{value}}{' ' + size['words'] if size['words'] else ''}{depth}"

    def more(self, size):
        """What drawing.dimension.add takes at this size beside what it measures."""
        out = {} if self.fraction else {"decimals": self.decimals(size["value"])}
        value, step = size["value"] / self.scale, 0.1 if self.unit == "mm" else 0.005
        if self.tolerance == "fit" and size["kind"] == "diameter":
            hollow = size["round"].hollow
            out["tolerance"] = {"fit": "H7" if hollow else "h6"}
        if self.tolerance == "even":
            out["tolerance"] = {"plus": step, "minus": step}
        if self.tolerance == "uneven":
            out["tolerance"] = {"plus": 2 * step, "minus": step}
        if self.tolerance == "limits":
            out["tolerance"] = {"upper": round(value + step, 6), "lower": round(value - step, 6)}
        if self.role == "exact" and size["kind"] == "length":
            out["role"] = "exact"
        if size.get("extra"):
            out["role"] = "auxiliary"
        return out

    # --- what it says

    def plain(self, text):
        """A text of this sheet as the usual look would write it in mm, or None when it is not in this look. A tolerance is taken away; of two
        limits the middle stays. Only what is printed goes in: this is what a person reads."""
        text = text or ""
        if self.second == "below":
            text = re.sub(r"\n[\d.]+ (?:in|mm)\b", "", text)
        text = " ".join(text.replace("⌀", "Ø").split())
        if self.second == "brackets":
            text = re.sub(r" ?\[[^\]]*\]", "", text)
        number = r"\d+ \d+/\d+|\d+/\d+|\d*[.,]\d+|\d+"
        m = re.fullmatch(rf"\(?(?:(\d+)(?:×|X) ?)?(Ø|R)?({number})(.*?)( THRU)?(?: x ({number}) DEEP)?\)?", text)
        if not m:
            return None
        times, sign, value, rest, thru, depth = m.groups()
        value, depth = self._said(value), self._said(depth) if depth else None
        if value is None or (m[6] and depth is None):
            return None
        rest = rest.strip()
        if self.tolerance == "limits" and (low := re.fullmatch(rf"[/–-]? ?(?:Ø|R)?({number})", rest)):
            other = self._said(low[1])
            value, rest = (None, "") if other is None else ((value + other) / 2, "")
        elif self.tolerance == "fit":
            rest = re.sub(r"^[Hh]\d$", "", rest)
        elif self.tolerance in ("even", "uneven"):
            rest = re.sub(rf"^(?:± ?(?:{number})|[+-] ?(?:{number}) ?/? ?[-+−] ?(?:{number}))$", "", rest)
        if rest or value is None:
            return None
        write = lambda v: f"{v * self.scale:.5f}".rstrip("0").rstrip(".")
        return f"{times + '× ' if times else ''}{sign or ''}{write(value)}{thru or ''}{f' x {write(depth)} DEEP' if depth else ''}"

    def _said(self, text):
        """The number of a text in the unit of the sheet; None when it is not written by the rules of this look."""
        if "/" in text:
            return float(sum(map(Fraction, text.split()))) if self.fraction else None
        if {",": ".", ".": ","}[self.marker] in text or (text[0] in ".,") == self.zero and not text[0].isdigit():
            return None
        return float(text.replace(",", "."))


def _ends(style, about):
    return Look(about, sheet={"terminator": style})


X = {"times": "X "}
NO_ZERO = {"id": "no_leading_zero", "version": 1, "name": "No leading zero", "edition": "", "number": {"marker": "point", "groups": False, "leading_zero": False, "trailing_zeros": True},
           "length_decimals": 2, "angle_decimals": 2, "tolerance_decimals": 3, "repeat": "x"}
ANSI = (("ANSI B", 431.8, 279.4), ("ANSI C", 558.8, 431.8), ("ANSI D", 863.6, 558.8))

# One choice each; the rest is as usual. The groups are those of the table of #554.
LOOKS = {
    "usual": Look(),
    # rules of the numbers
    "comma": Look("ISO 129-1, decimal comma", drawing={"profile": "iso_129_1"}, marker=","),
    "asme": Look("ASME Y14.5, 4X", drawing={"profile": "asme_y14_5"}, **X),
    "count-x": Look("4X, the rest ISO", **X),
    "no-zero": Look("no zero in front: .5", drawing={"profile": NO_ZERO}, zero=False),
    "zeros": Look("two decimals always: 40.00", least=2),
    # views
    "first": Look("first angle", first=True),
    # unit
    "mm": Look("all in mm, also the inch parts", unit="mm"),
    "inch": Look("all in decimal inches, also the mm parts", unit="in"),
    "fraction": Look("inch fractions", unit="in", drawing={"length_format": "fractional_inch", "fraction_denominator": 64}, fraction=True),
    "brackets": Look("the second unit in brackets", second="brackets"),
    "below": Look("the second unit on a line below", second="below", high=1.7),
    # ends of the lines
    "closed": _ends("closed_arrow", "closed arrows"),
    "open": _ends("open_arrow", "open arrows"),
    "slash": _ends("oblique", "slashes"),
    "dot": _ends("dot", "dots"),
    "circle": _ends("open_circle", "open circles"),
    "no-ends": _ends("none", "nothing at the ends of the lines"),
    # sizes
    "chain": Look("chains of sizes", sets="chain"),
    "base-line": Look("sizes from a base line", sets="baseline"),
    "zero-edge": Look("distances from a zero", sets="ordinate"),
    # tolerances
    "plus-minus": Look("each size with ±", tolerance="even"),
    "uneven": Look("each size with + and - that differ", tolerance="uneven"),
    "limits": Look("each size as two limits", tolerance="limits"),
    "fit": Look("each diameter with a fit: H7, h6", tolerance="fit"),
    "reference": Look("one more size in brackets, for reference", role="auxiliary"),
    "exact": Look("each length in a box: exact", role="exact"),
    # look
    "font": Look("another font: DejaVu Serif", create={"font": "DejaVu Serif"}, wide=1.15),
    "large": Look("letters of 5 mm", create={"text_height": 5.0}, wide=1.45, high=1.3),
    "small": Look("letters of 2.5 mm", create={"text_height": 2.5}),
    "thin": Look("thin lines: group 0.25", create={"line_group": "0.25"}),
    "thick": Look("thick lines: group 1", create={"line_group": "1"}),
    "paper": Look("American paper: ANSI B to D", papers=ANSI),
    "german": Look("a German title block", create={"language": "de"}),
    "compact": Look("the compact title block", block="compact"),
    "no-block": Look("no title block", block=""),
    "colour": Look("each kind of line in its colour", export={"lines": "kinds"}),
    "outlines": Look("letters as outlines, no text in the PDF", export={"text": "outlines"}),
}

# What goes together on a sheet by chance: at most one of each row.
ROWS = (("comma", "asme", "count-x", "no-zero", "zeros"), ("first",), ("mm", "inch", "fraction", "brackets", "below"),
        ("closed", "open", "slash", "dot", "circle", "no-ends"), ("chain", "base-line", "zero-edge"),
        ("plus-minus", "uneven", "limits", "fit", "reference", "exact"), ("font", "large", "small"), ("thin", "thick"), ("paper",), ("german",),
        ("compact", "no-block"), ("colour",), ("outlines",))
SHARE, RARE = 0.35, {"outlines": 0.05}  # how often a row is not as usual; letters as outlines hide all the rest


def mixed(names):
    """One look with all of these choices."""
    out = {}
    for name in names:
        for field in dataclasses.fields(Look):
            value = getattr(LOOKS[name], field.name)
            if field.name != "about" and value != getattr(LOOKS["usual"], field.name):
                out[field.name] = {**out.get(field.name, {}), **value} if isinstance(value, dict) else max(value, out.get(field.name, 0)) if isinstance(value, float) else value
    return Look(about=" + ".join(LOOKS[n].about for n in names) or LOOKS["usual"].about, **out)


def by_chance(number, inch):
    """The names of the choices of the sheet with this number. Only inch sizes can be written as fractions."""
    dice = random.Random(f"mix {number}")
    some = [dice.choice(row) for row in ROWS if dice.random() < RARE.get(row[0], SHARE)]
    return ["inch" if n == "fraction" and not inch else n for n in some]
