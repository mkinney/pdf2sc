"""The sheets of eitherway.py (#375) without any reader: volumes by hand, and no sheet names its projection.
python3 tests/sheets/test_eitherway.py. Original code."""

import math
import pathlib
import sys
import unittest
from unittest import mock

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import eitherway  # noqa: E402
from cuts import Cut  # noqa: E402
from eitherway import SHAPES, SHEETS, comes, sheet  # noqa: E402
from paper import apart  # noqa: E402
from test_meeting import shared  # noqa: E402

ROD = math.pi / 4
# By hand, from the sizes on the sheets.
VOLUMES = {
    ("groove", "mm"): 60 * 40 * 36 - 8 * 11 * 40 - ROD * 10**2 * 15,
    ("groove", "inch"): 2.5 * 1.5 * 1.375 - 0.375 * 0.375 * 1.5 - ROD * 0.375**2 * 0.625,
    ("slanted", "mm"): 64 * 42 * 30 - 18 * 18 / 2 * 42 - ROD * 9**2 * 13,
    ("slanted", "inch"): 2.75 * 1.75 * 1.25 - 0.75 * 0.75 / 2 * 1.75 - ROD * 0.375**2 * 0.5,
    ("even", "mm"): 56 * 38 * 24 - ROD * 12**2 * 24,
    ("even", "inch"): 2.25 * 1.5 * 1 - ROD * 0.5**2,
    ("mirrored", "mm"): 56 * 38 * 24 - ROD * 10**2 * 24,
    ("mirrored", "inch"): 2.25 * 1.5 * 1 - ROD * 0.375**2,
    ("beside", "mm"): 64 * 40 * 34 - ROD * 14**2 * 64 - ROD * 9**2 * 34 + shared(4.5, 7),
    ("beside", "inch"): 2.5 * 1.75 * 1.375 - ROD * 0.625**2 * 2.5 - ROD * 0.375**2 * 1.375 + shared(0.1875, 0.3125),
    # The gap of the middle and the one of the step, each above and below.
    ("cut", "mm"): (70 * 48 - 2 * 26 * 14 - 2 * 12 * 7) * 40 - ROD * 10**2 * 20,
    ("saddle", "mm"): (70 * 48 - 26 * 14 - 12 * 7) * 40 - ROD * 10**2 * 34,
    ("cut", "inch"): (2.75 * 1.75 - 2 * 1.125 * 0.5 - 2 * 0.5 * 0.25) * 1.5 - ROD * 0.375**2 * 0.75,
}
VOLUMES |= {("middle", unit): VOLUMES["beside", unit] for unit in ("mm", "inch")}


def looks_of(name, seed):
    """{view: (its level edges from side to side that are seen, those that are hidden)}, as the sheet has them."""
    views, draw = {}, eitherway.Spoiled.draw

    def kept(view):
        wide = view.size[0]
        whole = [one for one in view.lines if abs(one[0][1] - one[1][1]) < 1e-6 and abs(one[0][0] - one[1][0]) > 0.99 * wide]
        views[view.name] = sum(one[2] for one in whole) - 2, sum(not one[2] for one in whole)  # without its two sides
        draw(view)

    with mock.patch.object(eitherway.Spoiled, "draw", kept):
        sheet(name, seed)
    return views


class Eitherway(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        for (shape, unit), volume in VOLUMES.items():
            mm = 25.4**3 if unit == "inch" else 1
            self.assertAlmostEqual(SHAPES[shape](unit).truth()["volume_mm3"] / (volume * mm), 1, 6 if shape in ("beside", "middle") else 9, (shape, unit))

    def test_no_sheet_names_its_projection(self):
        for name in SHEETS:
            for seed in (0, 1):
                s, truth = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                self.assertNotIn("ANGLE", str(s.labels).upper(), name)
                self.assertNotIn("projection symbol", str(s.labels), name)
                self.assertEqual("must_ask" in truth, comes(name) == "question", name)

    def test_an_edge_is_seen_from_the_one_side_and_hidden_from_the_other(self):
        for shape, edges in (("groove", 2), ("slanted", 1)):
            self.assertEqual(looks_of(f"{shape}-mm-fits", 0)["right"], (edges, 0))
            self.assertEqual(looks_of(f"{shape}-mm-fits", 1)["left"], (0, edges))
        self.assertEqual(looks_of("groove-mm-neither", 0)["right"], (1, 1))
        self.assertEqual(looks_of("slanted-mm-neither", 1)["left"], (0, 0))

    def test_the_holes_are_less_than_a_tenth_of_a_mm_from_where_the_other_reading_has_them(self):
        for unit, mm in (("mm", 1), ("inch", 25.4)):
            for shape, least, most in (("beside", 0.04, 0.1), ("middle", 0, 1e-9)):
                part = SHAPES[shape](unit)
                off = {round(abs(part.box()[1][1] - 2 * y) * mm, 6) for y in (part.cuts[0].at[0], part.cuts[1].at[1])}
                self.assertEqual(len(off), 1, "both holes")
                self.assertTrue(least <= off.pop() < most, (shape, unit))

    def test_a_section_shows_the_step_behind_it_only_from_the_side_that_has_it(self):
        for how, steps in (("fits", 2), ("behind", 0)):
            drawn = {}
            with mock.patch.object(eitherway.Behind, "draw", lambda view: drawn.update({view.name: view}) or Cut.draw(view)):
                s, _ = sheet(f"cut-mm-{how}", 1)  # in first angle, seen from the left
                sheet(f"cut-mm-{how}", 0)
            self.assertEqual(sum(one in drawn["left"].lines for one in drawn["left"].step), steps)
            self.assertEqual(len(drawn["left"].step), 2)
            self.assertEqual(drawn["right"].step, [], "the other half has none")
            self.assertIn("SECTION A-A", str(s.labels))

    def test_a_section_in_another_scale_is_that_large_and_elsewhere_it_lines_up_with_nothing(self):
        for how, (times, place, bare) in eitherway.AWAY.items():
            for seed in (0, 1):
                s, _ = sheet(f"saddle-mm-{how}", seed)
                box = {v["name"]: v["box"] for v in s.labels["views"]}
                cut, front = box["left" if seed else "right"], box["front"]
                self.assertAlmostEqual((cut[3] - cut[1]) / (front[3] - front[1]), eitherway.TIMES[times], 3)
                near = [abs(cut[i] - front[k]) < 5 for i in (1, 3) for k in (1, 3)] + [abs(sum(cut[1::2]) - sum(front[1::2])) < 10]
                self.assertTrue(place == "beside" or not any(near), how)
                self.assertEqual(sum(one["kind"] == "length" for one in s.labels["sizes"]), 10 + (place == "sized"), how)

    def test_the_sheet_without_its_section_has_two_views(self):
        s, truth = sheet("saddle-mm-uncut", 0)
        self.assertEqual([v["name"] for v in s.labels["views"]], ["front", "above"])
        self.assertNotIn("SECTION", str(s.labels))
        self.assertNotIn("must_ask", truth)


if __name__ == "__main__":
    unittest.main()
