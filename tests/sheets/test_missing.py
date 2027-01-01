"""The sheets of missing.py (#469) without any reader: volumes by hand, and which sizes each sheet has.
python3 tests/sheets/test_missing.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from missing import NAMED, SHEETS, form, sheet  # noqa: E402
from paper import apart  # noqa: E402

ROD = math.pi / 4
POINT = math.tan(math.radians(59))  # of a drill with a point of 118 degrees
# By hand, from the sizes that the parts have.
VOLUMES = {
    ("plate", "mm"): (90 * 60 - (4 - math.pi) * 10**2 - ROD * (14**2 + 8**2)) * 12,
    ("plate", "inch"): (3.5 * 2.25 - (4 - math.pi) * 0.375**2 - ROD * (0.5**2 + 0.25**2)) * 0.5,
    ("turned", "mm"): ROD * (44**2 * 16 + 28**2 * 46 - 12**2 * 62),
    ("turned", "inch"): ROD * (1.75**2 * 0.625 + 1.125**2 * 1.75 - 0.5**2 * 2.375),
    ("shoulder", "mm"): ROD * (38**2 * 20 + 26**2 * 32 - 8.5**2 * (32 + 4.25 / POINT / 3)),
    ("shoulder", "inch"): ROD * (1.25**2 * 0.9 + 0.85**2 * 1.5 - 0.201**2 * (1.5 + 0.1005 / POINT / 3)),
    ("chamfer", "mm"): (70 * 40 - 5**2) * 30,
    ("chamfer", "inch"): (2.75 * 1.5 - 0.25**2) * 1.25,
}
# So many sizes stand on the sheet, each with its number.
COUNT = {"plate": 10, "turned": 5, "shoulder": 5, "chamfer": 5}


class Missing(unittest.TestCase):
    def test_the_volume_is_the_one_by_hand(self):
        for name in [*SHEETS, *NAMED]:
            part, unit, _ = form(name)
            mm = 25.4**3 if unit == "inch" else 1
            self.assertAlmostEqual(sheet(name)[1]["volume_mm3"] / (VOLUMES[part, unit] * mm), 1, 8, name)

    def test_each_sheet_lacks_what_its_name_says(self):
        for name in [*SHEETS, *NAMED]:
            part, _, how = form(name)
            for seed in (0, 1):
                s, truth = sheet(name, seed)
                boxes = [v["box"] for v in s.labels["views"]]
                self.assertTrue(all(apart(a, b) for i, a in enumerate(boxes) for b in boxes[i + 1:]), name)
                said = [one for one in s.labels["sizes"] if one["text"].strip()]
                self.assertEqual(len(said), COUNT[part] - len(how.gone) - bool(how.blank), name)
                self.assertEqual("must_ask" in truth, how.comes != "part", name)

    def test_the_line_of_a_size_with_limits_is_as_long_as_its_name_says(self):
        """In points: 72 for an inch. The upper limit is the size of the part."""
        for which, mm, inch in (("upper", 46, 1.75), ("lower", 45.8, 1.74), ("plain", 46.2, 1.76), ("beyond", 47.6, 1.83)):
            for unit, long in (("mm", mm / 25.4), ("inch", inch)):
                s, _ = sheet(f"turned-{unit}-{which}")
                one = next(one for one in s.labels["sizes"] if one["text"].startswith("46" if unit == "mm" else "1.75"))
                (a, _), (b, _) = one["measures"]["points"]
                self.assertAlmostEqual(abs(a - b), 72 * long, 1, (unit, which))

    def test_the_words_about_the_stock_stand_on_their_sheet(self):
        for name, words in NAMED.items():
            for seed in range(12):
                texts = [t.get("text", "") for t in sheet(name, seed)[0].labels["others"]]
                lines = [line for text in texts for line in ([text] if isinstance(text, str) else text)]
                self.assertTrue(any(words in line for line in lines), (name, seed, lines))


if __name__ == "__main__":
    unittest.main()
