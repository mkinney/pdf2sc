"""Values of our own in free fonts, written as real drawings write them (#525): one value, one test, one name.

    python3 -I slices/02-letters/tests/values_made.py OUT          writes OUT/FONT.pdf, the letters drawn as outlines or strokes

The sizes, threads, tolerances and notes are made up. The fonts are those of `tests/charts/fonts` (SIL Open Font License 1.1). A
value is written as the judge writes it: `¦` before a limit, `⏎` before the next row, `[A]` in a box, `(3)` in a ring, a sign of a
surface finish before its number. Original code, no packages.
"""

import math
import pathlib
import sys

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import drawn  # noqa: E402

FONTS = (drawn.ROUND, drawn.NARROW, drawn.EVEN, drawn.WIDE, drawn.BOOK, drawn.TYPED)
# WAY: its values. Each stands in two fonts, and the next one in the next two.
WAYS = {
    "whole number": ["7", "18", "46", "105", "230", "1250"],
    "with a point": ["0.8", "3.5", "12.25", "41.6", "107.5", "0.05"],
    "diameter": ["Ø4", "Ø9.5", "Ø16", "Ø32.4", "Ø120", "Ø0.6"],
    "radius": ["R2", "R0.5", "R12.5", "SR9", "R60", "R8"],
    "chamfer": ["C1", "C0.5", "C2", "1x45°", "2.5x45°", "C1.5"],
    "angle": ["30°", "45°", "7.5°", "120°", "60°", "15°"],
    "thread": ["M6", "M10x1", "M8-6H", "M12x1.25", "M3", "M20-6g"],
    "count": ["4-Ø5.5", "2xØ7", "6-M4", "8xR3", "3xM5", "2-C1"],
    "depth": ["Ø6 ↧ 14", "M5 ↧ 10", "Ø3.3 ↧ 8.5", "M8-6H ↧ 16", "Ø12 ↧ 2", "4-M4 ↧ 9"],
    "hole note of two rows": ["4xØ6.6 ⏎ ⌴ Ø11 ↧ 6.5", "Ø5.5 ⏎ ⌴ Ø10 ↧ 5", "2xØ9 ⏎ ⌴ Ø15 ↧ 8.6", "Ø4.2 ↧ 13 ⏎ M5-6H ↧ 10", "3xØ3.4 ⏎ ⌴ Ø6.5 ↧ 3.5",
                              "Ø7 ⏎ ⌴ Ø11 ↧ 7"],
    "plus and minus": ["24±0.1", "Ø18±0.05", "6.5±0.2", "90±0.3", "45°±1°", "140±0.5"],
    "two limits": ["Ø14 ¦ +0.03 ¦ 0", "36 ¦ +0.1 ¦ -0.2", "Ø22 ¦ -0.02 ¦ -0.04", "8 ¦ +0.05 ¦ -0.05", "Ø30 ¦ 0 ¦ -0.03", "12.5 ¦ +0.2 ¦ 0", "104 ¦ 0 ¦ 0"],
    "a lower limit of 0 beside the size": ["4 ¦ 0", "2xØ4 ¦ 0", "Ø16 ¦ 0", "25 ¦ 0", "Ø7.5 ¦ 0", "60 ¦ 0"],
    "fit": ["Ø20H7", "Ø12g6", "Ø35k6", "10P9", "Ø8H8", "Ø50h7"],
    "finish, machined": ["√1.6", "√3.2", "√0.8", "√6.3", "√12.5", "√0.4"],
    "finish, not machined": ["∀1.6", "∀25", "∀12.5", "∀50", "∀6.3", "∀3.2"],
    "finish, any way": ["✓3.2", "✓6.3", "✓1.6", "✓12.5", "✓0.8", "✓25"],
    "frame of a tolerance": ["[⟂][0.02][A]", "[⏥][0.05]", "[∥][0.1][B]", "[◎][Ø0.03][A]", "[⌖][Ø0.2][A][B]", "[⟂][0.05][C]"],
    "datum letter in its box": ["[A]", "[B]", "[C]", "[D]", "[E]", "[F]"],
    "basic size in its box": ["[40]", "[12.5]", "[Ø60]", "[75]", "[30°]", "[8]"],
    "number in a ring": ["(3)", "(1)", "(5)", "(8)", "(2)", "(A)"],
    "weld": ["◺4", "◺5", "◺3", "◺6", "◺8", "◺10"],
    "note in Chinese": ["Ø6 完全贯穿", "M4-6H 完全贯穿", "4-Ø5 贯穿", "其余 √", "2-M3 贯穿", "3-Ø4 完全贯穿"],
    "two letters of a section": ["A-A", "B-B", "C-C", "D-D", "E-E", "F-F"],
    "a wide gap behind the point": ["1․6", "7․5", "32․5", "±1․2", "R1․5", "Ø5․50"]}
