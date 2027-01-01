"""One value with its line, one test (#525, kind B): each case of `values_made.py` is asked alone.

    cargo build --release --example ties --manifest-path slices/07-ties/Cargo.toml
    python3 -I slices/07-ties/sheets/test_values.py              the test, and the table by way
    python3 -I slices/07-ties/sheets/test_values.py --write      writes values.tsv, what each case gives today

`values.tsv` names each case that is not right today. The test is red when a case does worse or is new there, and when one does better,
so that the list is brought up to date by the one who repairs it. Original code, no packages.
"""

import collections
import math
import pathlib
import sys
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import judge  # noqa: E402
import values  # noqa: E402
import values_cut  # noqa: E402
import values_made  # noqa: E402

TODAY = HERE / "values.tsv"


def is_right(case, n):
    """For the n-th number of a case: is a place what it measures?"""
    truth = case.truth
    if "answer" in truth:
        return lambda place: values_cut.is_right(truth["answer"], truth["tips"], place, "")
    sort = case.numbers[n].split()[6]
    if "also" in truth["measures"]:  # a thread belongs to its hole, whichever of the two rounds is named
        return lambda place: "round" in place and math.dist(place["round"][:2], truth["measures"]["circle"][:2]) <= judge.SMALL
    return lambda place: bool(judge.is_at(truth | {"kind": sort}, place))


def seen():
    """[(name, way, verdict)]"""
    cases = list(values_made.cases())
    out = []
    for case, got in zip(cases, values.asked([c.text() for c in cases])):
        own = [values.verdict(got["ties"][n], got["places"], is_right(case, n)) for n in range(len(case.numbers)) if n not in case.beside]
        out.append((case.name, case.way, values.worst(own)))
    return out


def today(rows):
    return [f"{name}\t{verdict}" for name, _, verdict in rows if verdict != "right"]


class OneValueOneTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.rows = seen()
        print("\n".join(values.table([(w, v) for _, w, v in cls.rows], dict.fromkeys(w for _, w, _ in cls.rows), "way")))

    def test_each_case_gives_what_the_list_says(self):
        known = {line for line in TODAY.read_text(encoding="utf-8").splitlines() if line and not line.startswith("#")}
        now = set(today(self.rows))
        self.assertEqual(sorted(now - known), [], "new or changed: look at it, and then --write")
        self.assertEqual(sorted(known - now), [], "better or changed: bring the list up to date with --write")

    def test_each_way_has_at_least_five_cases_and_each_name_is_used_once(self):
        self.assertEqual(len({name for name, *_ in self.rows}), len(self.rows))
        self.assertGreaterEqual(min(collections.Counter(way for _, way, _ in self.rows).values()), 5)


