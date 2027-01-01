"""The sheets of slant_first.py (#533) without any reader: the truth against arithmetic by hand, and each line ends where its form says.
python3 tests/sheets/test_slant_first.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from slant_first import FAR, FORMS, SEEDS, Plate, path, truth  # noqa: E402


class SlantFirst(unittest.TestCase):
    def test_the_truth_is_that_of_school_arithmetic(self):
        for form, its in FORMS.items():
            for seed in range(SEEDS):
                wide, deep, high, d, cut, second, mm = (3.75, 0.5, 2.5, 0.125, 0.375, 0.15625, 25.4) if seed % 2 else (96, 13, 64, 3, 8, 96, 1)
                area = wide * high - 3 * math.pi / 4 * d**2 - (cut**2 / 2 if its.cut else 0) - (second if its.second else 0)
                found = truth(form, seed)
                self.assertAlmostEqual(found["volume_mm3"], area * deep * mm**3, 4)
                self.assertEqual(found["box_mm"], [round(n * mm, 9) for n in (wide, deep, high)])
                self.assertEqual("must_ask" in found, its.comes == "mark")

    def test_each_seed_is_another_sheet_and_the_same_one_each_time(self):
        for form in FORMS:
            files = [Plate(form, seed).sheet().pdf() for seed in range(SEEDS)]
            self.assertEqual(files[0], Plate(form, 0).sheet().pdf())
            # Without a bend only the unit is another one; where both rows bend, the unit and the side.
            self.assertEqual(len(set(files)), 2 if FORMS[form].way == "straight" else 4 if FORMS[form].both else SEEDS, form)

    def test_a_line_leads_to_its_place_and_ends_at_its_number(self):
        foot, aside, r = -60, 9, 4
        for way in sorted({form.way for form in FORMS.values()}):
            points = path(way, foot, aside, r)
            self.assertEqual(points[-1], (FAR, 0 if way == "straight" else aside))
            (a, b), (c, d) = points[:2]
            # Its first piece, longer or shorter, goes through the place, or begins level with it.
            level = b + (foot - a) * (d - b) / (c - a)
            self.assertTrue(abs(b) < 1e-9 or abs(level) < 1e-9, way)
            self.assertLess(math.hypot(a - foot, b), r + 5, way)

    def test_a_bent_line_of_a_fan_ends_level_with_the_next_hole(self):
        for seed in range(SEEDS):
            plate = Plate("fan", seed)
            first, second, third = plate.places(plate.bent_row)[:3]
            self.assertEqual(first[2], 0)
            self.assertAlmostEqual(second[0] + second[2], third[0], 9)
            self.assertAlmostEqual(abs(third[2]), 2 * abs(second[2]), 9)


if __name__ == "__main__":
    unittest.main()
