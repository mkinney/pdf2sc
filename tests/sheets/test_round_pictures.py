"""The sheets of round_pictures.py (#637) without any reader: volumes by hand, and what stands beside the views.
python3 tests/sheets/test_round_pictures.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from paper import apart  # noqa: E402
from round_pictures import EVERY, EYES, LINES, SHAPES, SHEETS, bent, sheet  # noqa: E402

ROD = math.pi / 4
# By hand, from the sizes on the sheets.
VOLUMES = {
    "disc": ROD * (62**2 - 18**2 - 4 * 7**2) * 9,
    "cap": ROD * (38**2 * 24 - 26**2 * 17),
    "shaft": ROD * (15**2 * 16 + 40**2 * 9 + 24**2 * 33),
    "bushing": ROD * (46**2 * 7 + 30**2 * 29 - 20**2 * 36),
}


class RoundPictures(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        for shape, volume in VOLUMES.items():
            for angle in ("third", "first"):
                self.assertAlmostEqual(SHAPES[shape](angle).truth()["volume_mm3"] / volume, 1, 9, shape)

    def test_each_part_is_there_in_each_kind_of_line_and_from_each_place(self):
        self.assertLessEqual(set(SHEETS), set(EVERY))
        pictures = [its for its in SHEETS.values() if its[1]]
        self.assertEqual({(shape, lines) for shape, _, lines in pictures}, {(a, b) for a in SHAPES for b in LINES})
        self.assertEqual({(shape, eye) for shape, eye, _ in pictures}, {(a, b) for a in SHAPES for b in EYES})

    def test_each_sheet_is_made_and_nothing_stands_upon_another_view(self):
        for name in SHEETS:
            for seed in (0, 1):
                s, truth = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                self.assertEqual("must_ask" in truth, name.endswith("other"), name)

    def test_a_quarter_of_a_circle_is_a_curve_on_it(self):
        a, b = bent((1, 0), (0, 1), (0, 1), (-1, 0), math.pi / 2)
        middle = [(p + 3 * q + 3 * r + s) / 8 for p, q, r, s in zip((1, 0), a, b, (0, 1))]
        self.assertAlmostEqual(math.hypot(*middle), 1, 3)


if __name__ == "__main__":
    unittest.main()
