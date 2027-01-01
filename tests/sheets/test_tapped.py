"""The sheets of tapped.py (#371) without any reader: the same bytes each time, and the truth is what a calculation by hand gives.
python3 tests/sheets/test_tapped.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from tapped import FORMS, Hole, sheet  # noqa: E402

INCH = 25.4


def round_of(d, long):
    return math.pi / 4 * d * d * long


# The bodies without their hole, and one hole of each kind, by hand: mm and cubic mm. 1/4-20 has a drill of .201, M10x1.5 one of 8.5.
BODY = {
    "turned-mm": round_of(38, 20) + round_of(26, 32),
    "turned-inch": (round_of(1.25, 0.9) + round_of(0.85, 1.5)) * INCH**3,
    "block-mm": 70 * 45 * 30,
    "block-inch": 3 * 2 * 1.25 * INCH**3,
}
LONG = {"turned-mm": 52, "turned-inch": 2.4, "block-mm": 30, "block-inch": 1.25}
CONE = {"mm": math.pi / 12 * 8.5**2 * 4.25 / math.tan(math.radians(59)), "inch": math.pi / 12 * 0.201**2 * 0.1005 / math.tan(math.radians(59))}
DRILL = {"mm": (8.5, 14, 20), "inch": (0.201, 0.5, 0.75)}
BORES = {"stepped": {"mm": (14, 6), "inch": (0.375, 0.25)}, "alike": {"mm": (10, 6), "inch": (0.25, 0.25)}}
BORES["behind"] = BORES["stepped"]


def by_hand(name):
    body, unit, kind = name.split("-", 2)
    d, threaded, drilled = DRILL[unit]
    through = kind.startswith("through") or kind in ("said-through", *BORES)
    deep = LONG[f"{body}-{unit}"] if through else threaded if "even" in kind else drilled
    gone = round_of(d, deep) + (CONE[unit] if kind.endswith("point") else 0)
    if kind in BORES:
        wide, far = BORES[kind][unit]
        gone += round_of(wide, far) - round_of(d, far)
    return BODY[f"{body}-{unit}"] - gone * (INCH**3 if unit == "inch" else 1)


class Tapped(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in FORMS:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_the_volume_is_the_one_by_hand(self):
        for name in FORMS:
            truth = sheet(name, 0)[1]
            self.assertAlmostEqual(truth["volume_mm3"] / by_hand(name), 1, 6, name)

    def test_what_nobody_says_has_to_be_asked(self):
        for name in FORMS:
            asks = "must_ask" in sheet(name, 0)[1]
            is_open = "-blind-" in name or name.endswith(("sized-point", "alike"))
            self.assertEqual(asks, is_open, name)

    def test_the_thread_ends_where_its_form_says(self):
        for name, form in FORMS.items():
            hole = Hole(form)
            if form.end in ("short", "run-out"):
                self.assertLess(hole.threaded, hole.drilled, name)
            elif form.end == "even":
                self.assertEqual(hole.threaded, hole.drilled, name)


if __name__ == "__main__":
    unittest.main()
