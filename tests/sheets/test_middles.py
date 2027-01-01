"""The sheets of middles.py (#383) without any reader: the truth against arithmetic by hand, and each sheet is what its form says.
python3 tests/sheets/test_middles.py. Original code."""

import math
import pathlib
import sys
import unittest
from types import SimpleNamespace

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from make import clear  # noqa: E402
from middles import FORMS, LITTLE, Plate, sheet  # noqa: E402
from more_parts import PARTS  # noqa: E402
from styles import Luck, looks  # noqa: E402
from unfit import length, missing  # noqa: E402

SEEDS = range(4)
STEPPED = "half-sizes", "between-steps"


def plate(form, seed):
    """As made() has it: the look is taken before the plate."""
    luck = Luck(f"middles/{form}/{seed}")
    looks("tidy", luck)
    return Plate("inch" if seed % 2 else "mm", luck, seed)


def by_hand(form, p):
    """The volume, and the holes as (from the left, from the front, diameter), in the unit of the plate, when nothing is off."""
    small, large, x, y = p.small, p.large, p.long / 2, p.deep / 2
    pair = [(x - p.b, p.c, small), (x + p.b, p.c, small)]
    holes = {
        "one-line": [(x - p.a, p.c, small), (x + p.b, p.e, large)],
        "two-lines": [(x - p.a, y - p.c, small), (x + p.b, y + p.f, large)],
        "in-middle": [(x, y, large)],
        "on-line": [(x, p.c, large), (x + p.b, p.deep - p.c, small)],
        "to-edge": [(x - p.a, p.c, small)],
        "half-holes": pair, "plain-notes": pair, "half": pair, "between": pair,
        "between-four": [(x + u, y + v, small) for u in (-p.b, p.b) for v in (-p.e, p.e)],
    }.get(form, [])
    if form.startswith(("said-", "note-")):
        holes = [(x - p.b - LITTLE[p.unit], p.c, small), pair[1]]
    volume = p.long * p.deep * p.high - sum(math.pi / 4 * d**2 * p.high for *_, d in holes)
    return volume + (2 * p.b * p.high * p.deep if form in STEPPED else 0), holes


class Middles(unittest.TestCase):
    def each(self):
        return [(form, seed, *sheet(form, seed)) for form in FORMS for seed in SEEDS]

    def test_the_truth_is_that_of_school_arithmetic(self):
        for form, seed, _, truth in self.each():
            p, mm, plain = plate(form, seed), 25.4 if seed % 2 else 1.0, form.removeprefix("off-")
            volume, holes = by_hand(plain, p)
            less = p.off * p.high * p.deep if form == "off-half-sizes" else 0
            self.assertAlmostEqual(truth["volume_mm3"], (volume - less) * mm**3, 3, (form, seed))
            for right, n in zip(truth["box_mm"], (p.long, p.deep, p.high * (2 if plain in STEPPED else 1))):
                self.assertAlmostEqual(right, n * mm, 6)
            found = sorted((*h["from"][:2], h["diameter"]) for h in truth["holes_mm"])
            holes = sorted((x * mm, y * mm, d * mm) for x, y, d in holes)
            self.assertEqual((len(found), bool(found)), (len(holes), plain not in STEPPED), form)
            off = max((abs(a - b) for one, two in zip(found, holes) for a, b in zip(one, two)), default=0)
            self.assertAlmostEqual(off, p.off * mm if form != plain and found else 0, 6, (form, seed))

    def test_each_number_on_the_sheet_is_the_whole_number(self):
        """One that a sheet rounds would make another part than the truth."""
        for form, seed, s, _ in self.each():
            for one in s.labels["sizes"]:
                self.assertAlmostEqual(one["value"], round(one["value"], 3), 9, (form, seed, one["text"]))

    def test_the_same_seed_gives_the_same_bytes_and_nothing_stands_upon_another_thing(self):
        for form, seed, s, _ in self.each():
            self.assertEqual(s.pdf(), sheet(form, seed)[0].pdf())
            self.assertTrue(clear(s.labels), (form, seed))

    def test_a_counterexample_must_ask_and_only_that(self):
        for form, _, _, truth in self.each():
            self.assertEqual("must_ask" in truth, form.startswith(("off-", "note-")))

    def test_a_missing_length_that_a_middle_line_gives(self):
        """Of the clamp one of the lengths from left to right or from front to back, and nothing else of any part (unfit.py)."""
        for name, make in PARTS.items():
            part, free = make(), set()
            for i in range(len(part.sizes)):
                luck = SimpleNamespace(chance=SimpleNamespace(random=lambda i=i: (i + 0.5) / len(part.sizes)))
                left, must_ask = missing(part, luck)
                self.assertEqual(left.sizes, part.sizes[:i] + part.sizes[i + 1:])
                if must_ask is None:
                    free.add(length(part.sizes[i]))
            self.assertEqual(free, {10, 15, 30, 36, 52, 72} if name == "clamp" else set(), name)


if __name__ == "__main__":
    unittest.main()
