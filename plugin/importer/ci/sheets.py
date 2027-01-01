"""Sheets of made-up parts whose volume is known by school arithmetic, for the test of the importer (#168): what the drawings of
tests/drawings do not have, a turned part, a chamfer, rounds, a hole that ends in the part. Drawn with tests/drawings/pen.py,
in mm at 1:1, third angle. Each gives its sheet, its volume and its box: wide, deep and high as its front view stands. Original code. Usage: python3 -I sheets.py <folder>"""

import importlib.util
import json
import math
import pathlib
import re
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[3]


def module(path):
    spec = importlib.util.spec_from_file_location(pathlib.Path(path).stem, ROOT / path)
    out = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(out)
    return out


pen, example = module("tests/drawings/pen.py"), module("web/example.py")
DIA, DEEP = "\u00d8", "\u21a7"
FRONT, SIDE, TOP = (150, 230), (560, 230), (150, 440)  # the lower left corners of the views, in points of the page


def rod(d, long):
    return math.pi / 4 * d**2 * long


def cone(a, b, long):
    """Between two diameters."""
    return math.pi / 12 * long * (a * a + a * b + b * b)


def sheet(title):
    s = pen.Sheet(size=11)
    s.frame([("TITLE", title), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")], notes=("MADE UP. NO REAL PART.",))
    return s


def box(s, wide, high):
    s.edge([(0, 0), (wide, 0), (wide, high), (0, high)], close=True)


def dashed(s, *lines):
    for a, b in lines:
        s.edge([a, b], width=0.35, dash="4 2")


def bar():
    """An angle bar of 80 x 40 x 20, 10 thick."""
    s = sheet("ANGLE BAR").view(*FRONT)
    s.edge([(0, 0), (80, 0), (80, 10), (10, 10), (10, 40), (0, 40)], close=True)
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((80, 0), (80, 10), -34, "10", 10)
    s.across((0, 40), (10, 40), 30, "10", 10)
    s.view(*SIDE)
    box(s, 20, 40)
    s.edge([(0, 10), (20, 10)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    return s, 20 * (80 * 10 + 30 * 10), (80, 20, 40)


def block(deep=f" {DEEP}12", hole=f"{DIA}10", drill=10):
    """A block with a step, and a hole that ends in it. `deep`: what stands behind its diameter; `drill`: how wide it is on the part."""
    s = sheet("STEPPED BLOCK").view(*FRONT)
    s.edge([(0, 0), (90, 0), (90, 30), (50, 30), (50, 18), (0, 18)], close=True)
    dashed(s, ((65, 30), (65, 18)), ((75, 30), (75, 18)), ((65, 18), (75, 18)))
    s.across((0, 0), (90, 0), -34, "90", 90)
    s.across((0, 18), (50, 18), 60, "50", 50)
    s.across((0, 0), (0, 18), 34, "18", 18)
    s.across((90, 0), (90, 30), -34, "30", 30)
    s.view(*SIDE)
    box(s, 40, 30)
    s.across((0, 0), (40, 0), -34, "40", 40)
    dashed(s, ((0, 18), (40, 18)), ((15, 30), (15, 18)), ((25, 30), (25, 18)), ((15, 18), (25, 18)))
    s.view(*TOP)
    box(s, 90, 40)
    s.edge([(50, 0), (50, 40)])
    s.hole(70, 20, 10)
    s.leader(70, 20, 5, 40, 40, f"{hole}{deep}", drill, drop=60)
    s.across((70, 40), (90, 40), 34, "20", 20)
    s.across((0, 0), (0, 20), 34, "20", 20)
    return s, 40 * (90 * 18 + 40 * 12) - rod(drill, 12), (90, 40, 30)


def tapped_block():
    """The same with a thread that says how deep it is. Its drill is the one of plugin/src/build/thread_table.rs."""
    return block(" 12 DEEP", "7/16-14 UNC", 0.368 * 25.4)


def pin():
    """Two diameters, and a chamfer at the end."""
    s = sheet("PIN").view(150, 260)
    box(s, 40, 30)
    s.edge([(40, 5), (88, 5), (90, 7), (90, 23), (88, 25), (40, 25)])
    s.edge([(88, 5), (88, 25)])
    s.line(*s.at(-4, 15), *s.at(94, 15), 0.25, "10 2 2 2")
    s.across((0, 0), (40, 0), -34, "40", 40)
    s.across((0, 0), (90, 0), -60, "90", 90)
    s.across((0, 0), (0, 30), 34, f"{DIA}30", 30, kind="diameter")
    s.across((90, 7), (90, 23), -60, f"{DIA}16", 16, kind="diameter")
    s.across((90, 5), (90, 25), -100, f"{DIA}20", 20, kind="diameter")
    s.across((88, 25), (90, 25), 34, "2", 2, narrow=True)
    s.view(560, 260)
    s.hole(15, 15, 30)
    s.hole(15, 15, 20, centre=False)
    s.hole(15, 15, 16, centre=False)
    return s, rod(30, 40) + rod(20, 48) + cone(20, 16, 2), (90, 30, 30)


def bush():
    """A bore through a turned part, and a wider one from one end."""
    s = sheet("BUSH").view(170, 250)
    box(s, 50, 40)
    dashed(s, ((0, 5), (15, 5)), ((0, 35), (15, 35)), ((15, 5), (15, 35)), ((15, 12), (50, 12)), ((15, 28), (50, 28)))
    s.line(*s.at(-4, 20), *s.at(54, 20), 0.25, "10 2 2 2")
    s.across((0, 0), (50, 0), -34, "50", 50)
    s.across((0, 40), (15, 40), 34, "15", 15)
    s.across((0, 0), (0, 40), 60, f"{DIA}40", 40, kind="diameter")
    s.across((0, 5), (0, 35), 34, f"{DIA}30", 30, kind="diameter")
    s.across((50, 12), (50, 28), -34, f"{DIA}16", 16, kind="diameter")
    s.view(470, 250)
    s.hole(20, 20, 40)
    s.hole(20, 20, 16, centre=False)
    s.arc(*s.at(20, 20), 15 * s.unit, width=0.35, dash="4 2")
    return s, rod(40, 50) - rod(30, 15) - rod(16, 35), (50, 40, 40)


def post():
    """A turned part that stands, with a head and a thin foot, and the view of its end beside it and not in line (#188). Its shank has
    no sign."""
    s = sheet("POST").view(150, 200)
    s.edge([(8, 0), (22, 0), (22, 12), (25, 12), (25, 50), (30, 50), (30, 60), (0, 60), (0, 50), (5, 50), (5, 12), (8, 12), (8, 0)])
    s.edge([(5, 50), (25, 50)])
    s.edge([(8, 12), (22, 12)])
    dashed(s, ((11, 0), (11, 60)), ((19, 0), (19, 60)))
    s.line(*s.at(15, -4), *s.at(15, 64), 0.25, "10 2 2 2")
    s.across((0, 0), (0, 60), 60, "60", 60)
    s.across((30, 50), (30, 60), -34, "10", 10)
    s.across((22, 0), (22, 12), -57, "12", 12)
    s.across((0, 60), (30, 60), 34, f"{DIA}30", 30, kind="diameter")
    s.across((5, 12), (25, 12), -94, "20", 20)
    s.across((8, 0), (22, 0), -34, f"{DIA}14", 14, kind="diameter")
    s.view(480, 230)
    s.hole(15, 15, 30)
    s.hole(15, 15, 8, centre=False)
    s.leader(15, 15, 4, 40, 60, f"{DIA}8 THRU", 8, drop=60)
    for r in (10, 7):
        s.arc(*s.at(15, 15), r * s.unit, width=0.35, dash="4 2")
    return s, rod(20, 38) + rod(30, 10) + rod(14, 12) - rod(8, 60), (30, 30, 60)


def cover():
    """A plate of 80 x 40 x 10 with a boss of 16 x 5 on its far side, and a hole beside it (#110)."""
    s = sheet("COVER").view(*FRONT)
    box(s, 80, 40)
    s.arc(*s.at(30, 18), 8 * s.unit, width=0.35, dash="4 2")
    s.leader(30, 18, 8, 40, 40, f"{DIA}16", 16)
    s.hole(60, 32, 6)
    s.leader(60, 32, 3, 40, 60, f"{DIA}6 THRU", 6, drop=60)
    s.across((60, 40), (80, 40), 34, "20", 20)
    s.across((80, 32), (80, 40), -34, "8", 8)
    s.across((0, 0), (80, 0), -34, "80", 80)
    s.across((0, 0), (0, 40), 60, "40", 40)
    s.across((0, 40), (30, 40), 34, "30", 30)
    s.across((0, 0), (0, 18), 34, "18", 18)
    s.view(*SIDE)
    box(s, 10, 40)
    s.edge([(10, 10), (15, 10), (15, 26), (10, 26)])
    dashed(s, ((0, 29), (10, 29)), ((0, 35), (10, 35)))
    s.across((0, 0), (10, 0), -34, "10", 10)
    s.across((0, 40), (15, 40), 34, "15", 15)
    return s, 80 * 40 * 10 + rod(16, 5) - rod(6, 10), (80, 15, 40)


def plate():
    s = example.draw()
    return s, example.volume(), (example.LONG, example.THICK, example.WIDE)


def with_a_wrong_number(draw):
    """The same sheet once for each number on it, which is too large there by a tenth or by one: (the number, the wrong one, PDF)."""
    plain = re.compile(r"\(([^()0-9]*)(\d+)\) Tj")
    for i, words in enumerate(draw()[0].out):
        found = plain.search(words)
        if found:
            s, right = draw()[0], int(found[2])
            wrong = right + max(1, right // 10)
            s.out[i] = words.replace(found[0], f"({found[1]}{wrong}) Tj")
            yield right, wrong, s.pdf()


def without_a_number(s):
    """A dimension line of 170 points above the plate."""
    x, y = 200, 520
    s.line(x, y, x + 170, y, 0.25)
    for u, way in ((x, 180), (x + 170, 0)):
        s.arrow(u, y, way)
        s.line(u, y - 20, u, y + 4, 0.25)


def in_the_block(old, new):
    def change(s):
        (i,) = [i for i, o in enumerate(s.out) if f"({old}) Tj" in o]
        s.out[i] = s.out[i].replace(f"({old})", f"({new})")
    return change


def alone(change):
    """On the plate without its own note: nothing else there is a point of the report."""
    def changes(s):
        (i,) = [i for i, o in enumerate(s.out) if "(EXAMPLE, DRAWN BY A SCRIPT" in o]
        del s.out[i]
        change(s)
    return changes


def rows(*more):
    """More rows of the title block, on top of it: the block begins at the lower right corner of the frame."""
    def change(s):
        x, right, low = s.width - 274, s.width - 24, 24 + 17 * 6
        top = low + 17 * len(more)
        for u in (x, x + 125):
            s.line(u, low, u, top, 0.5)
        for i, (label, said) in enumerate(more):
            y = top - 17 * i
            s.line(x, y, right, y, 0.5)
            s.text(x + 4, y - 12, label, 8)
            s.text(x + 129, y - 12, said, 8)
    return change


def lines_inside(s):
    """Two lines in the front view, thinner than its edges."""
    for y in (270, 280):
        s.line(260, y, 300, y, 0.5)


# The plate with one thing more that no size has: its change, and the code and words of the report that have to say it.
NOT_USED = [
    (lambda s: s.text(480, 300, "BREAK ALL EDGES 1 X 45\u00b0"), "notes", "BREAK ALL EDGES 1 X 45\u00b0"),
    (lambda s: s.text(40, 80, "GENERAL TOLERANCE \u00b10.1", 8), "general", "the sheet says more than one thing"),
    (in_the_block("\u00b10.2", "\u00b10.1 EXCEPT HOLES"), "general", "no value was found for it"),
    (in_the_block("\u00b10.2", "SEE NOTE 3"), "general", "no value was found for it"),
    (lambda s: s.text(480, 520, "\u00b10.05"), "tolerances", "\u00b10.05"),
    (without_a_number, "no_number", "a line of 60.0 mm has no number"),
    (lambda s: s.out.append("q BT 3 Tr /F1 10 Tf 1 0 0 1 40 100 Tm (\u00d820 THRU) Tj ET Q"), "unseen", "1 text that nobody can see"),
    (in_the_block("1:1", "1:2"), "drawing", "1:2"),
    (alone(rows(("REV", "A"), ("FINISH", "ALL CHAMFERS 1 X 45\u00b0"))), "notes", "ALL CHAMFERS 1 X 45\u00b0"),
    (alone(rows(("FINISH", "ALL CHAMFERS 1 X 45\u00b0"))), "notes", "ALL CHAMFERS 1 X 45\u00b0"),
    (alone(rows(("REV", "B"), ("FINISH", "BREAK ALL EDGES 0.5"))), "notes", "BREAK ALL EDGES 0.5"),
    (alone(lambda s: (in_the_block("\u00b10.2", "\u00b10.15")(s), s.text(480, 520, "\u00b10.1"))), "tolerances", "\"\u00b10.1\""),
    (alone(lambda s: s.text(480, 520, "SCALE 1:1, ALL CHAMFERS 1 X 45\u00b0")), "notes", "SCALE 1:1, ALL CHAMFERS 1 X 45\u00b0"),
    (alone(in_the_block("MOUNTING PLATE", "PLATE 12THK")), "notes", "PLATE 12THK"),
    (alone(in_the_block("STEEL", "STEEL T=12")), "notes", "STEEL T=12"),
    (alone(rows(("FINISH", "BREAK EDGES"))), "notes", "BREAK EDGES"),
    (alone(rows(("FINISH", "DEBURR"))), "notes", "DEBURR"),
    (alone(lambda s: s.text(480, 520, "2 X 45\u00b0")), "left", "2 X 45\u00b0"),
    (alone(lines_inside), "left", "2 lines inside of the front view"),
]


def with_nothing_more():
    """The title block has more, and all of it is read or says nothing about the shape: no point in the report."""
    s = example.draw()
    alone(rows(("REV", "A"), ("DRAWING NO", "4711-02"), ("DATE", "2026-12-24"), ("SHEET", "1 OF 1")))(s)
    return s.pdf()


def with_more():
    """(the code, the words, whether "Review first" says it too, PDF). Only the plan of a part looks at the lines in a view."""
    for change, code, words in NOT_USED:
        s = example.draw()
        change(s)
        yield code, words, "front view" not in words, s.pdf()


def overfull():
    """The plate with two doubtful sizes and more notes than anybody reads. How many notes, and the PDF."""
    s, count = example.draw(), 245
    alone(in_the_block("100", "100 OR 101"))(s)
    in_the_block("60", "60 OR 61")(s)
    for i in range(count):
        s.text(30 + 45 * (i % 11), 28 + 5 * (i // 11), f"PAINT {chr(65 + i // 26)}{chr(65 + i % 26)}X", 4)
    return count, s.pdf()


def with_another_thickness():
    """The plate is drawn 8 mm thick at 1:1, and the number is a little off: (the number, whether there is a part, whether to check it, PDF).
    A comma is as good as a point."""
    for number, is_built, is_marked in (("8.2", True, True), ("8,2", True, True), ("7.7", True, True), ("8.4", True, True), ("8,4", True, True), ("7.5", False, False), ("8.5", False, False)):
        s = example.draw()
        in_the_block("8", number)(s)
        yield number, is_built, is_marked, s.pdf()


def with_an_unclear_size():
    """A size that the part needs stands on the plate, and cannot be read for sure: (what stands there, PDF)."""
    for right, words in (("8", "8?"), ("8", "8.O"), ("100", "1OO")):
        s = example.draw()
        in_the_block(right, words)(s)
        yield words, s.pdf()


SHEETS = {f.__name__: f for f in (plate, bar, block, tapped_block, pin, bush, post, cover)}


def one_view(deep):
    """A file as the web page saves it: 100 x 60, 4 points for a mm, with a hole of 10 that is so deep, and no other view.
    The same sheet as `one_view` in plugin/tests/common/sheet.rs."""
    file = json.loads((ROOT / "format/examples/plate-with-lines.pdf2sc.json").read_text(encoding="utf-8"))
    length, note = file["dimensions"][0], file["dimensions"][9]
    corners = [[100, 100], [500, 100], [500, 340], [100, 340]]
    outline = [[*a, *b] for a, b in zip(corners, corners[1:] + corners[:1])]
    file["drawing"]["lines"] = [
        {"width": 1.4, "dash": "none", "lines": outline, "arcs": [[200, 220, 20, 0, 360]]},
        {"width": 0.5, "dash": "chain", "lines": [[174, 220, 226, 220]], "arcs": []},
    ]
    file["drawing"]["scale"] = None
    sizes = [
        ("length", 100, [[100, 380], [500, 380]]), ("length", 60, [[60, 100], [60, 340]]),
        ("diameter", 10, [[220, 220], [200, 240], [180, 220]]),
        ("length", 25, [[100, 60], [200, 60]]), ("length", 30, [[540, 100], [540, 220]]),
    ]
    all_of_them = [{**length, "kind": k, "value": v, "text": ("Ø" if k == "diameter" else "") + str(v), "points": p, "words": None} for k, v, p in sizes]
    all_of_them.append({**note, "text": f"{deep} DEEP", "belongs_to": "d3"})
    file["dimensions"] = [{**d, "id": f"d{n}", "key": f"{n:016x}"} for n, d in enumerate(all_of_them, 1)]
    return file


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, draw in SHEETS.items():
        (out / f"{name}.pdf").write_bytes(draw()[0].pdf())
