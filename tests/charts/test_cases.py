"""Tests of the table of cases (#301) without the reader: how a line is read, that each case draws what its line says, and what the judge says of
wrong answers. Run: python3 tests/charts/test_cases.py. Original code, no packages.
"""

import pathlib
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import known_cases  # noqa: E402
import single  # noqa: E402
import verdict  # noqa: E402
from faces import REAL  # noqa: E402
from run_cases import chosen, jobs, kind_of, name_of  # noqa: E402
from table import cases, parts_of, read_answer, settings, ways, write_answer, written  # noqa: E402

TABLE = single.table()
ALL = [case for some in TABLE.values() for case in some]
SHAPES = [case for case in ALL if kind_of(case) == "shape"]
DRAWN = {case.name: single.alone(case) for case in ALL}


def written_as(text):
    """The cases of a folder with this one file."""
    with tempfile.TemporaryDirectory() as folder:
        (pathlib.Path(folder) / "x.txt").write_text(text, encoding="utf-8")
        return cases(pathlib.Path(folder)), ways(pathlib.Path(folder))


class Table(unittest.TestCase):
    def test_a_line_is_a_case(self):
        some, of = written_as("# words\n#: 1. A way = a-*\na-b | shows | mm | bar 40 say=40 | length 40\n")
        self.assertEqual([(c.name, c.how, c.answers) for c in some["x"]], [("a-b", ("bar", "40 say=40"), [{"kind": "length", "count": 1, "value": 40.0}])])
        self.assertEqual(of, {"1. A way": ["a-b"]})

    def test_a_faulty_line_is_refused(self):
        line = "a | b | mm | bar 1 say=1 | none\n"
        for bad in ("a | b | mm | bar\n", line + line, line.replace("a |", "A b |", 1), "#: 1. A way = nothing-*\n" + line):
            self.assertRaises(ValueError, written_as, bad)

    def test_answers_and_words_come_back_as_they_were(self):
        for case in ALL:
            for answer in case.answer.split(" ; ") if kind_of(case) != "tolerance" else ():
                self.assertEqual(write_answer(read_answer(answer)), answer, case.name)
            if kind_of(case) == "text":
                words = case.how[1].partition(": ")[2]
                self.assertEqual(written(parts_of(words)), words)

    def test_settings(self):
        self.assertEqual(settings("40 1.5 text=over bent=1,2 whole=yes font=Old_Standard say=a = b"), ([40, 1.5], {"text": "over", "bent": (1, 2), "whole": True, "font": "Old Standard"}, "a = b"))

    def test_each_way_has_a_case_and_the_most_frequent_have_five(self):
        frequent = {way: some for way, some in ways().items() if way.startswith("Frequent ")}
        self.assertEqual(len(frequent), 15)
        for way, some in frequent.items():
            self.assertGreaterEqual(len(some), 5, way)
            mine = [c for c in ALL if c.name in some]
            self.assertGreaterEqual(len({settings(c.how[1])[1].get("font", single.FONT) for c in mine}), 3, way)


class Drawings(unittest.TestCase):
    def test_a_drawing_shows_what_its_line_says(self):
        case = next(c for c in SHAPES if c.name == "length-unit-cm")
        wrong = type(case)(**{**vars(case), "answer": "length 38"})
        self.assertRaises(ValueError, single.alone, wrong)

    def test_all_words_stand_on_the_page(self):
        for name, (_, labels) in DRAWN.items():
            page = labels.get("page")  # a tolerance sheet has its own tests
            for z in labels.get("sizes", []) + labels.get("others", []) + labels.get("texts", []):
                a, b, c, d = z["box"]
                self.assertTrue(0 <= a < c <= page["width"] and 0 <= b < d <= page["height"], (name, z))

    def test_a_shape_stands_alone_and_has_its_answer(self):
        for case in SHAPES:
            labels = DRAWN[case.name][1]
            self.assertEqual((len(labels["views"]), labels["answer"]), (1, case.answer))

    def test_each_box_of_the_tolerance_sheets_is_a_case(self):
        some = [case for case in ALL if kind_of(case) == "tolerance"]
        boxes = {(name, letter) for name, sheet in single.tolerance_sheets().items() for letter, _ in zip("ABCDEFGHIJKL", sheet.boxes)}
        self.assertEqual({(sheet.name.split("-")[0], number[0]) for sheet, _, number in map(single.its_box, some)}, boxes)
        wrong = type(some[0])(**{**vars(some[0]), "answer": "length 1.5"})
        self.assertRaises(ValueError, single.alone, wrong)

    def test_a_large_sheet_has_the_same_sizes_as_its_cases(self):
        for family, some in TABLE.items():
            if kind_of(some[0]) != "shape":
                continue
            for n, mine in enumerate(single.sheets(some)):
                labels = single.together(mine, family, str(n + 1)).labels
                for i, case in enumerate(mine):
                    on = [(z["text"], write_answer(z)) for z in labels["sizes"] if z["view"] == i]
                    self.assertEqual(on, [(z["text"], write_answer(z)) for z in DRAWN[case.name][1]["sizes"]], case.name)
                    left, top, right, bottom = labels["views"][i]["box"]
                    for z in (z for z in labels["sizes"] if z["view"] == i):
                        a, b, c, d = z["box"]
                        self.assertTrue(left < a < c < right and top < b < d < bottom, (case.name, z["text"]))

    def test_same_case_same_bytes(self):
        for name in ("lettering-dirt-forty-dots", "limits-row-with-dash", "leader-dia-flat-narrow"):
            self.assertEqual(single.alone(next(c for c in ALL if c.name == name))[0], DRAWN[name][0])


