"""The sheets of settled.py (#371) without any reader: the same bytes each time, and the truth is what a calculation by hand gives.
python3 tests/sheets/test_settled.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from settled import FORMS, Drawn, parts_of, sheet, sizes_of, words  # noqa: E402

INCH = 25.4
# By hand, in mm: (the drill, the body of each kind of part, how far the hole goes when it goes through).
DRILL = {"half": 0.4219 * INCH, "three-eighths": 0.3125 * INCH, "metric": 10.3}
TURNED = {"inch": math.pi / 4 * (1.5**2 * 0.26 + 0.9**2 * 0.95) * INCH**3, "mm": math.pi / 4 * (38**2 * 7.2 + 24**2 * 18)}
BLOCK = {"inch": 2.5 * 1.5 * 0.26 * INCH**3, "mm": 64 * 38 * 7.2}
STANDS = {"inch": 0.25 * 1.5 * (1.1 - 0.26) * INCH**3, "mm": 6 * 38 * (30 - 7.2)}
LONG = {"inch": {"turned": 1.21 * INCH, "block": 0.26 * INCH}, "mm": {"turned": 25.2, "block": 7.2}}


def by_hand(form):
    body = TURNED[form.unit] if form.body == "turned" else BLOCK[form.unit]
    if form.body == "angle":
        body += STANDS[form.unit]
    deep = LONG[form.unit]["turned" if form.body == "turned" else "block"]
    return body - math.pi / 4 * DRILL[form.kind] ** 2 * deep


class Settled(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in FORMS:
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_the_volume_of_a_hole_that_goes_through_is_the_one_by_hand(self):
        """Also where the lines show a floor: the note counts."""
        tried = [name for name, form in FORMS.items() if form.through]
        self.assertGreater(len(tried), 100)
        for name in tried:
            self.assertAlmostEqual(sheet(name)[1]["volume_mm3"] / by_hand(FORMS[name]), 1, 6, name)

    def test_what_is_not_as_the_note_says_has_to_be_marked(self):
        for name, form in FORMS.items():
            if form.off or form.lines == "floor":
                self.assertIn("must_ask", sheet(name)[1], name)

    def test_the_notes_are_those_of_the_issue(self):
        said = {words(form) for form in FORMS.values()}
        self.assertLessEqual({"1/2-13 UNC THRU ALL\n1/2-13", "3/8-16 UNC THRU ALL", "M12X1.75\nM12X1.75 THRU ALL"}, said)

    def test_the_lines_of_the_hole_end_where_the_form_says(self):
        for name, form in FORMS.items():
            if form.through:
                hole = Drawn(form)
                left = hole.mouth - hole.drilled
                self.assertTrue({"stop": 0 < left < 0.3, "floor": left > 0.05}.get(form.lines, left == 0), f"{name}: {left}")

    def test_a_size_that_is_not_in_scale_is_drawn_at_its_lower_limit(self):
        for name, form in FORMS.items():
            drawn, true = (sizes_of(form, d) for d in (True, False))
            self.assertEqual(drawn != true, form.off, name)
            said = [one.said for one in parts_of(form)[0].sizes if getattr(one, "said", None) is not None]
            self.assertEqual(len(said), 1, name)


if __name__ == "__main__":
    unittest.main()
