"""The sheets of edges.py (#572) without any reader: the same bytes each time, and the truth and the sizes are what a calculation by hand gives.
python3 tests/sheets/test_edges.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from edges import FORMS, part_of, sheet  # noqa: E402

INCH = 25.4
BODY = 80 * 50 * 12  # mm
# By hand: the diameters of the holes of a form that has others than 20 and 10.
HOLES = {"in-line": (20, 8), "in-line-middle": (20, 8), "same-edge": (20, 8), "edge-at-middle": (20, 8), "edge-near-middle": (20, 8), "edge-only-at-middle": (20, 8),
         "same-size": (12, 12), "small-edge": (1.5,), "small-middle": (1.5,), "tiny-edge": (0.3,), "tiny-edge-cut": (0.3,), "tiny-middle": (0.3,)}
# The four ways to give the same plate: the numbers from left to right, by hand.
WAYS = {"baseline": [18, 50], "chain": [18, 32], "tangent": [13, 40], "mixed": [13, 32], "edge-to-edge": [18, 17], "near-to-far": [18, 47], "middle-to-edge": [18, 22],
        "from-edge": [13, 17], "far-edge": [20, 57], "slot-end": [13, 34, 36], "slot-far": [10, 18, 36]}


def by_hand(name):
    if name.startswith("bore"):
        return BODY - math.pi / 4 * (30**2 * 4 + 14**2 * 8)
    if name.startswith("slot"):
        return BODY - 12 * (22 * 14 + math.pi / 4 * (14**2 + 10**2))
    corner = 0.1 * 0.1 / 2 * 12 if name == "tiny-edge-cut" else 0
    return BODY - corner - math.pi / 4 * 12 * sum(d * d for d in HOLES.get(name, (20, 10)))


def plain(name):
    """Without the unit and the picture; and how many mm of this table one unit of the sheet is, in the truth."""
    of_it = name.removeprefix("inch-").removeprefix("picture-")
    return of_it, (0.05 * INCH if name.startswith("inch-") else 1)


class Edges(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in FORMS:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_the_volume_is_the_one_by_hand(self):
        for name in FORMS:
            of_it, by = plain(name)
            self.assertAlmostEqual(sheet(name)[1]["volume_mm3"] / (by_hand(of_it) * by**3), 1, 9, name)

    def test_each_way_has_its_own_numbers(self):
        for name, numbers in WAYS.items():
            lengths = [s for s in part_of(FORMS[name]).sizes if getattr(s, "side", "") == "below" and s.view == "front"]
            self.assertEqual(sorted(round(abs(s.b[0] - s.a[0]), 6) for s in lengths), sorted(numbers), name)

    def test_what_nobody_can_know_has_to_be_asked(self):
        for name, form in FORMS.items():
            self.assertEqual("must_ask" in sheet(name)[1], form.comes != "part", name)


if __name__ == "__main__":
    unittest.main()
