"""The sheets of chains.py (#384) without any reader: the truth against arithmetic by hand, and the lines are what each form says.
python3 tests/sheets/test_chains.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import middles  # noqa: E402
from chains import FORMS, sheet  # noqa: E402
from make import clear  # noqa: E402

SEEDS = range(8)
HOLES = {"row-line": 3, "row-in-middle": 3, "pair-line": 2, "gone-corner": 4, "gone-cross": 3, "gone-lines": 3}


def drawn(form, seed):
    """(the sheet, its truth, the part that is drawn): the last one that the maker tried."""
    kept, attempt = [], middles.attempt

    def keep(part, *more):
        kept.append(part)
        return attempt(part, *more)
    middles.attempt = keep
    try:
        return *sheet(form, seed), kept[-1]
    finally:
        middles.attempt = attempt


class Chains(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.all = [(form, seed, *drawn(form, seed)) for form in FORMS for seed in SEEDS]

    def test_the_truth_is_that_of_school_arithmetic(self):
        for form, seed, _, truth, part in self.all:
            holes, box = truth["holes_mm"], truth["box_mm"]
            volume = math.prod(box) - sum(math.pi / 4 * h["diameter"] ** 2 * box[2] for h in holes)
            self.assertAlmostEqual(truth["volume_mm3"], volume, 3, (form, seed))
            self.assertEqual(len(holes), HOLES.get(form, 2), form)
            self.assertEqual(len(part.cuts), len(holes) - form.startswith("gone-"), form)

    def test_the_holes_have_room(self):
        """No hole touches another one or an edge, also the one that is not drawn."""
        for form, seed, _, truth, _ in self.all:
            holes, box = truth["holes_mm"], truth["box_mm"]
            for i, h in enumerate(holes):
                r, at = h["diameter"] / 2, h["from"]
                self.assertTrue(all(r + 1 < at[k] < box[k] - r - 1 for k in (0, 1)), (form, seed))
                self.assertTrue(all(math.dist(at, o["from"]) > r + o["diameter"] / 2 + 1 for o in holes[:i]), (form, seed))

    def test_the_lines_run_where_the_form_says(self):
        for form, seed, _, truth, part in self.all:
            mm = 25.4 if seed % 2 else 1.0
            spots = [h["from"][:2] for h in truth["holes_mm"]]
            shown = [[n * mm for n in c.point(c.a)[:2]] for c in part.cuts]
            lines = [[[n * mm for n in p[:2]] for p in line[1:3]] for line in part.chains]
            on = lambda p, line: any(abs(p[k] - line[0][k]) < 1e-6 and abs(line[0][k] - line[1][k]) < 1e-6 for k in (0, 1))
            empty = [s for s in spots if not any(math.dist(s, d) < 1e-6 for d in shown)]
            middle = [n / 2 for n in truth["box_mm"][:2]]
            count = {"box": 0, "one-line": 1, "two-lines": 2, "row-in-middle": 1}
            if form in count:
                self.assertEqual(sum(on(middle, line) for line in lines), count[form], (form, seed))
            if form.startswith("row"):
                self.assertTrue(all(on(s, lines[0]) for s in shown), (form, seed))
            elif form.startswith("gone"):
                self.assertEqual([sum(on(s, line) for line in lines) for s in empty], [2], (form, seed))
            else:
                self.assertFalse(any(on(s, line) for s in shown for line in lines), (form, seed))
            if form == "alone":
                self.assertFalse(on(middle, lines[0]))
            if form == "box":
                self.assertEqual([line[1] for line in lines], [line[0] for line in lines[1:] + lines[:1]])

    def test_half_of_the_lines_end_inside_and_a_sheet_is_made_the_same_twice(self):
        inside = [seed for form, seed, _, _, part in self.all if form == "alone" and len(part.chains[0]) == 4]
        self.assertEqual(len(inside), 4)
        self.assertEqual({seed % 2 for seed in inside}, {0, 1})
        for form, seed, s, truth, _ in self.all:
            self.assertTrue(clear(s.labels), (form, seed))
            self.assertEqual("must_ask" in truth, form.startswith("gone-"))
        self.assertEqual(self.all[0][2].pdf(), sheet("box", 0)[0].pdf())


if __name__ == "__main__":
    unittest.main()
