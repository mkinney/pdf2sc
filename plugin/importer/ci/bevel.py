"""For test_import.py and web/tests/make.mjs (#148): a flat plate with one view, whose thickness the person types. Its bevel has both
lengths and its angle, and a word stands on it as outlines, as thick as the edges. The angle and the word stop no part, both are
named. An angle that does not fit its own lines is no size, and the report says so. By itself it writes the sheets:
python3 -I bevel.py <folder>. Original code."""

import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from sheets import DIA, FRONT, rod, sheet  # noqa: E402

WIDE, HIGH, THICK = 100, 60, 3
CUT = (20, 15)
DEGREES = 36.87  # atan(15 / 20)
# Block letters in a field of 6 x 9: each closed line of them.
LETTERS = {
    "P": [[(0, 0), (2, 0), (2, 3), (6, 3), (6, 9), (0, 9)], [(2, 5), (4, 5), (4, 7), (2, 7)]],
    "L": [[(0, 0), (6, 0), (6, 2), (2, 2), (2, 9), (0, 9)]],
    "A": [[(0, 0), (2, 0), (2, 3), (4, 3), (4, 0), (6, 0), (6, 9), (0, 9)], [(2, 5), (4, 5), (4, 7), (2, 7)]],
    "T": [[(2, 0), (4, 0), (4, 7), (6, 7), (6, 9), (0, 9), (0, 7), (2, 7)]],
    "E": [[(0, 0), (6, 0), (6, 2), (2, 2), (2, 4), (5, 4), (5, 5), (2, 5), (2, 7), (6, 7), (6, 9), (0, 9)]],
}
LINES = sum(len(ring) for c in "PLATE" for ring in LETTERS[c])


def bevel(word=True, degrees=DEGREES):
    s = sheet("BEVEL PLATE").view(*FRONT)
    wide, high = CUT
    s.edge([(0, 0), (WIDE, 0), (WIDE, HIGH - high), (WIDE - wide, HIGH), (0, HIGH)], close=True)
    s.hole(20, 20, 10)
    s.leader(20, 20, 5, 120, -30, f"{DIA}10 THRU", 10, drop=150, told="THRU")
    s.across((0, 0), (WIDE, 0), -60, "100", WIDE)
    s.across((0, 0), (20, 0), -34, "20", 20)
    s.across((0, 0), (0, HIGH), 60, "60", HIGH)
    s.across((0, 0), (0, 20), 34, "20", 20)
    s.across((WIDE - wide, HIGH), (WIDE, HIGH), 60, "20", wide)
    s.across((WIDE, HIGH), (WIDE, HIGH - high), 80, "15", high)
    s.corner(WIDE - wide, HIGH, -DEGREES, 0, 40, f"{degrees:g}\u00b0", degrees)
    for i, c in enumerate("PLATE" if word else ""):
        for ring in LETTERS[c]:
            s.edge([(40 + 7.5 * i + 0.8 * x, 25 + 0.8 * y) for x, y in ring], close=True)
    return s


SHEETS = {"bevel": lambda: bevel(), "bevel-bare": lambda: bevel(word=False), "bevel-other-angle": lambda: bevel(word=False, degrees=45)}
VOLUME = (WIDE * HIGH - CUT[0] * CUT[1] / 2) * THICK - rod(10, THICK)


def has_its_bevel(host, scratch, measure):
    for name, draw in SHEETS.items():
        path = scratch / f"{name}.pdf"
        path.write_bytes(draw().pdf())
        reply, (measured,) = host.open(path, measure)
        said = reply["loss_report"]["summary"]
        assert not measured["bodies"] and "type its thickness." in said, (name, said)
        reply, (measured,) = host.open(path, measure, how_thick=THICK)
        rows = [i["title"] for i in reply["loss_report"]["items"]]
        (body,) = measured["bodies"]
        its = sorted(b - a for a, b in zip(body["bbox"]["min"], body["bbox"]["max"]))
        assert math.isclose(body["volume_mm3"], VOLUME, rel_tol=1e-6), (name, body["volume_mm3"], VOLUME)
        assert all(math.isclose(a, b, rel_tol=1e-6) for a, b in zip(its, (THICK, HIGH, WIDE))), (name, its)
        angle = 'The size "45\u00b0": it does not fit its lines. Compare it' if name == "bevel-other-angle" else "The angle 36.87 deg is not used: the lengths say the same"
        assert angle in rows, rows
        word = f"Compare {LINES} lines inside of the front view: are they edges?"
        assert (word in rows) == (name == "bevel"), rows
    print(f"the bevel with its angle, {THICK} mm typed: {VOLUME:.3f} mm3 by school arithmetic, with a word as outlines and without", flush=True)


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, draw in SHEETS.items():
        (out / f"{name}.pdf").write_bytes(draw().pdf())
