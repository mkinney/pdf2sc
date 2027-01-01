"""Tests that STANDARDS.md, the table of cases and the whole parts belong together (#301), without the reader. Run: python3 tests/charts/test_standards.py.
Original code, no packages.
"""

import json
import pathlib
import re
import sys
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE / "whole"), str(HERE.parent / "sheets")]
from standard_parts import CASES  # noqa: E402
from table import cases, ways  # noqa: E402

LINES = [line for line in (HERE / "STANDARDS.md").read_text(encoding="utf-8").split("\n") if line.startswith("- **")]


class List(unittest.TestCase):
    def test_each_way_of_the_list_has_the_cases_that_it_names(self):
        self.assertEqual(len(LINES), 243)
        of = ways()
        for line in LINES:
            way = re.match(r"- \*\*(.*?)\*\*", line)[1]
            named = re.findall(r"`([^`]*)`", line.rpartition(" Case: ")[2])
            self.assertTrue(named, way)
            self.assertEqual(named, of.get(way), way)

    def test_each_case_of_a_standard_stands_in_the_list(self):
        named = {name for line in LINES for name in re.findall(r"`([^`]*)`", line.rpartition(" Case: ")[2])}
        self.assertEqual(named, {c.name for some in cases().values() for c in some if c.name.startswith("std-")})


class Whole(unittest.TestCase):
    def test_each_sheet_can_be_drawn_and_its_part_has_a_volume(self):
        for name, (about, draw) in CASES.items():
            sheet, part, more = draw(name)
            pdf = sheet.s.pdf()
            self.assertTrue(about and pdf.startswith(b"%PDF"), name)
            self.assertEqual(pdf, draw(name)[0].s.pdf(), name)
            self.assertGreater(part.truth()["volume_mm3"], 0, name)
            self.assertLessEqual(set(more), {"must_ask", "says", "never", "quiet", "because"}, name)

    def test_the_known_list_names_only_sheets_that_are_there_with_a_reason(self):
        known = json.loads((HERE / "whole/known.json").read_text(encoding="utf-8"))
        self.assertLessEqual(set(known), set(CASES))
        for name, row in known.items():
            self.assertTrue(row["comes out"], name)
            self.assertIn(row["is"].split(",")[0], ("marked", "asked", "question", "wrong"), name)


if __name__ == "__main__":
    unittest.main()
