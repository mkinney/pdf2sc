"""The sheets of bent.py (#419) without any reader: the truth against arithmetic by hand, and each line ends as far from its number as its
form says. python3 tests/sheets/test_bent.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from bent import FORMS, GAPS, GROOVES, Plate, sheet  # noqa: E402
from make import clear  # noqa: E402
from styles import Luck, looks  # noqa: E402

SEEDS = range(4)
SHEETS = [(form, seed, *sheet(form, seed)) for form in FORMS for seed in SEEDS]


def plate(form, seed):
    """As sheet() has it: the look is taken before the plate."""
    luck = Luck(f"bent/{form}/{seed}")
    looks("tidy", luck)
    return Plate("inch" if seed % 2 else "mm", luck)


def bent(s):
    return [one for one in s.labels["sizes"] if "bent" in one]


def gap(one):
    """From the end of the line to the box of the number, in points."""
    (x, y), (left, top, right, bottom) = one["bent"][-1], one["box"]
    return math.hypot(max(left - x, x - right, 0), max(top - y, y - bottom, 0))


class Bent(unittest.TestCase):
    def test_the_truth_is_that_of_school_arithmetic(self):
        for form, seed, _, truth in SHEETS:
            p, mm = plate(form, seed), 25.4 if seed % 2 else 1.0
            two = p.one if form == "between-same" else p.two
            less = (p.one + two) * p.down * p.deep if form in GROOVES else math.pi / 4 * p.d**2 * p.high
            self.assertAlmostEqual(truth["volume_mm3"], (p.long * p.deep * p.high - less) * mm**3, 3, (form, seed))
            for right, n in zip(truth["box_mm"], (p.long, p.deep, p.high)):
                self.assertAlmostEqual(right, n * mm, 6)

    def test_only_a_sheet_with_a_number_too_few_must_ask(self):
        for form, _, s, truth in SHEETS:
            few = form in ("between", "between-other", "between-same", "nearer")
            self.assertEqual("must_ask" in truth, few)
            self.assertEqual(len(bent(s)), 2 if form.startswith("stacked") else 1)

    def test_a_line_ends_farther_away_from_form_to_form(self):
        """The box has a little room around the letters, so only the steps between the forms are exact."""
        of = {(form, seed): gap(bent(s)[0]) for form, seed, s, _ in SHEETS if form not in GROOVES}
        for form, seed in of:
            head, tail = form.split("-")[0], form[len(form.split("-")[0]) + 3:]
            row = [of[f"{head}-{round(10 * g):02}{tail}", seed] for g in GAPS]
            self.assertTrue(all(a < b for a, b in zip(row, row[1:])), (form, seed, row))

    def test_the_same_seed_gives_the_same_bytes_and_nothing_stands_upon_another_thing(self):
        for form, seed, s, _ in SHEETS:
            self.assertEqual(s.pdf(), sheet(form, seed)[0].pdf())
            self.assertTrue(clear(s.labels), (form, seed))


if __name__ == "__main__":
    unittest.main()
