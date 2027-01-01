"""The sheets of tongues.py (#495) without any reader: the same bytes each time, no words upon others, one part in all languages, the
volume by hand, and the kept sheets are those that it makes. python3 tests/sheets/test_tongues.py. Original code."""

import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from make import clear  # noqa: E402
from tongues import FORMS, LANGUAGES, SIGNS, is_sign, sheet  # noqa: E402

WHATS = dict.fromkeys(name.rsplit("-", 1)[0] for name in FORMS)


class Tongues(unittest.TestCase):
    def test_the_same_seed_gives_the_same_bytes(self):
        for name in ("bore-words-zh", "both-faces-de", "through-en"):
            self.assertEqual(sheet(name, 1)[0].pdf(), sheet(name, 1)[0].pdf(), name)

    def test_nothing_stands_upon_another_thing_or_beside_the_paper(self):
        for name in FORMS:
            s = sheet(name)[0]
            self.assertTrue(clear(s.labels), name)
            for one in s.labels["sizes"]:
                left, top, right, bottom = one["box"]
                self.assertTrue(0 < left and 0 < top and right < s.width and bottom < s.height, (name, one["text"]))

    def test_each_language_has_the_same_part(self):
        for what in WHATS:
            first, *others = [{k: v for k, v in sheet(f"{what}-{tongue}")[1].items() if k != "must_ask"} for tongue in LANGUAGES]
            for one in others:
                self.assertEqual(one, first, what)

    def test_the_volume_by_hand(self):
        block, disc = 70 * 45 * 30, lambda d, high: math.pi / 4 * d * d * high
        for name, gone in {
            "four-zh": 4 * disc(6.6, 30),
            "blind-de": disc(6.6, 12),
            "bore-words-zh": disc(11, 6) + disc(6.6, 24),
            # A countersink of 90 degrees from 6.6 to 12.6 is 3 deep.
            "sink-de": math.pi / 12 * 3 * (12.6**2 + 12.6 * 6.6 + 6.6**2) + disc(6.6, 27),
            "both-faces-zh": 2 * (disc(11, 6) + disc(6.6, 21.5) + disc(13, 2.5)),
        }.items():
            self.assertAlmostEqual(sheet(name)[1]["volume_mm3"], block - gone, 2, name)

    def test_the_font_has_each_sign(self):
        for name, form in FORMS.items():
            far = [c for c in form.about if ord(c) > 0x3000 and not is_sign(c)]
            self.assertEqual(far, [], name)
        self.assertEqual(len(set(SIGNS)), len(SIGNS))

    def test_the_kept_sheets_are_these(self):
        for what in ("bore-words", "both-faces"):
            for tongue in LANGUAGES:
                kept = HERE.parent / f"tongues/{what}-{tongue}.pdf"
                self.assertEqual(kept.read_bytes(), sheet(f"{what}-{tongue}")[0].pdf(), kept.name)

    def test_what_is_not_sure_says_so(self):
        for name in FORMS:
            unsure = name.rsplit("-", 1)[0] in ("unknown-word", "not-through", "to-the-pocket")
            self.assertEqual("must_ask" in sheet(name)[1], unsure, name)


if __name__ == "__main__":
    unittest.main()
