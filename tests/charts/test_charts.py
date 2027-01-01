"""Tests of the charts (#266) without the reader: the labels against the sheet, the comparison with wrong examples, and the same bytes for the
same chart. Run: python3 tests/charts/test_charts.py. Original code, no packages.
"""

import json
import math
import pathlib
import sys
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from alphabet import ALL, FONTS, strokes  # noqa: E402
from compare import compare, in_row, letters, wrong_in  # noqa: E402
from families import FAMILIES, family, load  # noqa: E402
from ink import FORMS, book, said  # noqa: E402
from run import KNOWN, Row, against, names, scores, small  # noqa: E402
from texts import HEIGHTS, ROWS, TURNS, chart  # noqa: E402

load()
SHEETS = {n: family(n) for n in sorted(FAMILIES)}
PLACE = 100, 100, 130, 110
WANT = {"text": "40", "value": 40, "kind": "length", "count": 1, "box": PLACE, "line": [[60, 105], [160, 105]], "measures": {"points": [[60, 80], [160, 80]]}}
GOT = {"kind": "length", "text": "40", "value": 40.0, "tolerance": None, "count": 1, "reference": False, "basic": False, "doubts": [], "at": [115, 105], "points": [[60, 105], [160, 105]]}
REGION = 0, 0, 300, 300


def one(want=None, **got):
    """What the comparison says of one size."""
    return compare([{**WANT, **(want or {})}], [{**GOT, **got}], REGION)[0]


class Sheets(unittest.TestCase):
    def test_each_family_has_12_to_20_boxes_with_their_own_names(self):
        self.assertEqual(sorted(FAMILIES), list(range(1, 10)))
        for n, one_ in FAMILIES.items():
            self.assertTrue(12 <= len(one_.boxes) <= 20, n)
            self.assertEqual(len({name for name, _ in one_.boxes}), len(one_.boxes), n)

    def test_all_that_is_labelled_stands_in_its_box(self):
        for n, s in SHEETS.items():
            for size in s.labels["sizes"]:
                left, top, right, bottom = s.labels["views"][size["view"]]["box"]
                a, b, c, d = size["box"]
                self.assertTrue(left < a < c < right and top < b < d < bottom, (n, size["text"]))

    def test_words_of_a_box_do_not_lie_on_each_other(self):
        for n, s in SHEETS.items():
            for i, view in enumerate(s.labels["views"]):
                boxes = [z["box"] for z in s.labels["sizes"] if z["view"] == i and z["turn"] in (0, 90)]
                for k, a in enumerate(boxes):
                    for b in boxes[k + 1:]:
                        self.assertTrue(a[2] <= b[0] + 1 or b[2] <= a[0] + 1 or a[3] <= b[1] + 4 or b[3] <= a[1] + 4, (n, view["name"]))

    def test_a_length_is_as_long_as_its_two_points_are_apart(self):
        for n, s in SHEETS.items():
            k = s.labels["points_per_unit"]
            for z in s.labels["sizes"]:
                points = z["measures"].get("points")
                if z["kind"] not in ("length", "diameter") or not points or {"drawn", "arc"} & set(z):
                    continue
                value = z.get("spread") or (z["value"] - 0.1 if z["text"] in ("40.1/39.9", "39.9-40.1") else z["value"])
                far = [math.dist(*points), *(abs(points[0][i] - points[1][i]) for i in (0, 1))]
                self.assertLess(min(abs(f / k - value) for f in far), 0.012 * max(1, value), (n, z["text"], z["view"]))

    def test_a_round_is_as_large_as_its_size(self):
        for n, s in SHEETS.items():
            for z in s.labels["sizes"]:
                if "circle" in z["measures"] and z["kind"] in ("diameter", "radius"):
                    r = z["measures"]["circle"][2] / s.labels["points_per_unit"]
                    # A drilled hole is drawn with the size of the reamer that follows.
                    self.assertAlmostEqual(r * (1 if z["kind"] == "radius" else 2), z["value"], delta=0.02 * max(1, z["value"]), msg=(n, z["text"]))

    def test_dimension_lines_of_two_boxes_in_a_row_are_not_one_line(self):
        for n, s in SHEETS.items():
            level = [(z["line"][0][1], z["view"]) for z in s.labels["sizes"] if z["line"] and abs(z["line"][0][1] - z["line"][1][1]) < 0.1]
            for y, view in level:
                for v, other in level:
                    if other == view + 1 and other % 5:
                        self.assertGreater(abs(y - v), 0.5, (n, view + 1))

    def test_same_chart_same_bytes(self):
        for make in (lambda: family(6).page("x"), lambda: chart("strokes, serif", "text", 2.0, "slanted").page("x")):
            self.assertEqual(book([make()]), book([make()]))


