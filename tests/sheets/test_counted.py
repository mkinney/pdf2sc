"""The sheets of counted.py (#534) without any reader: the same bytes each time, and the truth is what a calculation by hand gives.
python3 tests/sheets/test_counted.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from counted import FORMS, sheet  # noqa: E402

INCH = 25.4
BLOCK = 70 * 45 * 30


def rod(d, high):
    return math.pi / 4 * d**2 * high


# By hand, in mm: what one hole of each kind takes away. A countersink of 90 degrees from 16 to 9 is 3.5 deep.
PLAIN = rod(9, 30)
BORED = rod(14, 6) + rod(9, 24)
SMALL = rod(14, 6) + rod(7, 24)
CONE = math.pi * 3.5 / 12 * (16**2 + 16 * 9 + 9**2)
TAPPED = rod(14, 6) + rod(8.5, 24)


def by_hand(name):
    """The block less its holes."""
    if name == "inch":
        return INCH**3 * (3 * 2 * 1.25 - 2 * (rod(0.5, 0.2) + rod(0.25, 1.05)))
    holes = {
        "four": 4 * BORED,
        "sink": 2 * (CONE + rod(9, 26.5)),
        "sink-stray": 2 * (CONE + rod(9, 26.5)),
        "thread": 2 * TAPPED,
        "two-notes": 2 * BORED + 2 * SMALL,
        "two-and-one": 2 * BORED + SMALL,
        "fewer": BORED + PLAIN,
        "one-drawn": BORED + PLAIN,
        "one-drawn-low": BORED + PLAIN,
        "one-drawn-two-leaders": BORED + PLAIN,
        "list": 2 * PLAIN + rod(5, 30),
        "list-alike": 2 * PLAIN + 2 * rod(5, 30),
    }
    return BLOCK - holes.get(name, 2 * BORED)


class Counted(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in FORMS:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_the_volume_is_the_one_by_hand(self):
        for name in FORMS:
            if name != "three":  # its countersink is a wider ring above the counterbore, 1 deep from 16 to 14
                self.assertAlmostEqual(sheet(name, 0)[1]["volume_mm3"] / by_hand(name), 1, 6, name)
        ring = math.pi / 12 * (16**2 + 16 * 14 + 14**2)
        three = BLOCK - 2 * (ring + rod(14, 5) + rod(9, 24))
        self.assertAlmostEqual(sheet("three", 0)[1]["volume_mm3"] / three, 1, 6)

    def test_only_what_the_note_leaves_open_has_to_ask(self):
        for name, form in FORMS.items():
            self.assertEqual("must_ask" in sheet(name, 0)[1], form.comes != "part", name)


if __name__ == "__main__":
    unittest.main()