class Choice(unittest.TestCase):
    def test_by_name_by_star_by_family_and_by_typeface(self):
        self.assertEqual([c.name for some in chosen(["length-unit-cm"])[0].values() for c in some], ["length-unit-cm"])
        self.assertEqual(set(chosen(["b4-holes"])[0]), {"b4-holes"})
        self.assertGreater(len(chosen(["text-sign-*"])[0]["a-text"]), 5)
        self.assertEqual(chosen(["text-sign-*@courier-prime"])[1], ["Courier Prime"])
        self.assertEqual(chosen(["no-such-case"])[0], {})

    def test_each_name_is_there_once(self):
        some = [name_of(*job) for job in jobs(TABLE, list(REAL))]
        self.assertEqual(len(some), len(set(some)))


class Verdict(unittest.TestCase):
    WANT, SIZE = {"text": "40"}, "length 40"

    def word(self, *rows):
        return verdict.one_word([(state, self.WANT if want else None, "why", marked, tied) for state, want, marked, tied in rows])[0]

    def test_the_worst_size_counts(self):
        good = ("right", True, False, True)
        self.assertEqual(self.word(good), "right")
        self.assertEqual(self.word(good, ("marked", True, True, True)), "marked")
        self.assertEqual(self.word(good, ("missed", True, False, None)), "missed")
        self.assertEqual(self.word(good, ("missed", True, True, None)), "asked")
        self.assertEqual(self.word(good, ("invented", False, True, None)), "asked")
        self.assertEqual(self.word(good, ("invented", False, False, None), ("missed", True, False, None)), "wrong")
        self.assertEqual(self.word(("right", True, False, False)), "right" + verdict.AWAY)

    def test_a_size_that_is_only_told_as_a_note_is_missed(self):
        row = lambda reason, marked: verdict.one_word([("wrong", self.WANT, reason, marked, None)])[0]
        self.assertEqual([row("a note: 40", False), row("a note: 40", True), row("value 4", False)], ["missed", "asked", "wrong"])

    def test_worse_and_better_both_show(self):
        known, right, missed = {"a": ("missed", "right", "x")}, verdict_of("right"), verdict_of("missed")
        self.assertEqual(known_cases.against(known, {"a": missed, "b": right}, {"a": right}), [])
        self.assertEqual(len(known_cases.against(known, {"a": right, "b": missed}, {"a": missed})), 3)

    def test_the_known_list_names_only_cases_that_are_there(self):
        names = {name_of(*job) for job in jobs(TABLE, list(REAL))} | {c.name for c in ALL}
        for name, (_, _, why) in known_cases.read_known().items():
            self.assertIn(name, names)
            self.assertTrue(why, name)

    def test_a_size_with_its_own_unit_counts_in_it(self):
        """`unit`: what the reader says of the sheet. 20 mm are 20 only where that is mm, or where it is open."""
        def value(text, number, unit, of="inch"):
            size = {"kind": "length", "text": text, "value": number, "tolerance": [0.1, -0.1]}
            return round(verdict.in_unit_of({"unit": of}, {"unit": unit, "sizes": [size]})[0]["value"], 4)
        self.assertEqual(value("20 mm", 20, None), 0.7874)
        self.assertEqual(value("20 mm", 20, "mm"), 0.7874)
        self.assertEqual(value("20 mm", 20, "inch"), 20)  # built as 20 inches: that stays wrong
        self.assertEqual(value("20 mm", 0.7874, "inch"), 0.7874)
        self.assertEqual(value("1.375 IN", 1.375, None, "mm"), 34.925)
        self.assertEqual(value("1.500", 1.5, "mm"), 1.5)


def verdict_of(state):
    from run_cases import Got  # noqa: PLC0415
    return Got(state, "")


if __name__ == "__main__":
    unittest.main()
