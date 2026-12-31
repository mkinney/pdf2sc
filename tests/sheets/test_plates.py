"""The sheets of plates.py (#382) without any reader: the truth against arithmetic by hand, and each sheet is what its form says.
python3 tests/sheets/test_plates.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from make import clear  # noqa: E402
from paper import apart  # noqa: E402
from plates import FORMS, LETTER, ODD, SHAPES, UNSAID, Block, sheet  # noqa: E402
from styles import Luck  # noqa: E402

SEEDS = range(4)


def missing(b):
    """What each form lacks of a flat plate, by hand, in the unit of the block."""
    short, across = b.short * b.low / 2, b.reach / 4 * b.down
    return {
        "slope": b.long * b.down / 2 * b.deep, "part-slope": b.reach * b.down / 2 * b.deep,
        "short-slope": short * b.deep, "short-slope-below": short * b.deep,
        "channel": b.reach / 2 * b.down * b.deep, "channel-below": b.reach / 2 * b.down * b.deep,
        "step": b.reach * b.down * b.deep, "step-below": b.reach * b.down * b.deep,
        "side-slope": b.deep * b.down / 2 * b.long, "side-short-slope-below": short * b.long,
        "side-channel-below": across * b.long, "side-step-below": across * b.long,
        "plain": 0, "counterbore": math.pi / 4 * (round(b.d * 1.5, 3)**2 - b.d**2) * b.down, "chamfer": (2 * b.low)**2 * b.deep,
    }


class Plates(unittest.TestCase):
    def each(self):
        return [(form, seed, *sheet(form, seed)) for form in FORMS for seed in SEEDS]

    def test_the_truth_is_that_of_school_arithmetic(self):
        for form, seed, s, truth in self.each():
            b = Block("inch" if seed % 2 else "mm", self.luck(form, seed))
            shape = next(n for n in (form, form.removesuffix(UNSAID).removesuffix(ODD).removesuffix(LETTER)) if n in SHAPES)
            if shape.endswith("-tall"):
                shape, b.high = shape.removesuffix("-tall"), b.deep
            mm = 25.4 if seed % 2 else 1.0
            hole = 0 if shape in ("slope", "side-slope") else math.pi / 4 * b.d**2 * b.high
            flat = b.long * b.deep * b.high - hole
            self.assertAlmostEqual(truth["flat_plate_mm3"], flat * mm**3, 3)
            self.assertAlmostEqual(truth["volume_mm3"], (flat - missing(b)[shape]) * mm**3, 3)
            for right, n in zip(truth["box_mm"], (b.long, b.deep, b.high)):
                self.assertAlmostEqual(right, n * mm, 6)

    def luck(self, form, seed):
        """As sheet() has it: the look is taken before the block."""
        from styles import looks
        luck = Luck(f"plates/{form}/{seed}")
        looks("tidy", luck)
        return luck

    def test_a_block_is_far_enough_from_the_flat_plate_to_be_told_from_it(self):
        for form, _, _, truth in self.each():
            off = 1 - truth["volume_mm3"] / truth["flat_plate_mm3"]
            self.assertTrue(FORMS[form][2] or off > 1e-3, off)

    def test_the_same_seed_gives_the_same_bytes_and_nothing_stands_upon_another_thing(self):
        for form, seed, s, _ in self.each():
            self.assertEqual(s.pdf(), sheet(form, seed)[0].pdf())
            boxes = [v["box"] for v in s.labels["views"]]
            self.assertTrue(clear(s.labels) and all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), (form, seed))

    def test_no_sheet_forbids_to_scale_it(self):
        for *_, s, _ in self.each():
            words = " ".join(str(one["text"]) for one in s.labels["others"] if "text" in one).upper()
            self.assertIn("SCALE", words)  # the words of the title are among them, so a note would be too
            self.assertNotIn("DO NOT SCALE", words)
            self.assertNotIn("TO SCALE", words)

    def test_each_trouble_is_on_the_sheet_and_the_truth_asks(self):
        for form, seed, s, truth in self.each():
            sizes = s.labels["sizes"]
            self.assertEqual("must_ask" in truth, form.endswith((UNSAID, ODD, LETTER)))
            self.assertEqual(sum("letter" in one for one in sizes), form.endswith(LETTER))
            self.assertEqual(sum("drawn" in one for one in sizes), form.endswith(ODD))


if __name__ == "__main__":
    unittest.main()