class Texts(unittest.TestCase):
    def test_each_font_has_each_letter_that_is_written(self):
        signs = {c for rows in ROWS.values() for parts, _ in rows for c in said(parts)} - {" ", "|"}  # a bar is the wall of a frame
        self.assertLessEqual(signs, set(ALL))
        for name in FONTS:
            for c in signs:
                self.assertTrue(strokes(c, name)[1], (name, c))

    def test_each_chart_has_room_for_all_rows(self):
        count = sum(map(len, ROWS.values()))
        for font in FONTS:
            for turn in TURNS:
                for high in HEIGHTS:
                    s = chart(font, "text", high, turn)
                    wide, tall = s.labels["page"]["width"], s.labels["page"]["height"]
                    self.assertEqual(len(s.labels["texts"]), count)
                    for t in s.labels["texts"]:
                        a, b, c, d = t["box"]
                        self.assertTrue(24 < a < c < wide - 24 and 24 < b < d < tall - 24, (font, turn, high, t["number"]))

    def test_the_forms_are_what_they_say(self):
        text, none, stroke, shape = (chart("strokes, sans", form, 2.0).page("x") for form in list(FORMS)[:4])
        self.assertIn(b"beginbfchar", book([text]))
        self.assertNotIn(b"beginbfchar", book([none]))
        for page in (stroke, shape):
            self.assertNotIn(" Tj", page["drawn"])


class Comparison(unittest.TestCase):
    def test_states(self):
        self.assertEqual(one()[0::4], ("right", True))
        self.assertEqual(one(doubts=[["Near", "x"]])[0], "marked")
        for wrong in ({"value": 41.0}, {"kind": "diameter"}, {"tolerance": [0.1, -0.1]}, {"count": 2}, {"reference": True}, {"basic": True}):
            self.assertEqual(one(**wrong)[0], "wrong", wrong)
        self.assertEqual(one(at=[290, 290])[0], "missed")
        self.assertEqual(one(value=None)[0], "missed")

    def test_a_size_too_many_is_invented_and_a_silent_note_is_not(self):
        far = {**GOT, "at": [250, 250], "value": 7.0}
        self.assertEqual([r[0] for r in compare([WANT], [GOT, far], REGION)], ["right", "invented"])
        self.assertEqual([r[0] for r in compare([], [{**far, "about": "other"}], REGION)], ["right"])
        self.assertEqual([r[0] for r in compare([], [far], REGION)], ["invented"])

    def test_tolerance_that_is_not_taken_is_wrong(self):
        self.assertEqual(one({"tolerance": [0.2, -0.1]})[0], "wrong")
        self.assertEqual(one({"tolerance": [0.2, -0.1]}, tolerance=[0.2, -0.1])[0], "right")

    def test_tied(self):
        self.assertTrue(one(points=[[160, 80], [60, 80]])[4])
        self.assertFalse(one(points=[[60, 105], [150, 105]])[4])
        self.assertFalse(one(points=[])[4])
        ring = {"kind": "diameter", "measures": {"circle": [100, 100, 20]}, "line": None}
        self.assertTrue(one(ring, kind="diameter", points=[[120, 100], [100, 120], [80, 100]])[4])
        self.assertFalse(one(ring, kind="diameter", points=[[130, 100], [100, 130], [70, 100]])[4])
        self.assertTrue(one({"kind": "diameter"}, kind="diameter", points=[[60, 105], [160, 105], [110, 155]])[4])

    def test_angle_is_tied_by_its_corner_and_its_two_directions(self):
        angle = {"kind": "angle", "measures": {"points": [[0, 0], [80, 0], [60, 42]]}, "line": None}
        self.assertTrue(one(angle, kind="angle", points=[[0, 0.05], [60, 42], [80, 0]])[4])
        self.assertFalse(one(angle, kind="angle", points=[[0, 0], [60, 60], [80, 0]])[4])

    def test_a_count_in_a_row_from_a_zero_is_a_number_of_places(self):
        want = {**WANT, "text": "2X 40", "count": 2, "ordinate": True}
        got = {**GOT, "text": "2X 40"}
        self.assertEqual(wrong_in(want, {**got, "words": ["2 places from the zero"]}), "")
        for wrong in ({"count": 2}, {}, {"words": ["3 places from the zero"]}, {"words": ["2 places from the zero"], "basic": True}):
            self.assertTrue(wrong_in(want, {**got, **wrong}), wrong)

    def test_a_chamfer_that_is_told_in_its_words_keeps_its_count(self):
        want = {"text": "2X .25 X 45\u00b0", "value": 0.25, "kind": "chamfer", "count": 2}
        note = {"about": "other", "at": [115, 105], "count": 1, "doubts": []}
        self.assertEqual(compare([{**WANT, **want}], [{**note, "text": want["text"]}], REGION)[0][0], "right")
        self.assertEqual(compare([{**WANT, **want}], [{**note, "text": ".25 X 45\u00b0"}], REGION)[0][0], "wrong")

    def test_letters(self):
        text = lambda words: [{"text": words, "at": [115, 105]}]
        self.assertEqual(letters("5 S", text("5S"), PLACE), (True, []))
        self.assertEqual(letters("5 S", text("55"), PLACE), (False, ["S"]))
        self.assertFalse(letters("5 S", text("5SS"), PLACE)[0])
        self.assertEqual(len(in_row([{"at": [115, 105]}, {"at": [115, 135]}], PLACE, 30, 10)), 1)


