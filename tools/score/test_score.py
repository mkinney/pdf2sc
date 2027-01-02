"""The judges of the scoreboard judge right, and its table adds up (#301). Needs no built tool. Original code, no packages.

    python3 -I tools/score/test_score.py
"""

import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import board  # noqa: E402
import cases  # noqa: E402
import kinds  # noqa: E402
import shapes  # noqa: E402
import worth  # noqa: E402

RIGHT, MARKED, ASKED, WRONG, SILENT = cases.STATES


def part(**more):
    """A plate 60 x 5 x 30 with a hole of 8 through it at 20, 10."""
    return {"kind": "flat", "long": [60, 5, 30], "volume": 8748.7, "middle": [30.2, 2.5, 15.1],
            "holes": [{"axis": 1, "at": [20, 10], "wide": 8, "reach": [0, 5]}], "check": False, "asked": [], **more}


TRUTH = {"box_mm": [60, 5, 30], "volume_mm3": 8748.7, "center_of_mass_mm": [30.2, 2.5, 15.1],
         "holes_mm": [{"diameter": 8, "from": [20, 0, 10], "to": [20, 5, 10]}]}


class Cases(unittest.TestCase):
    def test_an_answer_is_right_sure_or_with_a_mark(self):
        self.assertEqual(cases.judged("= box 60 30 5", ["box 60 30 5"]), RIGHT)
        self.assertEqual(cases.judged("= box 60 30 5", ["box 60 30 5", "marked the height"]), MARKED)

    def test_another_answer_is_wrong_and_without_a_mark_it_is_the_worst(self):
        self.assertEqual(cases.judged("= box 60 30 5", ["box 60 30 6"]), SILENT)
        self.assertEqual(cases.judged("= box 60 30 5", ["box 60 30 6", "marked the height"]), WRONG)

    def test_a_question_is_asked_and_right_only_where_nobody_can_know(self):
        self.assertEqual(cases.judged("= box 60 30 5", ["asked how thick"]), ASKED)
        self.assertEqual(cases.judged("= asked", ["asked how thick"]), RIGHT)
        self.assertEqual(cases.judged("= asked", ["box 60 30 5", "marked the height"]), MARKED)
        self.assertEqual(cases.judged("= asked", ["box 60 30 5"]), SILENT)

    def test_one_thing_too_many_or_too_few_is_wrong(self):
        two = "= view 0 0 9 9 front\n= view 20 0 29 9 right"
        self.assertEqual(cases.judged(two, ["view 0 0 9 9 front"]), SILENT)
        self.assertEqual(cases.judged("= view 0 0 9 9 front", ["view 0 0 9 9 front", "view 20 0 29 9 right"]), SILENT)
        self.assertEqual(cases.judged("= none hole", ["volume 9000", "hole 8 y 20 10"]), SILENT)
        self.assertEqual(cases.judged("= none hole", ["volume 9000"]), RIGHT)

    def test_the_worst_thing_in_a_case_decides(self):
        case = "= tie 60 100 290 160 290\n= tie 8 160 290 168 290"
        right, other, open_ = "tie 60 100 290 160 290", "tie 60 168 290 228 290", "asked where 8 belongs"
        self.assertEqual(cases.judged(case, [right, open_]), ASKED)
        self.assertEqual(cases.judged(case, [right, "marked 60: [OnlyFits]", open_]), ASKED)
        self.assertEqual(cases.judged(case, [other, open_]), SILENT)
        self.assertEqual(cases.judged(case, [open_, other, "marked 60: [OnlyFits]"]), WRONG)
        self.assertEqual(cases.judged(case, [open_]), SILENT, "nothing says that the 60 is lost")
        self.assertEqual(cases.judged("= unit mm\n= scale 2", ["unit ?", "scale 3"]), SILENT)
        self.assertEqual(cases.judged("= unit mm\n= scale 2", ["unit ?", "scale 2"]), ASKED)
        self.assertEqual(cases.judged("= box 60 30 5", ["box 60 30 6", "asked how thick"]), SILENT)
        self.assertEqual(cases.judged("= box 60 30 5", ["box 60 30 5", "asked how thick"]), ASKED)

    def test_a_mark_at_another_tie_unit_or_scale_is_none(self):
        case = "= tie 60 100 290 160 290\n= tie 8 160 290 168 290"
        wrong, right = "tie 60 168 290 228 290", "tie 8 160 290 168 290"
        self.assertEqual(cases.judged(case, [wrong, right, "marked 8: [OnlyFits]"]), SILENT)
        self.assertEqual(cases.judged(case, [wrong, "marked 60: [OnlyFits]", right]), WRONG)
        self.assertEqual(cases.judged("= scale 2", ["unit mm", "marked the unit is a guess", "scale 3"]), SILENT)
        self.assertEqual(cases.judged("= scale 2", ["unit mm", "scale 3", "marked the scale"]), WRONG)

    def test_two_equal_lines_need_two_answers(self):
        self.assertEqual(cases.judged("= deep 8 12\n= deep 8 12", ["deep 8 12"]), SILENT)

    def test_a_line_can_be_named_from_either_end(self):
        self.assertTrue(cases.same("line 0 0 50 0 1 none", "line 50 0 0 0 1 none"))
        self.assertTrue(cases.same("tie 60 0 0 50 0", "tie 60 50 0 0 0"))
        self.assertFalse(cases.same("line 0 0 50 0 1 none", "line 0 0 50 9 1 none"))

    def test_a_place_too_many_is_no_fault_and_a_lost_one_is_asked(self):
        self.assertEqual(cases.judged("= length 0 0 50 0", ["length 0 0 50 0", "round 9 9 5"]), RIGHT)
        self.assertEqual(cases.judged("= length 0 0 50 0", []), ASKED)
        self.assertEqual(cases.judged("= none length", ["length 0 0 50 0"]), SILENT)
        self.assertEqual(cases.judged("= none round\n= length 0 0 50 0", ["round 9 9 5"]), SILENT)

    def test_a_round_that_is_drawn_is_no_place(self):
        drawn = "= round 300 200 50 360 none"
        self.assertEqual(cases.judged(drawn, ["filled 0"]), SILENT)
        self.assertEqual(cases.judged(drawn, ["round 300 200 50 360 none", "round 9 9 5 360 none"]), SILENT)

    def test_a_line_of_a_size_is_one_of_three_kinds(self):
        self.assertEqual(cases.judged("= kind 9 9 leader", ["kind 9 9 size"]), RIGHT)
        self.assertEqual(cases.judged("= kind 9 9 cutting", ["kind 9 9 size"]), SILENT)
        self.assertEqual(cases.judged("= kind 9 9 hidden", ["kind 9 9 thin"]), SILENT)
        self.assertEqual(cases.judged("= asked", ["kind 9 9 hidden"]), SILENT)

    def test_each_kind_of_line_has_cases(self):
        found = [kinds.kind_of(name) for _, name, _ in cases.found()]
        self.assertEqual(kinds.kind_of("use-long-break"), (kinds.USED, "long-break"))
        self.assertIsNone(kinds.kind_of("chain"))
        for kind in kinds.KINDS:
            self.assertTrue(any(f and f[1] == kind for f in found), kind)
        for _, name, _ in cases.found():
            if name.split("-")[0] in kinds.SEEN + kinds.USED:
                self.assertIsNotNone(kinds.kind_of(name), name)

    def test_each_shape_has_cases(self):
        names = [name for _, name, _ in cases.found()]
        self.assertEqual(shapes.shape_of("shape-keyslot-mm"), "keyslot")
        self.assertIsNone(shapes.shape_of("slot"))
        for shape in shapes.SHAPES:
            self.assertTrue(any(shapes.shape_of(n) == shape for n in names), shape)
        for name in names:
            if name.split("-")[0] in ("shape", "near"):
                self.assertIsNotNone(shapes.shape_of(name), name)
        row = shapes.table([("10-features", "shape-keyslot-mm", ASKED, ["asked no place: the front view"])])[2]
        self.assertEqual(row, "| Key slot in a shaft, open at its end | 1 | 0 | 0 | 1 | 0 | 0 | no place |")

    def test_limits_are_a_part_of_the_answer(self):
        self.assertEqual(cases.judged("= limits 8 0.05 0", ["limits 8 +0.05 0"]), RIGHT)
        self.assertEqual(cases.judged("= limits 8 0.05 0", ["volume 9000"]), SILENT)

    def test_the_report(self):
        case = "= name check\n= row 60\n= no row 80"
        self.assertEqual(cases.judged(case, ["name check", "row Check 60 mm"]), RIGHT)
        self.assertEqual(cases.judged(case, ["name plain", "row Check 60 mm"]), SILENT)
        self.assertEqual(cases.judged(case, ["name check", "row all is well"]), SILENT)
        self.assertEqual(cases.judged(case, ["name check", "row Check 60 mm and 80 mm"]), SILENT)
        self.assertEqual(cases.judged(case, ["name none", "row 60 mm"]), ASKED)
        self.assertEqual(cases.judged("= name plain", ["name check"]), MARKED)
        self.assertEqual(cases.judged("= name none", ["name plain"]), SILENT)

    def test_each_case_says_what_it_tries_and_what_is_right(self):
        names = []
        for folder, name, text in cases.found():
            names.append(name)
            with self.subTest(case=f"{folder}/{name}"):
                self.assertTrue(text.startswith("# "), "its first line says in words what it tries")
                self.assertIn("\n= ", text)
                self.assertLess(len(text.splitlines()), 45, "a person reads it in ten seconds")
        self.assertGreater(len(names), 250)