WIDE_POINT = "․"  # a point with a wide gap behind it, as in a font whose signs are all half an em wide


def round_(x, y, r, n=24):
    return [(x + r * math.cos(2 * math.pi * k / n), y + r * math.sin(2 * math.pi * k / n)) for k in range(n + 1)]


# Signs as strokes, in parts of a capital: across, up. Those of `drawn.py` and the ones of the frames (ISO 1101) and finishes (ISO 1302).
STROKES = drawn.STROKES | {
    "∀": [[(0, 1.2), (0.7, 0), (2.1, 2.42)], round_(0.7, 0.86, 0.42)],
    "✓": [[(0, 1.2), (0.7, 0), (2.1, 2.42)]],
    "⟂": [[(0, 0), (1, 0)], [(0.5, 0), (0.5, 1)]],
    "∥": [[(0, 0), (0.45, 1)], [(0.35, 0), (0.8, 1)]],
    "⏥": [[(0, 0.1), (0.85, 0.1), (1.15, 0.9), (0.3, 0.9), (0, 0.1)]],
    "◎": [round_(0.5, 0.5, 0.5), round_(0.5, 0.5, 0.25)],
    "⌖": [round_(0.5, 0.5, 0.36), [(-0.02, 0.5), (1.02, 0.5)], [(0.5, -0.02), (0.5, 1.02)]],
    "◺": [[(0, 0), (0, 0.9), (0.9, 0), (0, 0)], [(-0.9, 0), (2.3, 0)]]}
FINISH = {"√": "finish", "∀": "finish-raw", "✓": "finish-any"}
SMALL = 0.7  # a limit, in heights of its size


def capital(font, size):
    return max(v for line in drawn.face(font).outline("H") for _, v in line) * size


