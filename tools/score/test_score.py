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
        self.assertEqual(cases.judged("= box 60 30 5", ["box 60 30 6", "marked Check 6 mm: is it how thick the plate is?"]), WRONG)

    def test_a_question_is_asked_and_right_only_where_nobody_can_know(self):
        self.assertEqual(cases.judged("= box 60 30 5", ["asked how thick"]), ASKED)
        self.assertEqual(cases.judged("= asked box 60 30 ?", ["asked how thick"]), RIGHT)
        self.assertEqual(cases.judged("= asked box 60 30 ?", ["box 60 30 5", "marked Check 5 mm: is it how thick the plate is?"]), MARKED)
        self.assertEqual(cases.judged("= asked box 60 30 ?", ["box 60 30 5"]), SILENT)
        with self.assertRaises(ValueError):
            cases.judged("= asked", ["asked how thick"])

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

    def test_a_mark_elsewhere_is_none_at_what_is_open(self):
        unit, other = "marked the unit is a guess", ["scale 2", "marked the scale", "projection ?"]
        self.assertEqual(cases.judged("= asked unit", ["unit mm", *other]), SILENT)
        self.assertEqual(cases.judged("= asked unit", ["unit mm", unit, *other]), MARKED)
        self.assertEqual(cases.judged("= asked scale", ["unit mm", unit, "scale 2"]), SILENT)
        self.assertEqual(cases.judged("= asked tie 35", ["tie 35 0 0 9 0", "tie 8 0 9 9 9", "marked 8: [OnlyFits]"]), SILENT)
        self.assertEqual(cases.judged("= asked tie 35", ["asked where 8 belongs"]), SILENT, "the 35 is lost")
        place, through = "marked Check Ø8 mm: is it in the middle?", "marked Check Ø8 mm: does it go through?"
        self.assertEqual(cases.judged("= asked hole 8 y", ["hole 8 y 30 15", place]), MARKED)
        self.assertEqual(cases.judged("= asked hole 8 y", ["hole 8 y 30 15", through]), SILENT)
        self.assertEqual(cases.judged("= asked hole 8 y", ["volume 9000", "marked Check 5 mm: is it how thick the plate is?"]), SILENT)
        self.assertEqual(cases.judged("= asked deep 8", ["deep 8 through", through]), MARKED)
        self.assertEqual(cases.judged("= asked deep 8", ["deep 8 through", place]), SILENT)

    def test_a_question_of_one_thing_is_right_where_that_is_open(self):
        self.assertEqual(cases.judged("= asked projection", ["projection ?"]), RIGHT)
        self.assertEqual(cases.judged("= asked scale", ["unit mm", "scale ?"]), RIGHT)
        self.assertEqual(cases.judged("= asked unit", ["unit mm", "scale ?", "projection ?"]), SILENT)

    def test_a_mark_covers_only_what_it_names(self):
        several = "marked several parts"
        self.assertEqual(cases.judged("= projection third", ["projection first", several]), SILENT)
        self.assertEqual(cases.judged("= projection third", ["projection first", "marked the projection is a guess"]), WRONG)
        thick, through = "marked Check 5 mm: is it how thick the plate is?", "marked Check Ø8 mm: does it go through?"
        self.assertEqual(cases.judged("= box 60 30 5", ["box 65 30 5", thick]), SILENT)
        self.assertEqual(cases.judged("= hole 8 y 20 10", ["hole 8 y 25 10", through]), SILENT)
        self.assertEqual(cases.judged("= hole 8 y 20 10", ["hole 8 y 25 10", "marked Check 25 mm: measured from the left edge"]), WRONG)
        far = ["hole 8 y 41 10", "long 60 5 30", "marked Check 19 mm: measured from the right edge of the front view"]
        self.assertEqual(cases.judged("= hole 8 y 20 10", far), WRONG)
        self.assertEqual(cases.judged("= deep 8 12", ["deep 8 through", through]), WRONG)
        self.assertEqual(cases.judged("= deep 8 12\n= deep 6 9", ["deep 8 12", "deep 6 through", through]), SILENT)
        self.assertEqual(cases.judged("= check differs", ["check fits", thick]), SILENT)
        self.assertEqual(cases.judged("= check differs", ["check fits", f"{thick} | It was not drawn again and held against the sheet"]), WRONG)
        self.assertEqual(cases.judged("= row 60", ["row all is well", several]), SILENT)

    def test_a_mark_at_the_projection_names_only_the_side_of_a_view(self):
        guess, doubt = "marked Assumed: first-angle projection, which the drawing does not say", "marked Are all views of one part? That is not sure"
        front, upper = "view 100 120 220 180 front", "view 100 200 220 260 above"
        case = f"= {front}\n= {upper}"
        halves = [front, "view 100 200 220 226 above", "view 100 234 220 260 -"]
        self.assertEqual(cases.judged(case, [*halves, guess]), SILENT)
        self.assertEqual(cases.judged(case, [*halves, doubt]), WRONG)
        self.assertEqual(cases.judged(f"= {front}", [front, upper, guess]), SILENT, "a view too many")
        self.assertEqual(cases.judged(case, [front, "view 100 200 220 240 above", guess]), SILENT, "another outline")
        self.assertEqual(cases.judged(case, [front, "view 100 200 220 260 below", guess]), WRONG)
        self.assertEqual(cases.judged(case, [front, "view 100 200 220 260 below"]), SILENT)
        for two in (case, f"= {upper}\n= {front}"):  # each stands for the one with its outline, and not for the one with its side
            swapped = [front.replace("front", "above"), upper.replace("above", "front")]
            self.assertEqual(cases.judged(two, [*swapped, guess]), WRONG)
            self.assertEqual(cases.judged(two, [*swapped[::-1], guess]), WRONG)

    def test_what_is_open_stands_beside_what_is_known(self):
        case, good = "= tie 60 0 0 60 0\n= asked tie 35", "tie 60 0 0 60 0"
        guess = ["tie 35 0 9 35 9", "marked 35: [OnlyFits]"]
        self.assertEqual(cases.judged(case, [good, *guess]), MARKED)
        self.assertEqual(cases.judged(case, [good, "asked where 35 belongs"]), RIGHT)
        self.assertEqual(cases.judged(case, [good, guess[0]]), SILENT, "a guess without a mark")
        self.assertEqual(cases.judged(case, ["tie 60 9 9 69 9", *guess]), SILENT, "the known one is wrong")
        self.assertEqual(cases.judged(case, guess), SILENT, "the known one is lost")
        self.assertEqual(cases.judged(case, [good, *guess, "tie 8 0 0 8 0"]), SILENT, "one that the case has not")
        known, place = "hole 6 y 15 10", "marked Check Ø10 mm: is it in the middle?"
        case = f"= {known}\n= asked hole 10 y"
        self.assertEqual(cases.judged(case, [known, "hole 10 y 41 18", place]), MARKED)
        self.assertEqual(cases.judged(case, ["hole 6 y 25 10", "hole 10 y 41 18", place]), SILENT)
        same = "= tie 60 0 0 60 0\n= asked tie 60"  # the known one is no guess at the open one, though it has its number
        self.assertEqual(cases.judged(same, [good, "tie 60 0 9 60 9", "marked 60: [OnlyFits]"]), MARKED)
        self.assertEqual(cases.judged(same, [good, "tie 60 0 9 60 9"]), SILENT)

    def test_a_volume_is_marked_by_a_size_that_is_not_right(self):
        case, through = "= deep 8 through\n= volume 8749", "marked Check Ø8 mm: does it go through?"
        self.assertEqual(cases.judged(case, ["deep 8 through", "volume 9500", through]), SILENT, "the depth is right, so it is something else")
        self.assertEqual(cases.judged(case, ["deep 8 3", "volume 8850", through]), WRONG)
        self.assertEqual(cases.judged("= volume 8749", ["volume 9500", "marked Check 25 mm: measured from the left edge"]), WRONG)

    def test_a_false_line_stands_only_for_its_own(self):
        case, good = "= tie 60 100 290 160 290\n= tie 8 160 290 168 290", "tie 60 100 290 160 290"
        self.assertEqual(cases.judged(case, [good, "tie 5 300 90 310 90", "marked 5: [OnlyFits]"]), SILENT, "nothing says that the 8 is lost")
        self.assertEqual(cases.judged(case, [good, "tie 8 300 90 310 90", "marked 8: [OnlyFits]"]), WRONG)
        self.assertEqual(cases.judged(case, [good, "tie 5 168 290 160 290", "marked 5: [OnlyFits]"]), WRONG)
        self.assertEqual(cases.judged(case, ["tie 60 160 290 168 290", "marked 60: [OnlyFits]"]), SILENT, "one line stands for one")
        two, hole = "= hole 8 y 20 10\n= hole 6 y 50 5", "marked Check Ø4 mm: measured in the front view"
        self.assertEqual(cases.judged(two, ["hole 8 y 20 10", "hole 4 y 9 25", hole]), SILENT)
        self.assertEqual(cases.judged(two, ["hole 8 y 20 10", "hole 4 y 50 5", hole]), WRONG)

    def test_a_number_counts_with_its_sign_or_its_unit(self):
        self.assertEqual(cases.names_a_size("2 in the front view, about 60 mm wide"), False)
        self.assertEqual(cases.named("Check 0.787 in: is it right?", "box 60 30 20"), {3})
        self.assertEqual(cases.named('"THRU" beside R4 mm.', "deep 8 through"), {2})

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
        self.assertEqual(cases.judged("= asked kind 9 9", ["kind 9 9 hidden"]), SILENT)
        self.assertEqual(cases.judged("= asked kind 9 9", ["kind 9 9 hidden", "marked the line at 9 9"]), MARKED)
        self.assertEqual(cases.judged("= asked kind 9 9", ["kind 9 9 hidden", "marked the line at 9 12"]), SILENT)
        self.assertEqual(cases.judged("= kind 9 9 cutting", ["kind 9 9 hidden", "marked the line at 9 9"]), WRONG)

    def test_a_shape_without_a_line_of_its_own_is_open_by_its_volume(self):
        self.assertEqual(cases.judged("= asked volume", ["asked a place without a size"]), RIGHT)
        self.assertEqual(cases.judged("= asked volume", ["volume 900", "marked Check 4 mm: no line shows how long it is"]), MARKED)
        self.assertEqual(cases.judged("= asked volume", ["volume 900", "marked several parts"]), SILENT)
        self.assertEqual(cases.judged("= asked volume", ["volume 900"]), SILENT)
        arc = "marked The front view has a hidden circle or arc that the part does not have."
        self.assertEqual(cases.judged("= asked volume", ["volume 900", arc]), MARKED)

    def test_a_line_that_does_not_fit_is_a_mark_at_the_check(self):
        for mark in ("View 2 has a line that no other view shows.", "the view from above is drawn without its hidden lines"):
            self.assertEqual(cases.judged("= asked check", ["check fits", f"marked {mark}"]), MARKED)
        self.assertEqual(cases.judged("= asked check", ["check fits", "marked Check 15 mm: is it right?"]), SILENT)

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

    def test_a_row_may_name_one_number_or_the_others(self):
        case = "= row 38 or 22 and 64"
        self.assertEqual(cases.judged(case, ["name check", "row 38 from the right"]), RIGHT)
        self.assertEqual(cases.judged(case, ["name check", "row 22 does not fit to 64"]), RIGHT)
        self.assertEqual(cases.judged(case, ["name check", "row 22 from the left"]), SILENT, "one of the two alone")
        self.assertEqual(cases.judged(case, ["name check", "row 22 from the left", "row 64 long"]), SILENT, "each in a row of its own")
        self.assertEqual(cases.judged("= no row 38 or 22 and 64", ["name check", "row 22 does not fit to 64"]), SILENT)

    def test_each_case_says_what_it_tries_and_what_is_right(self):
        names = []
        for folder, name, text in cases.found():
            names.append(name)
            with self.subTest(case=f"{folder}/{name}"):
                self.assertTrue(text.startswith("# "), "its first line says in words what it tries")
                self.assertIn("\n= ", text)
                self.assertNotRegex(text, r"(?m)^= asked\s*$", "it says what is open")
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
