"""Draws sheets whose letters are outlines or strokes, as a drawing program writes them that names no letter: one sheet for each of the
ten signs and words that real sheets use and that were missing most when they were counted (#493), and one for ± (#519).

    python3 -I slices/02-letters/tests/drawn.py OUT          writes OUT/SHEET.pdf

The letters are outlines of the open fonts in `tests/charts/fonts` (SIL Open Font License 1.1, each with its licence beside it). Those
fonts have no Chinese characters, so the few that are needed are drawn here from their strokes, as the signs √ and ⌴ are. Nothing is
taken from a drawing of somebody. Original code, no packages.
"""

import functools
import importlib.util
import math
import pathlib
import sys

CHARTS = pathlib.Path(__file__).resolve().parents[3] / "tests" / "charts"
WIDTH, HEIGHT, LEFT, STEP = 595, 842, 60, 30  # points
PEN = 0.35  # points: the pen of a sign of strokes
# Signs as strokes, in parts of a capital: across, up.
STROKES = {
    "√": [[(0, 1.2), (0.7, 0), (2.1, 2.42)], [(0, 1.2), (1.39, 1.2)]],
    "⌴": [[(0, 0.93), (0, 0), (1.86, 0), (1.86, 0.93)]],
    "↧": [[(0, 1), (1.1, 1)], [(0.55, 1), (0.55, 0)], [(0.15, 0.6), (0.55, 0), (0.95, 0.6)]]}
# Chinese characters as strokes in a square of ten by ten: across, up. How they are built is common knowledge, the places are ours.
CHINESE = {
    "完": [[(5, 10), (5, 8.7)], [(1, 7.2), (1, 8.7), (9, 8.7), (9, 7.2)], [(3, 6.3), (7, 6.3)], [(1, 4.3), (9, 4.3)],
           [(3.8, 4.3), (3.3, 1.8), (1, 0.2)], [(6.2, 4.3), (6.2, 0.5), (9, 0.5), (9.2, 1.8)]],
    "全": [[(0.5, 5.8), (5, 10), (9.5, 5.8)], [(2.5, 5.5), (7.5, 5.5)], [(3, 3), (7, 3)], [(1, 0.3), (9, 0.3)], [(5, 5.5), (5, 0.3)]],
    "贯": [[(2.4, 9.7), (8, 9.7), (7.6, 6), (1.8, 6), (2.4, 9.7)], [(0.5, 7.9), (9.5, 7.9)], [(5.2, 9.7), (4.8, 6)],
           [(2.5, 1.8), (2.5, 4.9), (7.5, 4.9), (7.5, 1.8)], [(5, 4), (5, 2.6), (3.8, 1.2), (1, 0)], [(5.8, 1.6), (8.8, 0)]],
    "穿": [[(5, 10), (5, 8.7)], [(1, 7.4), (1, 8.7), (9, 8.7), (9, 7.4)], [(3.8, 8), (1.8, 6.3)], [(6.2, 8), (8.2, 6.3)], [(2, 5.6), (8, 5.6)],
           [(3, 5.6), (2.5, 3.4), (9, 3.4)], [(6.3, 5.6), (6.3, 0.3), (5, 0.8)], [(6, 3.4), (1, 0.5)]],
    "其": [[(0.8, 8.2), (9.2, 8.2)], [(3, 9.8), (3, 2.6)], [(7, 9.8), (7, 2.6)], [(3, 6.4), (7, 6.4)], [(3, 4.6), (7, 4.6)],
           [(0.5, 2.6), (9.5, 2.6)], [(3.4, 1.8), (1.5, 0)], [(6.6, 1.8), (8.5, 0)]],
    "余": [[(0.5, 6), (5, 10), (9.5, 6)], [(3, 6.5), (7, 6.5)], [(1.2, 4.3), (8.8, 4.3)], [(5, 6.5), (5, 0.2), (3.9, 0.7)],
           [(3.2, 3), (1.6, 1)], [(6.8, 3), (8.5, 1)]],
    "孔": [[(0.8, 9.2), (4.4, 9.2), (2.8, 7.2), (2.8, 0.3), (1.7, 0.7)], [(0.4, 4.2), (5, 5.2)], [(6.2, 9.7), (6.2, 0.5), (9, 0.5), (9.4, 2)]],
    "面": [[(0.5, 9.4), (9.5, 9.4)], [(5, 9.4), (4.4, 7.4)], [(1.2, 7.4), (1.2, 0.2), (8.8, 0.2), (8.8, 7.4), (1.2, 7.4)], [(3.7, 7.4), (3.7, 0.2)],
           [(6.3, 7.4), (6.3, 0.2)], [(3.7, 5), (6.3, 5)], [(3.7, 2.7), (6.3, 2.7)]]}
