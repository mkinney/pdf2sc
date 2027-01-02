"""The sheets of usual.py (#636) without any reader: volumes by hand, no view on another one, and what each says of its projection.
python3 tests/sheets/test_usual.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from paper import apart  # noqa: E402
from usual import SHAPES, SHEETS, asks, comes, may_be_wrong, sheet  # noqa: E402

ROD = math.pi / 4
VOLUMES = {
    "drilled": 2.5 * 1.75 * 1 - ROD * 0.375**2,
    "crossed": 2.5 * 1.75 * 1.25 - ROD * (0.375**2 * 1.25 + 0.25**2 * 1.75),
    "flat": (4 * 2.5 - ROD * (0.5**2 + 0.25**2)) * 0.375,
    "disc": ROD * (3**2 - 0.75**2 - 0.375**2 - 0.25**2) * 0.5,
    "grooved": 2.5 * 1.75 * 1.5 - 0.375 * 0.5 * 1.75 - ROD * 0.375**2 * 1.5,
}


class Usual(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        for shape, volume in VOLUMES.items():
            self.assertAlmostEqual(SHAPES[shape]("inch").truth()["volume_mm3"] / (volume * 25.4**3), 1, 8, shape)

    def test_no_view_lies_on_another_one_and_all_are_on_the_page(self):
        for name in SHEETS:
            for seed in (0, 1):
                s, _ = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), (name, seed))
                signs = [o["box"] for o in s.labels["others"] if o["kind"] == "projection symbol"]
                self.assertTrue(all(apart(a, b) for a in signs for b in boxes), (name, seed))
                self.assertTrue(all(0 < b[0] and b[2] < s.width and 0 < b[1] and b[3] < s.height for b in boxes), (name, seed))

    def test_a_view_from_the_side_stands_where_its_projection_has_it(self):
        for name, third in (("drilled-inch-silent", "right"), ("drilled-inch-other", "left")):
            for seed in (0, 1):
                box = {v["name"]: v["box"] for v in sheet(name, seed)[0].labels["views"]}
                side = third if seed == 0 else {"right": "left", "left": "right"}[third]
                is_right = box[side][0] > box["front"][2]
                self.assertEqual(is_right, (side == "right") == (seed == 0), (name, seed))
                self.assertEqual(box["above"][3] < box["front"][1], seed == 0, (name, seed))

    def test_only_a_sheet_that_should_names_its_projection(self):
        for name, (_, _, how) in SHEETS.items():
            s, truth = sheet(name, 1)
            said = str(s.labels["others"]).upper()
            self.assertEqual("FIRST ANGLE" in said, how in ("word", "both"), name)
            self.assertEqual("THIRD ANGLE" in said, how == "both", name)
            signs = [o for o in s.labels["others"] if o["kind"] == "projection symbol"]
            self.assertEqual(sorted(o["means"] for o in signs), ["first", "third"] if how in ("signs", "row") else ["first"] * (how == "sign"), name)
            self.assertEqual("must_ask" in truth, asks(name), name)

    def test_a_wrong_part_is_let_pass_only_in_first_angle_without_a_proof(self):
        for name in SHEETS:
            self.assertFalse(may_be_wrong(name, 0), name)
            self.assertEqual(may_be_wrong(name, 1), comes(name) == "marked", name)


if __name__ == "__main__":
    unittest.main()
