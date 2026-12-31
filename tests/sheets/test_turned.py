"""The made-up turned parts (#376) without any reader: the same bytes each time, all words apart, and volumes against arithmetic by hand.
python3 tests/sheets/test_turned.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from crosscuts import CrossHole, EndSlot  # noqa: E402
from lathe import turned  # noqa: E402
from paper import apart  # noqa: E402
from sinks import Sink, deep  # noqa: E402
from turned import CASES, sheet  # noqa: E402

SEEDS = range(3)


def rod(d, long):
    return math.pi * d * d * long / 4


class Shapes(unittest.TestCase):
    def test_steps_and_a_bore(self):
        volume, middle = turned([(36, 22), (24, 40)], 10).sums()
        self.assertAlmostEqual(volume, rod(36, 22) + rod(24, 40) - rod(10, 62), 6)
        self.assertAlmostEqual(middle, rod(36, 22) * 11 + rod(24, 40) * 42 - rod(10, 62) * 31, 5)

    def test_a_round_end_is_half_a_ball(self):
        volume, middle = turned([(20, 30)], rounds={1: 10}).sums()
        self.assertAlmostEqual(volume, rod(20, 20) + 2 / 3 * math.pi * 10**3, 6)
        self.assertAlmostEqual(middle, rod(20, 20) * 10 + 2 / 3 * math.pi * 10**3 * (20 + 3 / 8 * 10), 5)

    def test_a_round_at_an_edge_takes_away_and_one_at_a_shoulder_adds(self):
        # Pappus: the corner between the round and its square, turned around the axis; its middle is 0.2234 r from its two straight sides.
        r, corner = 3, (1 - math.pi / 4) * 9
        off = r * (1 - 1 / (6 * (1 - math.pi / 4)))
        self.assertAlmostEqual(turned([(40, 10)], rounds={1: r}).sums()[0], rod(40, 10) - corner * 2 * math.pi * (20 - off), 6)
        soft = turned([(20, 10), (40, 10)], rounds={1: r}).sums()[0]
        self.assertAlmostEqual(soft, rod(20, 10) + rod(40, 10) + corner * 2 * math.pi * (10 + off), 6)

    def test_two_rods_across_each_other_share_what_archimedes_said(self):
        both = CrossHole(20, 20, 0)
        self.assertAlmostEqual(both.volume(), 16 / 3 * 10**3, 5)
        half = CrossHole(20, 20, 0, floor=0)
        self.assertAlmostEqual(half.volume(), 8 / 3 * 10**3, 5)
        tube = CrossHole(40, 20, 0, bore=20)
        self.assertAlmostEqual(tube.volume() + 16 / 3 * 10**3, CrossHole(40, 20, 0).volume(), 5)

    def test_a_slot_takes_the_round_without_two_segments(self):
        half = math.asin(4 / 15)
        area = 15**2 * half * 2 + 8 * 15 * math.cos(half)
        self.assertAlmostEqual(EndSlot(30, 8, 20, 60).volume(), area * 20, 5)

    def test_a_countersink_is_a_cone_without_its_tip(self):
        # 90 degrees: as deep as it goes in. The whole cone to its tip is 6 deep, and the tip that lies in the hole 3.
        self.assertAlmostEqual(deep(12, 6, 90), 3, 9)
        cone = Sink(1, (0, 0), 12, 6, 0, 3)
        self.assertAlmostEqual(cone.volume(), math.pi / 3 * (6**2 * 6 - 3**2 * 3), 6)
        # The middle of a cone is a quarter of its height above its base.
        self.assertAlmostEqual(cone.middle()[1], (6**2 * 6 * 6 / 4 - 3**2 * 3 * (3 + 3 / 4)) / (6**2 * 6 - 3**2 * 3), 9)
        self.assertAlmostEqual(deep(20, 10, 60), 5 * math.sqrt(3), 9)

    def test_a_plate_and_a_ring_lose_the_cone(self):
        plain = 70 * 45 * 12 - rod(6, 12)
        cone = math.pi / 3 * (6**2 * 6 - 3**2 * 3) - rod(6, 3)
        for name, many in (("word", 1), ("back", 1), ("both", 2), ("plain", 0)):
            self.assertAlmostEqual(sheet(f"sink-plate-{name}-mm")[1]["volume_mm3"], plain - many * cone, 4, name)
        ring = rod(40, 30) - rod(10, 30) - (math.pi / 3 * (8**2 * 8 - 5**2 * 5) - rod(10, 3))
        for name in ("sign", "back", "bare"):
            self.assertAlmostEqual(sheet(f"sink-ring-{name}-mm")[1]["volume_mm3"], ring, 4, name)


class Sheets(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in CASES:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_no_words_lie_on_other_words(self):
        for name in CASES:
            for seed in SEEDS:
                boxes = [one["box"] for one in sheet(name, seed)[0].labels["sizes"]]
                for i, a in enumerate(boxes):
                    self.assertTrue(all(apart(a, b) for b in boxes[i + 1:]), (name, seed))

    def test_the_part_has_the_limit_that_is_written_first(self):
        for name in ("limits-upper-mm", "limits-lower-mm", "limits-plain-mm", "limits-stack-mm"):
            self.assertAlmostEqual(sheet(name)[1]["volume_mm3"], rod(35.8, 22) + rod(24, 40) + rod(14, 26), 5, name)

    def test_what_is_open_has_to_be_asked(self):
        for name, (_, comes, _, why) in CASES.items():
            self.assertEqual("must_ask" in sheet(name)[1], bool(why), name)
            self.assertIn(comes, ("part", "marked", "question"))
            self.assertTrue(why or comes != "question", name)


if __name__ == "__main__":
    unittest.main()
