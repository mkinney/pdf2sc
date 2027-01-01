"""The sheets of slips.py (#383) without any reader: one number is off, by as much as its seed says, and nothing else.
python3 tests/sheets/test_slips.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from slips import FORMS, OFF, SEEDS, SLIPS, on_paper, sheet  # noqa: E402


class Slips(unittest.TestCase):
    def test_the_set_is_as_large_as_its_text_says(self):
        line = [form for form in OFF if form.startswith("line-")]
        self.assertEqual([len(line) * len(SEEDS), (len(OFF) - len(line)) * len(SEEDS)], [56, 16])
        self.assertEqual({scale for _, (_, scale), _ in SLIPS}, {"1:1", "1:2", "1:5"})

    def test_one_number_is_off_and_by_so_much(self):
        for form in OFF:
            for seed in SEEDS:
                s, truth = sheet(form, seed)
                slip = SLIPS[seed // 2][0] * (-1 if seed % 2 else 1)
                long = truth["box_mm"][0]
                holes = sorted((h["from"][0] for h in truth["holes_mm"]), reverse=True)
                right = holes[0] - {"line": long / 2, "end-": 0}[form[:4]]
                if form == "line-between":
                    right = holes[0] - holes[1]
                right = {"line-half": long / 2 - holes[0], "line-half-end": long / 2, "line-whole": long}.get(form, right)
                self.assertAlmostEqual(truth["off"], right + slip, 6, (form, seed))
                values = [one["value"] for one in s.labels["sizes"]]
                if form == "line-half-end":
                    values.remove(truth["box_mm"][1])  # the depth can be as long as half of the length
                self.assertEqual(sum(math.isclose(v, truth["off"]) for v in values), 1, (form, seed, values))
                self.assertFalse(any(math.isclose(v, right) for v in values if form != "line-pair" or v != truth["off"]), (form, seed, values))

    def test_so_little_that_the_look_of_the_builder_can_let_it_pass(self):
        for seed in SEEDS:
            self.assertLess(on_paper(seed), 0.7)  # points: NEAR of plugin/src/build/look.rs
            self.assertGreater(on_paper(seed), 0.2)

    def test_the_sheets_with_the_right_number_ask_for_nothing(self):
        for form in FORMS:
            for seed in SEEDS:
                _, truth = sheet(form, seed)
                self.assertEqual(("must_ask" in truth, "off" in truth), (form in OFF,) * 2, (form, seed))


if __name__ == "__main__":
    unittest.main()
