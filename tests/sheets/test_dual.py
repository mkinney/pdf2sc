"""The sheets of dual.py (#418) without any reader: the same bytes each time, no words upon others, both numbers one size, and the volume
by hand. python3 tests/sheets/test_dual.py. Original code."""

import math
import pathlib
import re
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from dual import FORMS, READ, sheet  # noqa: E402
from make import clear  # noqa: E402

PAIR = re.compile(r"([\d.]+) ?[\[(]([\d.]+)[\])]")
NUMBER = re.compile(r"\d*\.?\d+")


class Dual(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in list(FORMS)[::7]:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_nothing_stands_upon_another_thing_or_beside_the_paper(self):
        for name in FORMS:
            s = sheet(name)[0]
            self.assertTrue(clear(s.labels), name)
            for one in s.labels["sizes"]:
                left, top, right, bottom = one["box"]
                self.assertTrue(0 < left and 0 < top and right < s.width and bottom < s.height, (name, one["text"]))

    def test_both_numbers_are_one_size_but_for_the_one_that_is_meant(self):
        for name, form in FORMS.items():
            pairs = [tuple(map(float, both)) for both in PAIR.findall(form.about)]
            self.assertEqual(bool(pairs), "-alone" not in name, name)
            # The larger number is the one in mm. Each is rounded to the digits that it shows, never by 3 %.
            off = [abs(max(both) / min(both) / 25.4 - 1) > 0.03 for both in pairs]
            self.assertEqual(sum(off), 1 if "-wrong-" in name else 0, (name, pairs))

    def test_what_a_person_reads_stands_in_the_note(self):
        for name, form in FORMS.items():
            numbers = [float(n) for n in NUMBER.findall(form.about)]
            single = READ[name]["single"]
            there = [size in numbers for size in READ[name]["diameters"] + READ[name]["depths"]]
            self.assertEqual(there.count(False), 0 if single is None else 1, name)
            if single is not None:
                self.assertIn(single, numbers, name)

    def test_the_volume_by_hand(self):
        def volume(name):
            return sheet(name)[1]["volume_mm3"]

        def disc(d, high):
            return math.pi / 4 * d * d * high

        plain = volume("hole-mm-own-square")
        # A counterbore takes a ring more than its hole, a countersink of 90 degrees from 9 to 18 a cone of 4.5 without its core.
        self.assertAlmostEqual(plain - volume("bore-mm-own-square-1"), disc(14, 6) - disc(9, 6), 2)
        cone = math.pi / 3 * 4.5 * (81 + 40.5 + 20.25)
        self.assertAlmostEqual(plain - volume("sink-mm-own-square-1"), cone - disc(9, 4.5), 2)

    def test_what_is_not_sure_says_so(self):
        for name in FORMS:
            self.assertEqual("must_ask" in sheet(name)[1], "-wrong-" in name or "-single-" in name, name)


if __name__ == "__main__":
    unittest.main()