class Cutting(unittest.TestCase):
    """The lines that hang on a value, out of a page that is written here."""

    # Two sizes in a row: 0 to 40 and 40 to 90, and an edge above each end.
    INK = ("S10 1000,5000 5000,5000 S10 5000,5000 10000,5000 S50 1000,1000 1000,4000 S50 5000,1000 5000,4000 S50 10000,1000 10000,4000 "
           "S10 1000,4050 1000,5300 S10 5000,4050 5000,5300 S10 10000,4050 10000,5300 "
           "F 1000,5000 1700,4880 1700,5120 1000,5000 F 5000,5000 4300,4880 4300,5120 5000,5000 "
           "F 5000,5000 5700,4880 5700,5120 5000,5000 F 10000,5000 9300,4880 9300,5120 10000,5000")
    BOX = [25, 42, 35, 48]

    def test_an_arrow_points_from_its_short_side(self):
        tip, way, _ = values_cut.head([(10, 50), (17, 48.8), (17, 51.2), (10, 50)])
        self.assertEqual(tip, (10, 50))
        self.assertAlmostEqual(way[0], -1)
        self.assertIsNone(values_cut.head([(0, 0), (6, 0), (3, 5.2), (0, 0)]))

    def test_a_case_has_its_own_arrows_and_edges_and_is_right_when_both_are_met(self):
        page = values_cut.Page(self.INK)
        self.assertEqual((len(page.heads), page.edge), (4, 0.5))
        tips = [h for h in page.heads if h[0][0] in (10, 50) and h[2][1][0] in (17, 43)]
        text = values_cut.case(page, "line", tips, self.BOX, 0, "40")
        self.assertEqual(text.count("shape "), 2)
        self.assertEqual(text.count(" thick"), 2)
        self.assertIn("number 25.00 42.00 35.00 48.00 0 length 40.0 1 40", text)
        place = {"way": "inside", "tips": [50, 50, 10, 50]}
        ends = [h[0] for h in tips]
        self.assertTrue(values_cut.is_right("line", ends, place, "length"))
        self.assertFalse(values_cut.is_right("line", ends, place | {"tips": [50, 50, 100, 50]}, "length"))

    def test_a_thread_is_right_at_its_hole_and_a_diameter_needs_its_round(self):
        at_tip = {"way": "leader", "tips": [20, 20, 20, 20]}
        self.assertTrue(values_cut.is_right("round", [(20, 20)], at_tip, "thread"))
        self.assertFalse(values_cut.is_right("round", [(20, 20)], at_tip, "diameter"))
        self.assertTrue(values_cut.is_right("round", [(20, 20)], at_tip | {"round": [20, 23, 3]}, "diameter"))

    def test_a_round_in_two_halves_is_one_round(self):
        half = lambda k: [(50 + 10 * math.cos(math.radians(k + 15 * n)), 50 + 10 * math.sin(math.radians(k + 15 * n))) for n in range(13)]
        ink = " ".join("S50 " + " ".join(f"{round(100 * x)},{round(100 * y)}" for x, y in half(k)) for k in (0, 180))
        (middle, r, _, is_whole), = values_cut.Page(ink).rounds
        self.assertLess(math.dist(middle, (50, 50)), 0.05)
        self.assertAlmostEqual(r, 10, 1)
        self.assertTrue(is_whole)

    def test_a_round_of_short_straight_pieces_is_a_round(self):
        at = lambda n: (round(5000 + 800 * math.cos(n * math.pi / 12)), round(5000 + 800 * math.sin(n * math.pi / 12)))
        ink = " ".join(f"S50 {at(n)[0]},{at(n)[1]} {at(n + 1)[0]},{at(n + 1)[1]}" for n in range(24))
        page = values_cut.Page(ink)
        self.assertEqual((len(page.rounds), page.rounds[0][3], page.lines), (1, True, []))

    def test_the_first_statement_of_a_value_is_its_size(self):
        for text, want in (("4-Ø5.5 ↧ 12", ("diameter", 5.5, 4)), ("2 x M6 - 6H", ("thread", 6, 2)), ("25 ¦ +0.1 ¦ 0", ("length", 25, 1)),
                           ("R0.5", ("radius", 0.5, 1)), ("45°±1°", ("angle", 45, 1)), ("4-C1", ("chamfer", 1, 4)), ("+0.05 ⏎ 35 -0.05", ("length", 35, 1))):
            self.assertEqual(values_cut.sort_of(text), want, text)

    def test_a_wrong_place_without_a_doubt_is_wrong_without_a_mark(self):
        sure, marked = ({"place": 0, "doubts": d} for d in ([], ["as-good"]))
        for tie, is_right, want in ((sure, True, "right"), (sure, False, "WRONG"), (marked, True, "right, marked"), (marked, False, "wrong, marked")):
            self.assertEqual(values.verdict(tie, {0: {}}, lambda place: is_right), want)
        self.assertEqual(values.verdict({"place": None, "doubts": ["no-place"]}, {}, None), "asked")
        self.assertEqual(values.verdict({"place": None, "doubts": []}, {}, None), "WRONG")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    if sys.argv[1:] == ["--write"]:
        head = "# What a value with its line gives today where it is not right (#525): its name and the verdict. test_values.py --write makes it.\n"
        TODAY.write_text(head + "\n".join(today(seen())) + "\n", encoding="utf-8")
    else:
        unittest.main()
