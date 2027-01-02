"""For test_import.py (#581): holes that end in a block side by side, one row or two in one view, or beside a slot with a flat floor. Their
floors lie on one line, and between two of them is the part, as narrow as the gap between two dashes. Each dash is a line of its own in the
file, drawn as in in_strokes.py. Original code. By itself it writes them: python3 -I beside_strokes.py <folder>."""

import math
import pathlib
import random
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from in_strokes import GAP, Blind  # noqa: E402
from sheets import DIA, box, rod  # noqa: E402

ONE_GAP = GAP * 25.4 / 72


def row(many, wide, step, y=20):
    """The places of so many holes alike, from middle to middle so far apart: x, y, diameter."""
    return [(round(30 + (i - (many - 1) / 2) * step, 3), y, wide) for i in range(many)]


def hidden_once(s, lines):
    """Two rows one behind the other have the same hidden lines: a program draws them once."""
    for a, b in dict.fromkeys(lines):
        s.hidden(a, b)


def block(holes, deep, in_words, own, starts, slot=None):
    """60 x 40 x 20 with these holes from above, all as deep. `slot`: where its middle is, how wide and how long it is, as deep as they."""
    s = Blind(size=11)
    s.own, s.starts = own, starts
    s.frame([("TITLE", "BLOCK"), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1"), ("PROJECTION", "THIRD ANGLE")])
    s.view(150, 150)
    box(s, 60, 20)
    low = 20 - deep
    spans = [(x - d / 2, x + d / 2) for x, _, d in holes] + ([(slot[0] - slot[2] / 2, slot[0] + slot[2] / 2)] if slot else [])
    hidden_once(s, [line for a, b in spans for line in (((a, 20), (a, low)), ((b, 20), (b, low)), ((a, low), (b, low)))])
    s.across((0, 0), (60, 0), -34, "60", 60)
    s.across((60, 0), (60, 20), -34, "20", 20)
    s.view(150, 300)
    box(s, 60, 40)
    for hole in holes:
        s.hole(*hole)
    x, y, d = holes[-1]
    many = f"{len(holes)}X " if len(holes) > 1 else ""
    s.leader(x, y, d / 2, 40, 40, f"{many}{DIA}{d:g}" + (f" {deep} DEEP" if in_words else ""), d, drop=90)
    volume = 60 * 40 * 20 - sum(rod(d, deep) for _, _, d in holes)
    if slot:
        at, wide, long = slot
        h, r = (long - wide) / 2, wide / 2
        for v in (-r, r):
            s.edge([(at - h, 20 + v), (at + h, 20 + v)])
        s.arc(*s.at(at + h, 20), r * s.unit, -90, 90)
        s.arc(*s.at(at - h, 20), r * s.unit, 90, 270)
        s.leader(at - h, 20, r, 200, -40, f"{wide:g} X {long:g} SLOT {deep} DEEP", wide, drop=60)
        volume -= (wide * (long - wide) + math.pi * wide**2 / 4) * deep
    for i, x in enumerate(sorted({x for x, _, _ in holes} | ({slot[0]} if slot else set()))):
        s.across((0, 40), (x, 40), 24 + 16 * i, f"{x:g}", x)
    for i, y in enumerate(sorted({y for _, y, _ in holes})):
        s.across((60, 0), (60, y), -34 - 18 * i, f"{y:g}", y)
    s.across((0, 0), (0, 40), 40, "40", 40)
    return s, volume


def sheets():
    """Name, holes, depth, whether words say it, slot. The floors: 2 mm are one stroke, 5 mm two."""
    for many, wide, step in ((2, 5, 6.2), (3, 2, 3), (3, 2, 4), (4, 2, 4), (3, 2, 2 + ONE_GAP), (4, 5, 5 + ONE_GAP)):
        for deep, in_words in ((16, True), (19, False)):
            yield f"{many}-{wide}-{step:.1f}-{deep}", row(many, wide, step), deep, in_words, None
    for wide, step in ((2, 4), (5, 6.2)):
        yield f"two-rows-{wide}-{step}", row(3, wide, step, 12) + row(3, wide, step, 28), 16, True, None
        yield f"slot-{wide}", [(40, 20, wide)], 16, True, (40 - wide / 2 - ONE_GAP - 6, 4, 12)


def no_floor_goes_on(host, scratch, measure, sizes, own, anywhere):
    """Each sheet gives the right part, a question, or a size to check. In a pen of their own and with fitted strokes the holes are
    built, as they were before their walls were seen. A sheet with a slot gave no part before either."""
    count = 0
    for name, holes, deep, in_words, slot in sheets():
        name = f"beside-{name}-{own}-{anywhere}"
        s, volume = block(holes, deep, in_words, own, random.Random(name) if anywhere else None, slot)
        path = scratch / f"{name}.pdf"
        path.write_bytes(s.pdf())
        reply, (measured, listed) = host.open(path, measure, sizes)
        is_right = [math.isclose(b["volume_mm3"], volume, rel_tol=1e-6) for b in measured["bodies"]] == [True]
        marked = [p["name"] for p in listed["parameters"] if p["comment"].startswith("?? check this: ")]
        rows = [i["title"] for i in reply["loss_report"]["items"]]
        assert is_right or marked or not measured["bodies"], (name, "another part, and nothing says so", rows)
        assert is_right or slot or not own or anywhere, (name, rows)
        count += is_right
    how = f"{', in a pen of their own' if own else ''}{', begun anywhere' if anywhere else ''}"
    print(f"holes side by side in strokes{how}: {count} of {len(list(sheets()))} right, and no other part without a mark", flush=True)


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(exist_ok=True)
    for name, holes, deep, in_words, slot in sheets():
        for own in (False, True):
            for anywhere in (False, True):
                starts = random.Random(f"beside-{name}-{own}-{anywhere}") if anywhere else None
                (out / f"{name}-{own}-{anywhere}.pdf").write_bytes(block(holes, deep, in_words, own, starts, slot)[0].pdf())