class Parts(unittest.TestCase):
    def test_the_part_may_stand_another_way(self):
        self.assertTrue(worth.is_the_part(part(), TRUTH))
        turned = part(long=[5, 60, 30], middle=[2.5, 29.8, 15.1], holes=[{"axis": 0, "at": [40, 10], "wide": 8, "reach": [0, 5]}])
        self.assertTrue(worth.is_the_part(turned, TRUTH))

    def test_another_hole_volume_or_length_is_another_part(self):
        for more in ({"holes": [{"axis": 1, "at": [21, 10], "wide": 8, "reach": [0, 5]}]}, {"holes": []}, {"volume": 8700}, {"long": [61, 5, 30]}):
            self.assertFalse(worth.is_the_part(part(**more), TRUTH), more)

    def test_how_a_sheet_ended(self):
        self.assertEqual(worth.state(part(), TRUTH), RIGHT)
        self.assertEqual(worth.state(part(check=True), TRUTH), MARKED)
        self.assertEqual(worth.state(part(check=True, volume=1), TRUTH), WRONG)
        self.assertEqual(worth.state(part(volume=1), TRUTH), SILENT)
        self.assertEqual(worth.state({"rule": "a place without a size"}, TRUTH), ASKED)

    def test_a_pair_gains_what_each_of_the_two_gains(self):
        found = worth.Worth.__new__(worth.Worth)
        found.right = {(): {"a"}, ("5",): {"b"}, ("8",): {"a", "c"}, ("5", "8"): {"d"}}
        self.assertEqual((found.gained(("5",)), found.gained(("8",)), found.gained(("5", "8"))), (1, 1, 3))
        self.assertEqual(found.lost(("5",)), 1)