# SHEET: (the signs that it is about, [(font, size in points, the words)]). A row of a sheet is a row of this list, from the top down.
ROUND, NARROW, EVEN, WIDE, BOOK, TYPED = "RoutedGothic", "PathwayGothicOne", "Arimo", "Questrial", "OldStandard", "CourierPrime"
SHEETS = {
    "chinese": ("孔面", [(EVEN, 10, "3-M6 孔"), (BOOK, 10, "Ø8 孔"), (WIDE, 10, "孔 Ø8"), (EVEN, 14, "面 A"), (BOOK, 10, "面 √")]),
    "finish": ("√", [(EVEN, 10, "面 √"), (BOOK, 10, "其余 √"), (WIDE, 10, "其余 √")]),
    "point": (".", [(ROUND, 10, "0.8"), (ROUND, 10, "±0.3"), (ROUND, 14, "Ø20.0"), (NARROW, 10, "0.8"), (NARROW, 10, "Ø20.0"), (EVEN, 10, "0.8")]),
    "through-all": ("完全贯穿", [(EVEN, 10, "M5-6H 完全贯穿"), (BOOK, 10, "Ø8 完全贯穿"), (WIDE, 10, "4-Ø5.5 完全贯穿")]),
    "counterbore": ("⌴", [(EVEN, 10, "⌴Ø11↧5.5"), (BOOK, 10, "⌴Ø9↧8"), (WIDE, 10, "⌴Ø8↧5"), (EVEN, 10, "2-Ø6.6 ⌴Ø12")]),
    "other-surfaces": ("其余", [(EVEN, 10, "其余 √"), (BOOK, 10, "其余"), (WIDE, 10, "其余 √")]),
    "zero": ("0", [(ROUND, 10, "100"), (ROUND, 10, "250"), (NARROW, 10, "100"), (TYPED, 10, "100"), (EVEN, 10, "200")]),
    "through": ("贯穿", [(EVEN, 10, "Ø8 贯穿"), (BOOK, 10, "4-Ø5.5 贯穿"), (WIDE, 10, "M5-6H 贯穿")]),
    "dash": ("-", [(ROUND, 10, "0-30"), (ROUND, 10, ">30-120"), (NARROW, 10, "0-30"), (EVEN, 10, "M5-6H 完全贯穿"), (EVEN, 10, "0-30")]),
    "plus-minus": ("±", [(ROUND, 10, "±0.3"), (ROUND, 14, "25 ±0.05"), (NARROW, 10, "±0.1"), (EVEN, 10, "±0.3"), (BOOK, 10, "8 ±0.2")]),
    "colon": (":", [(EVEN, 10, "其余:"), (BOOK, 10, "面:"), (TYPED, 10, "A:B"), (EVEN, 10, "A:B")])}


@functools.cache
def face(name):
    spec = importlib.util.spec_from_file_location("typeface", CHARTS / "typeface.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module.Typeface((CHARTS / "fonts" / f"{name}.ttf").read_bytes())


def bar(a, b, half=0.032):
    """A stroke as a filled bar, in parts of an em: its four corners, always the same way round."""
    (x, y), (u, v) = a, b
    long = math.hypot(u - x, v - y)
    dx, dy = half * (u - x) / long, half * (v - y) / long
    return (x - dx - dy, y - dy + dx), (u + dx - dy, v + dy + dx), (u + dx + dy, v + dy - dx), (x - dx + dy, y - dy - dx)


def outline(name, c):
    """(closed lines, how wide), in parts of an em."""
    if c in CHINESE:
        parts = [[(0.06 + 0.088 * x, -0.06 + 0.088 * y) for x, y in line] for line in CHINESE[c]]
        return [bar(a, b) for line in parts for a, b in zip(line, line[1:])], 1.0
    own = face(name)
    return own.outline(c), own.wide(own.chars[ord(c)]) / own.em


def row(name, size, x, y, words):
    """The commands for one row, each letter with its own matrix, as such programs write it."""
    cap = max(v for line in face(name).outline("H") for _, v in line) * size
    for c in words:
        if c == " ":
            x += 0.3 * size
        elif c in STROKES:
            for line in STROKES[c]:
                yield " ".join(f"{x + cap * u:.3f} {y + cap * v:.3f} {'l' if i else 'm'}" for i, (u, v) in enumerate(line)) + " S"
            x += cap * max(u for line in STROKES[c] for u, _ in line) + 0.15 * size
        else:
            lines, wide = outline(name, c)
            path = " ".join(" ".join(f"{u:.4f} {v:.4f} {'l' if i else 'm'}" for i, (u, v) in enumerate(line)) + " h" for line in lines)
            yield f"q {size} 0 0 {size} {x:.3f} {y:.3f} cm {path} f Q"
            x += wide * size


def height(n):
    """Where the foot of the n-th row stands, from the top."""
    return 60 + STEP * n


def pdf(rows, upright=()):
    """One page with these rows, and those of `upright` read from the right of the sheet, one beside the other. ISO 32000-1, 7.5 and 8.5."""
    body = [f"{PEN} w"]
    for n, (name, size, words) in enumerate(rows):
        body += row(name, size, LEFT, HEIGHT - height(n), words)
    for n, (name, size, words) in enumerate(upright):
        body += [f"q 0 1 -1 0 {WIDTH / 2 + STEP * n} 100 cm", *row(name, size, 0, 0, words), "Q"]
    return page("\n".join(body))


def page(body):
    """One page with these commands."""
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
               f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {WIDTH} {HEIGHT}] /Resources << >> /Contents 4 0 R >>",
               f"<< /Length {len(body)} >>\nstream\n{body}\nendstream"]
    data, places = b"%PDF-1.4\n", []
    for i, o in enumerate(objects, 1):
        places.append(len(data))
        data += f"{i} 0 obj\n{o}\nendobj\n".encode("ascii")
    table = "".join(f"{p:010d} 00000 n \n" for p in places)
    return data + f"xref\n0 5\n0000000000 65535 f \n{table}trailer\n<< /Size 5 /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()


def write(out):
    """Writes each sheet of SHEETS; their paths, in that order."""
    out.mkdir(parents=True, exist_ok=True)
    for name, (_, rows) in SHEETS.items():
        (out / f"{name}.pdf").write_bytes(pdf(rows))
    return [out / f"{name}.pdf" for name in SHEETS]


if __name__ == "__main__":
    for path in write(pathlib.Path(sys.argv[1])):
        print(path)
