"""Tests the catalogue of shapes (#493): the tool `examples/catalogue` on sheets that are drawn here, and its judge `catalogue.py`.

    cargo build --release -p pdf2sc-letters --example catalogue
    python3 -I slices/02-letters/tests/test_catalogue.py

Each sheet of `drawn.py` is about one of the ten signs and words that real sheets use and that were missing most. What the reader of
this slice does not read there stands in `missing.txt`, a line for each row: the test is red when one is new, and when one went, so
that the list is brought up to date by the one who repairs it. Original code, no packages.
"""

import pathlib
import subprocess
import sys
import tempfile
import unittest

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import catalogue  # noqa: E402
import drawn  # noqa: E402

TOOL = HERE.parents[2] / "target" / "release" / "examples" / "catalogue"
GOOD = ("right", "marked")
NAME = {sign: name for name, sign in catalogue.NAMES.items()}


def run(out, files):
    done = subprocess.run([TOOL, out, *files], capture_output=True, text=True, encoding="utf-8", check=False)
    if done.returncode:
        raise RuntimeError(done.stderr)
    return done.stdout


def found(out, upright=False):
    """{(sheet, row): [(the shapes, what the reader says, whether it is sure, the row as the tool writes it), for each text that stands
    there, from left to right]}"""
    said = {r["row"]: (r["read"], r["sure"] == "true") for r in catalogue.table_of(out / "rows.tsv")}
    rows = {}
    for p in catalogue.table_of(out / "places.tsv"):
        if (float(p["turned"]) != 0) != upright:
            continue
        foot, across = float(p["bottom"]), float(p["right"])
        n = round((across - drawn.WIDTH / 2) / drawn.STEP) if upright else round((foot - drawn.height(0)) / drawn.STEP)
        shapes = [int(s) for s in p["row"].split() if s not in catalogue.GAPS]
        rows.setdefault((int(p["sheet"]), n), []).append((float(p["left"]), shapes, *said[p["row"]], p["row"]))
    return {where: [r[1:] for r in sorted(own)] for where, own in rows.items()}


