"""The pairs of pairs.py (#492) without any reader: one sheet but for its letters, no text where they are drawn, the kept pair is that of
the command, and the judge sees what is wrong. python3 tests/sheets/test_pairs.py. Original code."""

import pathlib
import re
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import pairs  # noqa: E402
import pairs_draftforge as draftforge  # noqa: E402

SHOWS = re.compile(rb"\((?:[^()\\]|\\.)*\) Tj")


def size(value, doubts=(pairs.GENERAL,), at=(0, 0), kind="length"):
    return {"kind": kind, "count": 1, "value": value, "text": str(value), "at": at, "doubts": [[d, ""] for d in doubts]}


class Pairs(unittest.TestCase):
    def test_the_kept_pair_is_that_of_the_command_and_one_of_them_has_no_text(self):
        with tempfile.TemporaryDirectory() as out:
            pairs.write(pathlib.Path(out), 1, 32)
            made = sorted(pathlib.Path(out).glob("*.pdf"))
            kept = sorted((HERE.parent / "drawn-letters").glob("*.pdf"))
            self.assertEqual([p.name for p in made], [p.name for p in kept])
            for one, other in zip(made, kept):
                self.assertEqual(one.read_bytes(), other.read_bytes(), one.name)
            drawn, text = (p.read_bytes() for p in made)
            self.assertFalse(SHOWS.search(drawn))
            self.assertTrue(SHOWS.search(text))

    def test_a_pair_has_one_part_and_one_set_of_sizes(self):
        with tempfile.TemporaryDirectory() as out:
            pairs.write(pathlib.Path(out), 4)
            for path in pathlib.Path(out).glob("*.text.truth.json"):
                others = path.parent.glob(path.name.split(".")[0] + ".*.truth.json")
                self.assertEqual({p.read_bytes() for p in others}, {path.read_bytes()})

    def test_a_sheet_of_draftforge_keeps_all_but_its_text(self):
        for path in draftforge.SHEETS.glob("*.pdf"):
            objects, page, fonts = draftforge.parts_of(path.read_bytes())
            before = draftforge.stream(objects[page]).decode("ascii")
            after = draftforge.drawn(before, fonts, draftforge.outlines.face_of("Arimo"), 1.0)
            # Outlines stand between "q ... rg" and a line with Q alone; the sheet itself has no such line.
            kept = re.sub(r"q \S+ \S+ \S+ rg\n(?:q [^\n]* f\*? Q\n)*Q(?=\n|$)", "", after)
            self.assertEqual(kept, draftforge.LINE.sub("", before), path.name)
            self.assertNotIn(" Tj", after)

    def test_a_line_of_text_is_one_path_at_the_same_place(self):
        face, where = draftforge.outlines.face_of("Arimo"), (100.0, 50.0, 0.6, 0.8)
        apart, [word] = (f(face, "R1.5", 30.0, 10.0, where, 0.8) for f in (draftforge.outlines.shapes_of, draftforge.outlines.word_of))
        self.assertEqual((len(apart), word.count(" m "), word[-2:]), (4, sum(s.count(" m ") for s in apart), " f"))
        a, b, c, d, e, f = (float(v) for v in apart[0].split()[1:7])
        p, q = (float(v) for v in apart[0].split()[8:10])
        x, y = (float(v) for v in word.split()[:2])
        self.assertAlmostEqual(x, a * p + c * q + e, delta=0.001)
        self.assertAlmostEqual(y, b * p + d * q + f, delta=0.001)

    def test_the_judge_tells_a_wrong_size_with_a_mark_from_one_without(self):
        said = pairs.compare([size(5), size(6, at=(200, 0)), size(7, at=(400, 0)), size(8, at=(600, 0))],
                             [size(5), size(9, ("Sign",), (200, 0)), size(1, at=(400, 0)), size(3, at=(900, 0))])
        self.assertEqual([what for what, _, _ in said], ["same", "marked", "plain", "missing", "MORE"])

    def test_strict_stops_too_few_and_what_has_no_mark(self):
        good = {"same": 96, "missing": 4, "marked": 0, "plain": 0, "MORE": 0, "unmarked": 0}
        self.assertFalse(pairs.faults({"outlines": good}))
        self.assertTrue(pairs.faults({"outlines": {**good, "same": 90, "missing": 10}}))
        for bad in ("plain", "MORE", "unmarked"):
            self.assertTrue(pairs.faults({"filled": {**good, bad: 1}}), bad)


if __name__ == "__main__":
    unittest.main()
