"""The sheets of rims.py (#475) without any reader: volumes and the depth of a bite by hand, and how many bites each sheet shows.
python3 tests/sheets/test_rims.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import rims  # noqa: E402
from paper import apart  # noqa: E402
from rims import COUNTS, SHEETS, rim, sheet  # noqa: E402

ROD = math.pi / 4
# By hand, from the sizes on the sheets: the disc with its hub, and without one.
WHOLE = {
    ("knob", "mm"): ROD * (60**2 * 14 + 24**2 * 26),
    ("knob", "inch"): ROD * (2.5**2 * 0.5 + 1**2 * 1.25),
    ("disc", "mm"): ROD * 60**2 * 14,
    ("disc", "inch"): ROD * 2.5**2 * 0.5,
}
# Half of the rim, of a bite and of the circle of the bites; how thick the rim is; and how deep a bite is: 30 - (32 - 6).
BITES = {"mm": (30, 6, 32, 14, 4), "inch": (1.25, 0.25, 1.375, 0.5, 0.125)}


def shared(a, b, off, strips=200_000):
    """What two circles share, in thin strips across the line through their middles: another way than the one of rims.py."""
    wide = (a - (off - b)) / strips
    places = (off - b + (i + 0.5) * wide for i in range(strips))
    return wide * sum(2 * math.sqrt(max(0, min(a * a - x * x, b * b - (x - off) ** 2))) for x in places)


class Rims(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        for (shape, unit), whole in WHOLE.items():
            a, b, off, thick, _ = BITES[unit]
            mm, one = 25.4**3 if unit == "inch" else 1, shared(a, b, off) * thick
            for n in COUNTS:
                volume = rim(shape, unit, n, "fits").truth()["volume_mm3"]
                self.assertAlmostEqual(volume / ((whole - n * one) * mm), 1, 7, (shape, unit, n))

    def test_a_bite_is_as_deep_as_by_hand(self):
        for unit, (a, _, _, _, deep) in BITES.items():
            part = rim("disc", unit, 4, "fits")
            first = part.bites()[0]
            self.assertAlmostEqual(a - (math.dist(first.at, (a, a)) - first.d / 2), deep, 9)

    def test_whole_holes_go_through_what_they_stand_in(self):
        # By hand: the area of a whole hole, how thick the bitten flange is, and the second flange: its volume, and from where to where.
        hands = {"mm": (ROD * 5**2, 14, ROD * 50**2 * 10, (40, 50)), "inch": (ROD * 0.25**2, 0.5, ROD * 2.125**2 * 0.375, (1.75, 2.125))}
        for unit, (hole, thick, second, (low, high)) in hands.items():
            mm = 25.4 if unit == "inch" else 1
            for n in (4, 6):
                plain = rim("knob", unit, n, "fits").truth()["volume_mm3"] / mm**3
                one, two = (rim("knob", unit, n, how).truth() for how in ("holes", "two"))
                self.assertAlmostEqual(one["volume_mm3"] / mm**3 / (plain - n * hole * thick), 1, 7)
                self.assertAlmostEqual(two["volume_mm3"] / mm**3 / (plain + second - n * hole * (thick + high - low)), 1, 7)
                ends = [tuple(round(h[end][0] / mm, 9) for end in ("from", "to")) for h in two["holes_mm"]]
                self.assertEqual(ends, [(0, thick)] * n + [(low, high)] * n)
                # The box that is left is even about the axis, and so are the holes in it.
                middle = [sum(h["from"][k] for h in one["holes_mm"]) / n - one["box_mm"][k] / 2 for k in (1, 2)]
                self.assertLess(max(map(abs, middle)), 1e-6)

    def test_each_sheet_is_made_and_nothing_stands_upon_another_view(self):
        for name, (*_, how) in SHEETS.items():
            for seed in (0, 1):
                s, truth = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                self.assertEqual("must_ask" in truth, how not in ("fits", "rows", "holes", "holes-bare", "two"), name)

    def test_a_sheet_shows_as_many_bites_as_its_name_says(self):
        for name, (shape, unit, n, how) in SHEETS.items():
            part = rim(shape, unit, n, how)
            view = rims.Rimmed.__new__(rims.Rimmed)
            view.part, view.name, view.gone = part, "right", part.cuts[1] if how == "behind" else None
            wide = part.adds[0].d / 2
            arcs = [one for one in view.from_the_end()[1] if len(one) > 3 and one[1] < wide]
            self.assertEqual(len(arcs), n - (how == "behind"), name)
            self.assertEqual(len({round(one[1], 9) for one in arcs}), 1 + (how == "larger"), name)


if __name__ == "__main__":
    unittest.main()
