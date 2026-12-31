"""The sheets of meeting.py (#373) without any reader: volumes against formulas of a schoolbook, the same bytes each time, and each sheet is
what it says. python3 tests/sheets/test_meeting.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from meeting import SHAPES, SHEETS, sheet  # noqa: E402
from paper import apart  # noqa: E402


def shared(r, wide, steps=2000):
    """What two rounds have in common whose axes cross at a right angle, r <= wide: slices along the narrow one, each a square cut of both."""
    each = math.pi / steps
    turns = ((i + 0.5) * each - math.pi / 2 for i in range(steps))
    return 4 * r * r * each * sum(math.cos(t) ** 2 * math.sqrt(wide * wide - (r * math.sin(t)) ** 2) for t in turns)


# By hand, from the sizes on the sheets: the block, less what is cut away.
VOLUMES = {
    # The hole is as deep as its axis is long: the slant takes on one side what it gives on the other.
    ("slant", "mm"): 70 * 40 * 35 - 30 * 20 / 2 * 40 - math.pi * 25 * 25,
    ("slant", "inch"): 3 * 1.75 * 1.5 - 1.25 * 0.875 / 2 * 1.75 - math.pi * 0.1875**2 * 1.0625,
    # Over the bottom of a V each hole goes on by 4/3 r^3 times the slope of its sides, which is 1 here.
    ("groove", "mm"): 60 * 50 * 30 - 24 * 12 / 2 * 50 - 3 * (math.pi * 9 * 18 + 4 / 3 * 27),
    ("groove", "inch"): 2.5 * 2.25 * 1.25 - 1 * 0.5 / 2 * 2.25 - 3 * (math.pi * 0.125**2 * 0.75 + 4 / 3 * 0.125**3),
    ("into", "mm"): 60 * 44 * 32 - math.pi * 36 * 44 - (math.pi * 16 * 19 - shared(4, 6) / 2),
    ("into", "inch"): 2.5 * 1.75 * 1.25 - math.pi * 0.25**2 * 1.75 - (math.pi * 0.125**2 * 0.75 - shared(0.125, 0.25) / 2),
    ("across", "mm"): 64 * 40 * 34 - math.pi * 49 * 64 - math.pi * 4.5**2 * 34 + shared(4.5, 7),
    ("across", "inch"): 2.5 * 1.75 * 1.375 - math.pi * 0.3125**2 * 2.5 - math.pi * 0.1875**2 * 1.375 + shared(0.1875, 0.3125),
    # Two equal rounds share 16/3 r^3, as Archimedes knew.
    ("alike", "mm"): 64 * 40 * 34 - math.pi * 4.5**2 * (64 + 34) + 16 / 3 * 4.5**3,
    ("alike", "inch"): 2.5 * 1.75 * 1.375 - math.pi * 0.1875**2 * (2.5 + 1.375) + 16 / 3 * 0.1875**3,
}


class Meeting(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        self.assertAlmostEqual(shared(3, 3), 16 / 3 * 27, 5)
        for (shape, unit), volume in VOLUMES.items():
            mm = 25.4**3 if unit == "inch" else 1
            self.assertLess(abs(SHAPES[shape](unit).truth()["volume_mm3"] / (volume * mm) - 1), 3e-7, (shape, unit))

    def test_each_sheet_is_made_and_nothing_stands_upon_another_view(self):
        for name in SHEETS:
            for seed in (0, 1):
                s, truth = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertEqual(len(boxes), 3, name)
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                self.assertEqual("must_ask" in truth, name.endswith(("lacks", "wrong", "slot")), name)

    def test_the_same_seed_gives_the_same_bytes_and_each_way_another_sheet(self):
        for shape in SHAPES:
            some = [sheet(f"{shape}-mm-{how}", 1)[0].pdf() for how in ("drawn", "simple", "none", "lacks", "wrong")]
            self.assertEqual(some[0], sheet(f"{shape}-mm-drawn", 1)[0].pdf(), shape)
            self.assertEqual(len(set(some)), 5, shape)


if __name__ == "__main__":
    unittest.main()
