"""The sheets of leftout.py (#374) without any reader: volumes by hand, and which hidden lines each sheet has.
python3 tests/sheets/test_leftout.py. Original code."""

import math
import pathlib
import sys
import unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import leftout  # noqa: E402
from leftout import SHAPES, SHEETS, sheet  # noqa: E402
from paper import apart  # noqa: E402

ROD = math.pi / 4
# By hand, from the sizes on the sheets.
VOLUMES = {
    ("shaft", "mm"): ROD * (30**2 * 22 + 48**2 * 12 + 38**2 * 36 - 14**2 * 27),
    ("shaft", "inch"): ROD * (1.25**2 * 0.875 + 1.875**2 * 0.375 + 1.5**2 * 1.5 - 0.5**2 * 1.125),
    ("plate", "mm"): 64 * 24 * 44 - ROD * 6.8**2 * 16,
    ("plate", "inch"): 2.5 * 1 * 1.75 - ROD * 0.257**2 * 0.625,
}


class Leftout(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        for (shape, unit), volume in VOLUMES.items():
            mm = 25.4**3 if unit == "inch" else 1
            for angle in ("third", "first"):
                self.assertAlmostEqual(SHAPES[shape](unit, angle).truth()["volume_mm3"] / (volume * mm), 1, 9, (shape, unit))

    def test_each_sheet_is_made_and_nothing_stands_upon_another_view(self):
        for name in SHEETS:
            for seed in (0, 1):
                s, truth = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                self.assertEqual("must_ask" in truth, name.endswith("line"), name)

    def test_a_sheet_leaves_out_what_its_name_says(self):
        """So many views have hidden lines, and so many hidden lines and rounds are in all of them."""
        right = {"shaft": {"all": (2, 5), "view": (1, 3), "line": (2, 4)}, "plate": {"all": (2, 6), "view": (1, 3), "none": (0, 0), "line": (2, 5)}}
        for name, (shape, _, how) in SHEETS.items():
            for seed in (0, 1):
                views = {}
                draw = leftout.Bare.draw
                with mock.patch.object(leftout.Bare, "draw", lambda v: (views.update({v.name: sum(not one[2] for one in (*v.lines, *v.rounds))}), draw(v))):
                    sheet(name, seed)
                self.assertEqual((sum(n > 0 for n in views.values()), sum(views.values())), right[shape][how], (name, seed))


if __name__ == "__main__":
    unittest.main()
