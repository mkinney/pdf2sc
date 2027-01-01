"""The sheets of causes.py (#301) without any reader: the same bytes each time, no view upon another thing, and each cause is what it says.
python3 tests/sheets/test_causes.py. Original code."""

import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from causes import CAUSES, CUT, sheet  # noqa: E402
from paper import apart  # noqa: E402
from raster import commands  # noqa: E402

SEEDS = range(3)


def in_line(a, b, off=1.0):
    return any(abs(a[k] - b[k]) < off and abs(a[k + 2] - b[k + 2]) < off for k in (0, 1))


class Causes(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for cause in CAUSES:
            self.assertEqual(sheet(cause, 1)[0].pdf(), sheet(cause, 1)[0].pdf(), cause)

    def test_nothing_stands_upon_another_thing(self):
        for cause in CAUSES:
            for seed in SEEDS:
                s = sheet(cause, seed)[0]
                boxes = [v["box"] for v in s.labels["views"]] + [o["box"] for o in s.labels["others"] if o["kind"] == "table"]
                for i, a in enumerate(boxes):
                    self.assertGreaterEqual(min(a), 0, (cause, seed))
                    self.assertTrue(a[2] <= s.width and a[3] <= s.height, (cause, seed))
                    self.assertTrue(all(apart(a, b) for b in boxes[i + 1:]), (cause, seed))

    def test_which_views_are_in_line(self):
        for cause in CAUSES:
            for seed in SEEDS:
                front, *others = [v["box"] for v in sheet(cause, seed)[0].labels["views"]]
                all_in_line = all(in_line(front, b) for b in others)
                self.assertEqual(all_in_line, cause in ("table", "one-width", "broken", "pictured", "in-pieces", "equal-plates", "equal-steps", "shortened", "hatched"), (cause, seed))

    def test_the_slot_has_its_sizes_only_at_the_detail(self):
        s, truth = sheet("detail", 0)
        self.assertAlmostEqual(truth["volume_mm3"], 100 * 40 * 30 - 6 * 5 * 30)
        at = {one["value"]: one["view"] for one in s.labels["sizes"]}
        self.assertEqual((at[6], at[5]), (2, 2))

    def test_a_shaded_picture_is_there_in_both_projections(self):
        for seed, angle in enumerate(("first", "third")):
            s = sheet("pictured", seed)[0]
            self.assertEqual((s.labels["projection"], len(s.labels["views"])), (angle, 3))
            self.assertEqual(sum(" BI " in one for one in s.out), 1)

    def test_a_picture_shows_the_shaded_part_too(self):
        s = sheet("pictured", 1)[0]
        some = next(one for one in s.out if " BI " in one)
        shapes = list(commands([some]))
        wide, high = float(some.split()[1]), float(some.split()[4])
        area = sum((run[1][0] - run[0][0]) * (run[2][1] - run[1][1]) for _, _, (run,) in shapes)
        self.assertTrue(0.2 * wide * high < area < wide * high and len({dark for dark, *_ in shapes}) > 2)

    def test_two_plates_have_one_width_and_other_sizes(self):
        a, b = (v["box"] for v in sheet("equal-plates", 0)[0].labels["views"])
        self.assertAlmostEqual(a[3] - a[1], b[3] - b[1], 6)
        self.assertGreater(abs((a[2] - a[0]) - (b[2] - b[0])), 50)

    def test_two_parts_have_equally_high_steps_and_one_picture(self):
        s = sheet("equal-steps", 0)[0]
        steps = [sorted(one["value"] for one in s.labels["sizes"] if one["view"] == view and one["value"] in (12, 26, 40)) for view in (0, 1)]
        self.assertEqual((steps, sum(" BI " in one for one in s.out)), ([[12, 26, 40]] * 2, 1))

    def test_a_section_is_hatched_one_way_and_the_other(self):
        for cause, views in (("hatched", 2), ("hatched-detail", 3)):
            a, b = (sheet(cause, seed)[0] for seed in (0, 1))
            self.assertEqual((len(a.labels["views"]), len(b.labels["views"])), (views, views))
            self.assertNotEqual(a.look["hatch_turn"], b.look["hatch_turn"])

    def test_a_shortened_view_has_a_larger_number_than_it_measures(self):
        s = sheet("shortened", 0)[0]
        left, _, right, _ = s.labels["views"][0]["box"]
        self.assertAlmostEqual((right - left) / s.labels["points_per_unit"], 80, 2)
        self.assertTrue(any("140" in one["text"] for one in s.labels["sizes"]))

    def test_a_broken_view_is_shorter_than_its_size_says(self):
        s, truth = sheet("broken", 0)
        left, _, right, _ = s.labels["views"][0]["box"]
        self.assertEqual(max(one["value"] for one in s.labels["sizes"]), truth["box_mm"][0])
        self.assertAlmostEqual((right - left - 10) / s.labels["points_per_unit"], truth["box_mm"][0] - (CUT[1] - CUT[0]), 2)


if __name__ == "__main__":
    unittest.main()