class Known(unittest.TestCase):
    def test_list_has_a_reason_for_each_row(self):
        lists = {part: json.loads(path.read_text(encoding="utf-8")) for part, path in KNOWN.items()}
        for part, rows in lists.items():
            for name, row in rows.items():
                self.assertTrue(row["is"] and row["why"], (part, name))

    def test_a_font_that_comes_out_otherwise_has_one_row(self):
        row = lambda font, high, state: Row("A", font, "text", high, "level", "x", 1, "1/2", "1/2", state, "", False, None, [])
        rows = [row(font, high, "marked" if font == "strokes, typewriter" else "right") for font in ("strokes, sans", "strokes, serif", "strokes, typewriter") for high in (2, 3)]
        self.assertEqual(small(names(rows)), {"A/1 1/2 (strokes, typewriter)": "marked"})
        rows += [row("strokes, typewriter", 4, "right")]
        self.assertEqual(small(names(rows)), {"A/1 1/2 (strokes, typewriter)": "marked (2 of 3); right (1 of 3)"})

    def test_a_form_that_is_read_in_part_has_one_row_with_its_counts(self):
        row = lambda state, why, marked: Row("A", "Arimo", "shapes", 2, "level", "x", 1, "1/2", "1/2", state, why, marked, None, [])  # noqa: E731
        rows = [row("right", "", False), row("wrong", "value 1", True), row("wrong", "letters lost: 0", False)]
        self.assertEqual(scores(rows), {"A/shapes/*": "1 right, 0 marked, 0 missed, 1 letters, 1 wrong, 0 invented; 0 wrong or invented without a mark"})
        self.assertIn("; 1 wrong or", scores([*rows, row("invented", "length 1", False)])["A/shapes/*"])

    def test_worse_and_better_both_show(self):
        known = {"a": {"is": "missed", "why": "x"}}
        self.assertEqual(against(known, {"a": "missed"}), [])
        self.assertEqual(len(against(known, {})), 1)
        self.assertEqual(len(against(known, {"a": "missed", "b": "wrong"})), 1)
        self.assertEqual(small(names([])), {})


if __name__ == "__main__":
    unittest.main()