class OnTheSheets(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.folder = tempfile.TemporaryDirectory()
        cls.addClassCleanup(cls.folder.cleanup)
        cls.out = pathlib.Path(cls.folder.name) / "catalogue"
        cls.said = run(cls.out, drawn.write(pathlib.Path(cls.folder.name)))
        cls.rows = found(cls.out)
        cls.drawn = {(s, n): (name, about, row) for s, (name, (about, rows)) in enumerate(drawn.SHEETS.items()) for n, row in enumerate(rows)}

    def signs(self):
        """(font, sign, shape) for each place."""
        for where, (_, _, (font, _, words)) in self.drawn.items():
            own = [s for shapes, *_ in self.rows[where] for s in shapes]
            for shape, c in zip(own, words.replace(" ", "")):
                yield font, c, shape

    def test_each_row_is_found_with_all_its_signs(self):
        self.assertEqual(set(self.rows), set(self.drawn))
        for where, (name, _, (font, _, words)) in self.drawn.items():
            shapes = [s for own, *_ in self.rows[where] for s in own]
            self.assertEqual(len(shapes), len(words.replace(" ", "")), f"{name}: {words} in {font}")

    def test_a_shape_is_one_sign_and_a_sign_of_a_font_is_one_shape(self):
        signs, shapes, places = {}, {}, 0
        for font, c, shape in self.signs():
            signs.setdefault(shape, set()).add(c)
            shapes.setdefault((None if c in drawn.STROKES or c in drawn.CHINESE else font, c), set()).add(shape)
            places += 1
        self.assertEqual({s: c for s, c in signs.items() if len(c) > 1}, {})
        self.assertEqual({c: s for c, s in shapes.items() if len(s) > 1}, {})
        listed = catalogue.table_of(self.out / "shapes.tsv")
        self.assertEqual(len(listed), len(signs))
        self.assertEqual(sum(int(r["places"]) for r in listed), places)

    def test_no_sheet_is_named(self):
        text = self.said + "".join((self.out / f"{n}.tsv").read_text(encoding="utf-8") for n in ("shapes", "rows", "places"))
        self.assertEqual([name for name in drawn.SHEETS if f"{name}.pdf" in text], [])

    def test_what_the_reader_misses_is_what_the_list_says(self):
        missing, silent = set(), []
        for where, (name, about, (font, _, words)) in self.drawn.items():
            left = iter(words.replace(" ", ""))
            for shapes, read, sure, row in self.rows[where]:
                own = [next(left) for _ in shapes]
                made, made_up = catalogue.judged(catalogue.signs_of(row, dict(zip(shapes, own))), read, sure)
                silent += [f"{name}: {words} in {font}" for how in made + made_up if how.isupper() and how.lower() not in catalogue.DOUBT]
                if any(c in about and how not in GOOD for c, how in zip(own, made)):
                    missing.add(f"{name}: {words} in {font}")
        self.assertEqual(silent, [], "wrong, left out or made up without a mark")
        lines = (HERE / "missing.txt").read_text(encoding="utf-8").splitlines()
        known = {line for line in lines if line and not line.startswith("#")}
        self.assertEqual(sorted(missing - known), [], "new: not read, and not in missing.txt")
        self.assertEqual(sorted(known - missing), [], "read now: take it out of missing.txt")

    def test_the_table_shows_counts_and_no_row(self):
        labels = {shape: NAME.get(c, c) for _, c, shape in self.signs()}
        text = "\n".join(catalogue.table(self.out, labels, labels, False))
        self.assertIn("(100.0 %)", text)
        for name in ("finish √", "counterbore ⌴", "through all", "all other surfaces"):
            self.assertIn(f"| {name} |", text)
        self.assertNotIn("0.8", text)


class Twins(unittest.TestCase):
    """Signs that are near to each other stay two; the size and the way a row is turned make no new shape."""

    def test_twins(self):
        words = "0O1l69,.'"
        with tempfile.TemporaryDirectory() as folder:
            file, out = pathlib.Path(folder) / "twins.pdf", pathlib.Path(folder) / "out"
            file.write_bytes(drawn.pdf([(drawn.EVEN, 10, words), (drawn.EVEN, 14, words)], [(drawn.EVEN, 10, words)]))
            run(out, [file])
            level, upright = found(out), found(out, upright=True)
        small, large, turned = level[0, 0][0][0], level[0, 1][0][0], upright[0, 0][0][0]
        self.assertEqual(len(set(small)), len(words))
        self.assertEqual(small, large)
        self.assertEqual(small, turned)


class AtThePoint(unittest.TestCase):
    """Fonts that give each sign the same place leave a wide gap at a point (#546)."""

    def test_a_number_of_such_a_font_that_is_split_is_counted(self):
        numbers = [(font, 10, words) for font in ("Cousine", drawn.TYPED) for words in ("12.5", "3.4", "7.5", "6.35", "45.25", "1.5", "2.20")]
        with tempfile.TemporaryDirectory() as folder:
            file, out = pathlib.Path(folder) / "points.pdf", pathlib.Path(folder) / "out"
            file.write_bytes(drawn.pdf(numbers))
            run(out, [file])
            rows = found(out)
        gaps = 0
        for n, (font, _, words) in enumerate(numbers):
            (shapes, read, sure, row), = rows[0, n]
            signs, point = catalogue.signs_of(row, dict(zip(shapes, words))), words.index(".")
            gaps += bool(signs[point][3] or signs[point + 1][3])
            # What the reader makes of it today, and each way to split it at its point, which stays when the reader is repaired.
            for said in (read, f"{words[:point]} {words[point:]}", f"{words[:point + 1]} {words[point + 1:]}"):
                if said.replace(" ", "") == words:
                    with self.subTest(font=font, words=words, read=said):
                        made_up = catalogue.judged(signs, said, True)[1]
                        self.assertEqual(len(made_up), " " in said)
                        # Behind the point it is always one number made two; before it the gap can be on that side only.
                        self.assertLessEqual(set(made_up), {"SPLIT"} if ". " in said else {"SPLIT", "EITHER"})
        self.assertGreater(gaps, 0, "no font leaves a gap at a point: this test says nothing")


class Judge(unittest.TestCase):
    def both(self, words, read, sure=False):
        """(what is made of each sign, what is made up). A blank in the words is a gap on the sheet, a `_` one that can be
        none."""
        row = " ".join({" ": "_", "_": "~"}.get(c, str(n)) for n, c in enumerate(words))
        return catalogue.judged(catalogue.signs_of(row, dict(enumerate(words))), read, sure)

    def made(self, words, read, sure=False):
        return self.both(words, read, sure)[0]

    def test_a_point_that_comes_out_alone_is_a_lost_point_and_no_lost_digit(self):
        self.assertEqual(self.made("0.8", "0 8 ."), ["marked", "none", "marked"])
        self.assertEqual(self.made("0.8", "0.8", True), ["right"] * 3)
        self.assertEqual(self.made("0.8", "0,8"), ["marked", "wrong", "marked"])

    def test_another_sign_is_wrong_and_an_unknown_one_is_none(self):
        self.assertEqual(self.made("100", "1O0"), ["marked", "wrong", "marked"])
        self.assertEqual(self.made("85", "8\ufffd"), ["marked", "none"])

    def test_without_a_mark_it_is_told_apart(self):
        self.assertEqual(self.made("H7", "N7", True), ["WRONG", "right"])
        self.assertEqual(self.made("⌴8", "8", True), ["LOST", "right"])

    def test_a_sign_that_the_reader_adds_is_counted(self):
        for words, read in (("8", "18"), ("08", "0.8"), ("8", "8."), ("8", ".8"), ("0.8", "0..8"), ("H7", "H17"), ("", "1")):
            with self.subTest(words=words, read=read):
                self.assertEqual(self.both(words, read, True), (["right"] * len(words), ["ADDED"]))
                self.assertEqual(self.both(words, read), (["marked"] * len(words), ["added"]))
        self.assertEqual(self.both("⌴8", "AB8"), (["none", "marked"], ["added"]))
        self.assertEqual(self.both("8", "8\ufffd"), (["marked"], []))

    def test_what_is_lost_or_read_as_another_sign_is_not_added_too(self):
        for words, read in (("0.8", "0 8 ."), ("0.8", "0,8"), ("85", "8\ufffd"), ("100", "1O0"), ("0.8", "08"), ("0.8", "0.8")):
            with self.subTest(words=words, read=read):
                self.assertEqual(self.both(words, read)[1], [])

    def test_a_gap_between_two_digits_that_is_gone_is_counted(self):
        self.assertEqual(self.both("4 0", "40", True), (["right"] * 2, ["JOINED"]))
        self.assertEqual(self.both("4 0", "40"), (["marked"] * 2, ["joined"]))
        self.assertEqual(self.both("4 0", "4.0", True)[1], ["ADDED"])
        for words, read in (("4 0", "4 0"), ("40", "40"), ("0. 5", "0.5"), ("0 .5", "0.5"), ("4 -0.1", "4-0.1"), ("M6 H", "M6H")):
            with self.subTest(words=words, read=read):
                self.assertEqual(self.both(words, read, True)[1], [])

    def test_a_number_that_is_split_is_counted(self):
        for words, read in (("40", "4 0"), ("12.5", "1 2.5"), ("12.5", "12. 5"), ("0.8", "0 .8"), ("0.8", "0. 8"), ("Ø.5", "Ø. 5")):
            with self.subTest(words=words, read=read):
                self.assertEqual(self.both(words, read, True), (["right"] * len(words), ["SPLIT"]))
                self.assertEqual(self.both(words, read), (["marked"] * len(words), ["split"]))
        # A gap of the sheet, a blank beside another sign, and a point that was moved or lost split no number.
        for words, read in (("4 0", "4 0"), ("0. 5", "0.5"), ("M6", "M 6"), ("4-5", "4 - 5"), ("5.", "5 ."), ("0.8", "0 8 ."), ("0.8", "0 8")):
            with self.subTest(words=words, read=read):
                self.assertEqual(self.both(words, read)[1], [])

    def test_a_number_that_is_split_where_the_sheet_has_a_gap_is_counted(self):
        for words, read in (("0. 5", "0. 5"), ("12. 5", "12. 5"), ("2. 20", "2 .20"), ("3 . 4", "3 .4"), ("3 . 4", "3. 4"), ("3 .4", "3. 4"),
                            ("1._5", "1. 5"), ("Ø. 5", "Ø. 5"), ("3 . 4", "3 . 4"), ("3 .4", "3 . 4"), ("123", "1 2 3")):
            with self.subTest(words=words, read=read):
                signs = len(words.replace(" ", "").replace("_", ""))
                self.assertEqual(self.both(words, read, True), (["right"] * signs, ["SPLIT"]))
                self.assertEqual(self.both(words, read), (["marked"] * signs, ["split"]))
        self.assertEqual(self.both("2. 5 3. 5", "2. 5 3. 5", True)[1], ["SPLIT"] * 2)

    def test_a_blank_at_a_gap_that_can_part_two_numbers_is_counted_apart(self):
        for words, read in (("4 .5", "4 .5"), ("1_.5", "1 .5"), ("4, 5", "4, 5"), ("4 ,5", "4 ,5")):
            with self.subTest(words=words, read=read):
                self.assertEqual(self.both(words, read, True)[1], ["EITHER"])
                self.assertEqual(self.both(words, read)[1], ["either"])
                self.assertEqual(self.both(words, read.replace(" ", ""), True)[1], [])

    def test_a_gap_beside_a_narrow_digit_is_neither_lost_nor_split(self):
        for read in ("15", "1 5"):
            self.assertEqual(self.both("1_5", read, True), (["right"] * 2, ["UNCLEAR"]))
            self.assertEqual(self.both("1_5", read), (["marked"] * 2, ["unclear"]))
        self.assertEqual(self.both("1_.5", "1.5", True)[1], [])

    def test_the_table_counts_what_is_made_up_apart(self):
        labels = {0: "8", 1: "4", 2: "0", 3: "none", 4: "."}
        files = {"shapes": "shape\tink\n" + "".join(f"{n}\tfilled\n" for n in labels),
                 "rows": "row\tread\tsure\n0\t18\ttrue\n1 _ 2\t40\tfalse\n3 0\t18\ttrue\n3\t1\ttrue\n1 2\t4 0\ttrue\n1 ~ 2\t40\ttrue\n"
                         "1 _ 4 2\t4 .0\ttrue\n",
                 "places": "sheet\trow\n0\t0\n1\t0\n1\t1 _ 2\n1\t3 0\n1\t3\n2\t1 2\n2\t1 ~ 2\n2\t1 _ 4 2\n"}
        with tempfile.TemporaryDirectory() as folder:
            out = pathlib.Path(folder)
            for name, text in files.items():
                (out / f"{name}.tsv").write_text(text, encoding="utf-8")
            _, _, forms, _, _, _, more, gaps = catalogue.count(out, labels)
            text = "\n".join(catalogue.table(out, labels, labels, False))
        self.assertEqual(more, {("ADDED", True): [0, 1], ("joined", True): [1], ("ADDED", False): [1, 1],
                                ("SPLIT", True): [2], ("UNCLEAR", True): [2], ("EITHER", True): [2]})
        self.assertEqual(gaps, [1])
        self.assertEqual(forms["a bare number"].made, {"WRONG": 3, "wrong": 1, "right": 3})
        self.assertIn("| a sign that does not stand there | yes | 0 | 0 | 2 | 2 |", text)
        self.assertIn("| two numbers made one over a gap | yes | 1 | 1 | 0 | 0 |", text)
        self.assertIn("| one number made two | yes | 0 | 0 | 1 | 1 |", text)
        self.assertIn("can be lost: 1, on 1 sheets.", text)
        self.assertIn("one number from two: 1, on 1 sheets.", text)

    def test_no_label_where_two_readers_disagree(self):
        a, b = {1: "0", 2: "x", 3: "1", 4: "none", 5: "other"}, {1: "O", 2: "×", 3: "1", 4: "none", 5: "other"}
        self.assertEqual(catalogue.agreed(a, b), {1: None, 2: "x", 3: "1", 4: "none", 5: None})


if __name__ == "__main__":
    unittest.main()
