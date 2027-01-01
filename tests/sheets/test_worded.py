"""The sheets of worded.py (#372) without any reader: the same bytes each time, and the truth is what a calculation by hand gives.
python3 tests/sheets/test_worded.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from worded import FORMS, Loose, sheet, words  # noqa: E402

INCH = 25.4
# By hand, in mm: the block, and the drill, the depth of the thread and the drawn depth of the drill. 1/4-20 has a drill of .201.
BLOCK = {"inch": 3 * 2 * 1.25 * INCH**3, "mm": 70 * 45 * 30}
HIGH = {"inch": 1.25 * INCH, "mm": 30}
QUARTER = {"inch": (0.201 * INCH, 0.5 * INCH, 0.75 * INCH), "mm": (0.201 * INCH, 12, 18)}
M10 = (8.5, 14, 20)


def by_hand(name):
    unit, kind = name.split("-", 1)
    is_inch = unit == "inch" or kind.startswith(("bare", "glued", "no-class", "outside"))
    drill, threaded, drilled = QUARTER[unit] if is_inch else M10
    deep = drilled if kind in ("said-open", "bottom") else threaded if "deep" in kind else HIGH[unit]
    holes = 2 if kind.endswith(("twice", "behind")) or kind == "loose-words" else 1
    return BLOCK[unit] - holes * math.pi / 4 * drill**2 * deep


class Worded(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in FORMS:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_the_volume_is_the_one_by_hand(self):
        for name in FORMS:
            self.assertAlmostEqual(sheet(name, 0)[1]["volume_mm3"] / by_hand(name), 1, 6, name)

    def test_the_notes_are_those_of_the_issue(self):
        for name, note in {
            "inch-bare-thru": "1/4-20 THRU",
            "mm-glued-thru-twice": "2X 1/4-20 UNC2B THRU",
            "inch-limit-thru": "1/4-20 UNC-2B (H3 TAP) THRU",
            "mm-said-thru": "M10X1.5 Tapped Hole THRU",
            "mm-said-open": "M10X1.5 Tapped Hole",
            "inch-bottom": "1/4-20 BOTTOM TAP",
            "mm-times-behind": "M10X1.5 tap thru (x2)",
        }.items():
            self.assertEqual(words(FORMS[name]), note)

    def test_the_gaps_of_loose_letters_are_alike(self):
        steps = [Loose.step(None, a, b) for a in "THRU1/4-20" for b in "THRU1/4-20"]
        self.assertGreater(min(steps), 0.07)
        self.assertLess(max(steps), 0.14)


if __name__ == "__main__":
    unittest.main()