class Board(unittest.TestCase):
    def test_the_sums_of_the_lists_are_read(self):
        self.assertEqual(board.of_letters("| all | 141 | 46 | 126 | 39 | 2 | 1 |"), [141, 46, 3, 126, 39])
        self.assertEqual(board.of_meaning("| all | 6236 | 5549 (89 %) | 444 | 197 | 46 | 0 |"), [5549, 444, 243, 0, 0])
        self.assertEqual(board.of_ties("all     1932    79   571   1   0    0  2583"), [1932, 79, 571, 1, 0])
        out = "features: 344 right, 106 right, marked, 20 asked, 26 wrong, marked, of 496\ndepth: 3 right, 2 WRONG WITHOUT A MARK, 33 -, of 38"
        self.assertEqual(board.of_depth("features")(out), [344, 106, 20, 26, 0])
        self.assertEqual(board.of_depth("depth")(out), [3, 0, 0, 0, 2])
        self.assertEqual(board.of_check("| a hole moved | 300 | 1 | 2 | 3 | 247 | 46 | 1 |\n| mirrored | 1 | 1 | 0 | 0 | 0 | 0 | 0 |"), [2, 2, 250, 46, 1])

    def test_the_table_has_a_row_for_each_slice_and_shows_what_is_worst(self):
        rows = board.small_table({"5": [3, 0, 0, 0, 2]}, {"5": 4})
        self.assertEqual(len(rows), 2 + 13)
        self.assertIn("| 5 | 3 | 0 | 0 | 0 | **2** | 4 |", rows[6])


if __name__ == "__main__":
    unittest.main()