class Ink:
    """The commands of a page, and for each value its parts as the cutter should find them: (kind, around, signs)."""

    def __init__(self, font):
        self.font, self.body = font, [f"{drawn.PEN} w"]

    def lines(self, lines, x, y, by):
        for line in lines:
            self.body.append(" ".join(f"{x + by * u:.3f} {y + by * v:.3f} {'l' if i else 'm'}" for i, (u, v) in enumerate(line)) + " S")

    def words(self, text, size, x, y):
        """Writes a row and gives its right end."""
        cap = capital(self.font, size)
        for c in text:
            if c == " ":
                x += 0.3 * size
            elif c == WIDE_POINT:
                self.body += drawn.row(self.font, size, x, y, ".")
                x += self.wide(c, size)
            elif c in STROKES:
                self.lines(STROKES[c], x, y, cap)
                x += cap * max(u for line in STROKES[c] for u, _ in line) + 0.15 * size
            else:
                self.body += drawn.row(self.font, size, x, y, c)
                x += self.wide(c, size)
        return x

    def wide(self, text, size):
        cap = capital(self.font, size)
        signs = {c: cap * max(u for line in STROKES[c] for u, _ in line) + 0.15 * size for c in text if c in STROKES}
        signs[WIDE_POINT] = drawn.outline(self.font, ".")[1] * size + 0.55 * cap
        return sum(0.3 * size if c == " " else signs[c] if c in signs else drawn.outline(self.font, c)[1] * size for c in text)

    def value(self, text, size, x, y):
        """Draws one value with its foot at `y`, and gives the parts that it has."""
        cap = capital(self.font, size)
        if text[0] in FINISH:
            number = text[1:]
            if number:
                self.words(number, SMALL * size, x + 1.3 * cap - self.wide(number, SMALL * size), y + 1.4 * cap)
            self.lines(STROKES[text[0]], x, y, cap)
            return [("main", "", number)] * bool(number) + [("sign", "", FINISH[text[0]])]
        if text[0] == "◺":
            self.lines(STROKES["◺"], x + 1.5 * cap, y, cap)
            self.words(text[1:], size, x + 0.2 * cap, y + 0.25 * cap)
            return [("main", "", text[1:]), ("sign", "", "fillet")]
        if text[0] == "[":
            cells, left, foot, top = text[1:-1].split("]["), x, y - 0.5 * cap, y + 1.5 * cap
            for cell in cells:
                right = left + self.wide(cell, size) + 0.9 * cap
                self.words(cell, size, left + 0.45 * cap, y)
                self.lines([[(left, foot), (right, foot), (right, top), (left, top), (left, foot)]], 0, 0, 1)
                left = right
            return [("main", "[]", cell) for cell in cells]
        if text[0] == "(":
            wide = self.wide(text[1:-1], size)
            self.lines([round_(x + wide / 2, y + cap / 2, max(1.1 * cap, 0.8 * wide), 48)], 0, 0, 1)
            self.words(text[1:-1], size, x, y)
            return [("main", "()", text[1:-1])]
        if " ¦ " in text:
            own, *limits = text.split(" ¦ ")
            right = self.words(own, size, x, y) + 0.35 * cap
            # One limit alone stands low, behind its size: the trap `4 0`.
            for limit, up in zip(limits, (0.72, -0.18) if len(limits) == 2 else (-0.1,)):
                self.words(limit, SMALL * size, right, y + up * cap)
            return [("main", "", own)] + [("small", "", limit) for limit in limits]
        if text.endswith(" √"):  # for all other surfaces: the sign stands behind the words
            right = self.words(text[:-2], size, x, y)
            self.lines(STROKES["√"], right + 0.35 * cap, y, cap)
            return [("main", "", text[:-2]), ("sign", "", "finish")]
        rows = text.split(" ⏎ ")
        for n, row in enumerate(rows):
            self.words(row, size, x, y - 1.55 * cap * n)
        return [("main", "", row.replace(WIDE_POINT, ".")) for row in rows]


def cases():
    """[(name, way, font, value)]"""
    out = []
    for w, (way, values) in enumerate(WAYS.items()):
        for n, value in enumerate(values):
            out += [(f"{way}: {value} in {font}", way, font, value) for font in (FONTS[(w + n) % 6], FONTS[(w + n + 3) % 6])]
    return out


PLACES = 3  # across
CELL = (185, 44)  # points


def place(n):
    """The left end of the foot of the n-th value of a page, from the bottom left corner."""
    return 30 + CELL[0] * (n % PLACES), drawn.HEIGHT - 50 - CELL[1] * (n // PLACES)


def write(out, size=10):
    """Writes a page for each font. Gives for each its path and [(name, way, value, parts)], in the order of `place`."""
    out.mkdir(parents=True, exist_ok=True)
    pages = []
    for font in FONTS:
        ink, own = Ink(font), []
        for name, way, _, value in (c for c in cases() if c[2] == font):
            own.append((name, way, value, ink.value(value, size, *place(len(own)))))
        path = out / f"{font}.pdf"
        path.write_bytes(drawn.page("\n".join(ink.body)))
        pages.append((path, own))
    return pages


if __name__ == "__main__":
    for path_, own_ in write(pathlib.Path(sys.argv[1])):
        print(path_, len(own_))
