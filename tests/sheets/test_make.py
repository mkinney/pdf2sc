"""Are the made-up sheets (#266) what they say? python3 tests/sheets/test_make.py

The truth of each part is compared with school arithmetic written down here, and with many rays through the part. Each label is
compared with the sheet: its words stand there, its value is the distance on the paper, and no words lie on others. Nothing here
opens a sheet with the reader: plugin/importer/ci/test_styles.py does. Original code, no packages.
"""

import bisect
import concurrent.futures
import json
import math
import os
import pathlib
import re
import struct
import subprocess
import sys
import tempfile
import traceback
import unittest
import zlib

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import cuts  # noqa: E402
import font  # noqa: E402
import letters  # noqa: E402
import make  # noqa: E402
import raster  # noqa: E402
import solid  # noqa: E402
from paper import apart  # noqa: E402
from parts import Bar, Part, Rod  # noqa: E402

BY_HAND_STYLES = [name for name, style in make.STYLES.items() if style.get("by_hand")]
SEEDS = range(int(os.environ.get("SEEDS", "2")))
ROUND = math.pi / 4
# (volume, box) in the unit of the part, by hand.
BY_HAND = {
    "washer": (ROUND * (34**2 - 13**2) * 4, (34, 4, 34)),
    "bushing": (ROUND * (1.875**2 * 0.25 + 1.25**2 * 1.75 - 0.75**2 * 2), (2, 1.875, 1.875)),
    "pin": (ROUND * (24**2 * 18 + 16**2 * 30 + 10**2 * 14), (62, 24, 24)),
    "plate": ((4.5 * 2.75 - ROUND * (4 * 0.281**2 + 0.875**2)) * 0.375, (4.5, 0.375, 2.75)),
    "bracket": ((60 * 8 + 37 * 8) * 40 - ROUND * (2 * 7**2 + 11**2) * 8, (60, 40, 45)),
    "block": (3 * 2 * 1.25 - ROUND * (0.406**2 * 0.875 + 0.688**2 * 0.375), (3, 2, 1.25)),
    "post": (ROUND * (40**2 * 11 + 23**2 * 41 + 15**2 * 15 - 6**2 * 67), (40, 40, 67)),
    "shaft": (ROUND * (0.875**2 * 0.875 + 1.5**2 * 1.25 + 1.125**2 * 1.125 + 0.75**2 * 1.25), (4.5, 1.5, 1.5)),
    "flange": (ROUND * (90**2 * 12 + 46**2 * 22 - 25**2 * 34 - 4 * 9**2 * 12), (34, 90, 90)),
    "slotted": ((98 * 52 - 30 * 14 - ROUND * (14**2 + 12**2)) * 10, (98, 10, 52)),
    "step": ((2.75 * 1.375 - 1.25 * 0.625) * 1.625 - ROUND * 0.406**2 * 0.75, (2.75, 1.625, 1.375)),
    "clamp": ((72 * 24 - ROUND * 28**2 / 2) * 30 - ROUND * 2 * 8.5**2 * 24, (72, 30, 24)),
    "cover": ((96 * 70 - ROUND * 4 * 6.6**2) * 11 - ROUND * 42**2 * 6, (96, 11, 70)),
}


def read(words):
    """The number in words by hand, as a person reads it: 0'-4 1/2", .406 DRILL, C'BORE 11/16 DIA. or 14 R."""
    feet, whole, top, low, plain = re.search(r"(?:(\d+)'-)?(?:(?:(\d+) )?(\d+)/(\d+)|(\d*\.?\d+))", words).groups()
    inches = int(whole or 0) + int(top) / int(low) if top else float(plain)
    return 12 * int(feet or 0) + inches


def by_rays(part, steps=240):
    """The volume and the middle, from rays through the part from the front; and how much of the rays is in two bodies of one kind, or in a
    cut that is outside of the part. The truth adds whole bodies up, so that has to be nothing."""
    long = lambda found: sum(b - a for a, b in found)
    (low, top), ends = part.box(), [n for body in part.cuts for n in zip(*body.box())]
    twice = sum(max(0, low[i % 3] - a) + max(0, b - top[i % 3]) for i, (a, b) in enumerate(ends))  # no ray runs beside the box
    wide, _, high = part.box()[1]
    whole = [0.0] * 4
    for i in range(steps):
        for j in range(steps):
            x, z = (i + 0.5) / steps * wide, (j + 0.5) / steps * high
            adds, cuts = ([q for body in some for q in solid.pieces(body, (x, 0, z), (0, 1, 0))] for some in (part.adds, part.cuts))
            for found, sign in ((adds, 1), (cuts, -1)):
                for a, b in solid.union(found):
                    for k, n in enumerate((1, x, (a + b) / 2, z)):
                        whole[k] += sign * (b - a) * n
                twice += long(found) - long(solid.union(found))
            twice += long(solid.union(adds + cuts)) - long(solid.union(adds))
    return whole[0] * wide * high / steps**2, [n / whole[0] for n in whole[1:]], twice


class Parts(unittest.TestCase):
    def test_truth(self):
        self.assertEqual(set(BY_HAND), {n for n, p in make.PARTS.items() if not p().items}, "each part has its row above")
        for name, (volume, box) in BY_HAND.items():
            part = make.PARTS[name]()
            truth, mm = part.truth(), 25.4 if part.unit == "inch" else 1
            with self.subTest(name):
                self.assertAlmostEqual(truth["volume_mm3"] / (volume * mm**3), 1, 9)
                for a, b in zip(truth["box_mm"], box):
                    self.assertAlmostEqual(a, b * mm, 9)
                about, middle, twice = by_rays(part)
                self.assertAlmostEqual(twice, 0, 6, "two bodies share room, so the volume of the truth is wrong")
                self.assertAlmostEqual(about / volume, 1, delta=0.01)
                for a, b in zip(truth["center_of_mass_mm"], middle):
                    self.assertAlmostEqual(a / mm, b, delta=0.01 * max(box))

    def test_bodies_that_share_room(self):
        """The truth would count them twice, and the views would look right: the rays have to tell."""
        plate = Bar(((0, 0), (40, 0), (40, 20), (0, 20)), 10)
        for cuts in ((Rod(1, (20, 10), 8, 0, 10), Rod(0, (5, 10), 4, 0, 40)), (Rod(1, (2, 10), 8, 0, 10),), (Rod(1, (20, 10), 8, 0, 10), Rod(1, (20, 10), 4, 0, 10))):
            self.assertGreater(by_rays(Part("X", "mm", "", (), (plate,), cuts), 60)[2], 1)
        self.assertGreater(by_rays(Part("X", "mm", "", (), (plate, Rod(1, (20, 10), 8, 0, 12))), 60)[2], 1)

    def test_a_shoulder_is_seen_and_a_bore_is_hidden(self):
        lines, _ = solid.view(make.PARTS["bushing"](), "front")
        middle = 1.875 / 2
        looks = {(a, b): seen for a, b, seen in lines}
        self.assertTrue(looks[(0.25, 0.0), (0.25, 1.875)])
        self.assertFalse(looks[(0.0, middle - 0.375), (2.0, middle - 0.375)])

    def test_a_section(self):
        """What is cut is as large as by hand: the hatching covers it, and the holes are not covered."""
        areas = {"washer": 4 * (34 - 13), "bushing": 0.25 * (1.875 - 0.75) + 1.75 * (1.25 - 0.75), "plate": 0.375 * (2.75 - 0.875),
                 "bracket": 60 * 8 + 37 * 8 - 7 * 8, "block": 3 * 1.25 - 0.406 * 0.875 - 0.688 * 0.375,
                 "flange": 12 * (90 - 25 - 2 * 9) + 22 * (46 - 25), "slotted": 10 * (52 - 14), "step": 2.75 * 1.375 - 1.25 * 0.625 - 0.406 * 0.75,
                 "clamp": 72 * 24 - ROUND * 28**2 / 2 - 2 * 8.5 * 24, "cover": 11 * 70 - 6 * 42}
        self.assertEqual(set(areas), {n for n, p in make.PARTS.items() if p().section}, "each part with a section has its area above")
        for name, area in areas.items():
            part = make.PARTS[name]()
            view = {"side": "right"}.get(part.section[0], part.section[0])
            step = max(part.box()[1]) / 400
            lines = solid.hatching(part, view, cuts.plane(part, view), step, 45)
            self.assertAlmostEqual(sum(math.dist(a, b) for a, b in lines) * step / area, 1, delta=0.01, msg=name)
        edges, _ = solid.view(make.PARTS["bushing"](), "front", cuts.plane(make.PARTS["bushing"](), "front"))
        middle = 1.875 / 2
        found = {(a, b) for a, b, seen in edges if seen}
        self.assertEqual(len(found), len(edges), "nothing hidden is drawn in a section")
        self.assertIn(((0.0, middle - 0.375), (2.0, middle - 0.375)), found)
        self.assertFalse(any(a[0] == b[0] == 0.25 and a[1] < middle - 0.5 < b[1] for a, b in found), "collar and tube are one piece")

    def test_only_edges_are_drawn(self):
        """A round wall makes a line only where it turns away from the eye: none in the middle of the groove from above, or of the slot from the side."""
        lines, rounds = solid.view(make.PARTS["clamp"](), "above")
        self.assertEqual({a[0] for a, b, _ in lines if a[0] == b[0]}, {0, 22, 50, 72})
        top = sorted((a[0], b[0]) for a, b, seen in solid.view(make.PARTS["clamp"](), "front")[0] if a[1] == b[1] == 24 and seen)
        self.assertEqual(top, [(0, 22), (50, 72)], "the groove is open at the top")
        lines, _ = solid.view(make.PARTS["slotted"](), "right")
        self.assertEqual({(a[1], seen) for a, b, seen in lines if a[1] == b[1]}, {(0, True), (52, True), *((n, False) for n in (19, 20, 32, 33))})

    def test_the_bracket_from_both_sides(self):
        """The foot is in front of the wall from the right, and behind it from the left."""
        for name, seen in (("right", True), ("left", False)):
            lines, _ = solid.view(make.PARTS["bracket"](), name)
            top = [look for a, b, look in lines if a[1] == b[1] == 8]
            self.assertEqual(top, [seen], name)


def tried(job):
    """Runs one method of Sheets on one sheet, in a process of its own; gives what went wrong, or none."""
    look, part, style, seed = job
    try:
        getattr(Sheets(), look)(*make.sheet(part, style, seed))
    except Exception:
        return traceback.format_exc()
    return None


class Sheets(unittest.TestCase):
    def each(self, look, seeds=SEEDS):
        """Gives each part in each style to the method with this name, in some processes at once: there are more than a thousand sheets."""
        jobs = []
        for style in [name for name, one in make.STYLES.items() if one.get("same", name) == name]:  # the others show the same sheet as one of these
            for part in [p for p in make.PARTS if make.fits(p, style)]:
                jobs += [(look, part, style, seed) for seed in seeds]
        with concurrent.futures.ProcessPoolExecutor(min(3, os.cpu_count() or 1)) as pool:
            for (_, *name), why in zip(jobs, pool.map(tried, jobs, chunksize=8)):
                with self.subTest("/".join(map(str, name))):
                    self.assertIsNone(why, why)

    def test_same_bytes(self):
        """Also in another run of Python, which orders its sets in another way."""
        with tempfile.TemporaryDirectory() as folder:
            folders = [pathlib.Path(folder) / n for n in ("1", "2")]
            pairs = [(p, s) for s in make.STYLES for p in [p for p in ("bracket", "bushing", "clamp", "pins", "capped") if make.fits(p, s)][:2]]
            code = f"import sys; sys.path.insert(0, sys.argv[1]); import make\nfor part, style in {pairs}: make.write(sys.argv[2], part, style, 7)"
            for out in folders:
                subprocess.run([sys.executable, "-B", "-c", code, str(HERE), str(out)], check=True, env={**os.environ, "PYTHONHASHSEED": out.name})
            one = subprocess.run([sys.executable, str(HERE / "make.py"), *pairs[0], "--seed", "7", "--out", str(folders[0] / "by-hand")], check=True, capture_output=True, text=True)
            made = pathlib.Path(one.stdout.strip())
            self.assertEqual(made.read_bytes(), (folders[1] / made.name).read_bytes(), "the command of the guide")
            for path in made.parent.iterdir():
                path.unlink()
            made.parent.rmdir()
            first, second = ({p.name: p.read_bytes() for p in out.iterdir()} for out in folders)
            self.assertEqual(first, second)
            self.assertEqual(len(first), 6 * len(make.STYLES))
        self.assertNotEqual(make.sheet("pin", "tidy", 1)[0].pdf(), make.sheet("pin", "tidy", 2)[0].pdf())

    def test_the_small_set(self):
        for hard in (lambda name: False, lambda name: name.startswith(("flange/", "slotted/")) or name.endswith("/lines")):
            pairs = make.small_set(hard)
            self.assertEqual([{p for p, _ in pairs}, {s for _, s in pairs}], [set(make.PARTS), set(make.STYLES)])
            self.assertTrue(all(make.fits(*pair) for pair in pairs))
            self.assertLess(len(pairs), len(make.STYLES) + 6)

    def test_the_same_sheet(self):
        """What `each` leaves out is the sheet of another style: only what is painted of it differs."""
        for style, one in make.STYLES.items():
            if one.get("same", style) != style:
                for seed in SEEDS:
                    first, second = (make.sheet("plate", name, seed)[0] for name in (one["same"], style))
                    self.assertEqual(first.out, second.out)
                    self.assertEqual({k: v for k, v in first.labels.items() if k != "made"}, {k: v for k, v in second.labels.items() if k != "made"})

    def test_labels(self):
        self.each("all_labels")

    def all_labels(self, s, _):
        labels = json.loads(make.in_lines(s.labels))
        self.assertEqual(labels, json.loads(json.dumps(s.labels)), "the file with one line for each says the same")
        self.values(labels)
        self.places(labels)
        self.words(s, labels)
        self.spots(s, labels)

    def values(self, labels):
        """A number is the distance of its points on the paper, or its round is as large."""
        table = next((one["text"] for one in labels["others"] if one["kind"] == "table"), None)
        for one in labels["sizes"]:
            k = labels["points_per_unit"] * labels["views"][one["view"]].get("times", 1)
            if "letter" in one:
                self.assertIsNone(one["value"])
                self.assertRegex(one["text"], rf"(^|[ØR]){one['letter']}( |$)")
                number = table[1][table[0].index(one["letter"])]  # the first of the three parts is the one that is drawn
                one = {**one, "value": float(number), "text": number}
            drawn = one.get("drawn", one["value"])
            if one["kind"] == "depth":
                continue
            measures = one["measures"]
            if "circle" in measures:
                self.assertAlmostEqual((1 if one["kind"] == "radius" else 2) * measures["circle"][2] / k, one["value"], delta=0.03 / k, msg=one)
            else:
                way = [abs(a - b) / k for a, b in zip(*one["line"])]
                if one.get("broken"):  # a piece is missing on the paper
                    self.assertLess(max(way), drawn - 0.03 / k, one)
                    continue
                self.assertAlmostEqual(max(way), drawn, delta=0.03 / k, msg=one)
                points = [abs(a - b) / k for a, b in zip(*measures["points"])]
                self.assertTrue(any(abs(n - drawn) < 0.03 / k for n in points), one)
            if labels["made"].get("style") in BY_HAND_STYLES:
                self.assertAlmostEqual(read(one["text"]), one["value"], 9, one)
                if "crossed" in one:
                    self.assertAlmostEqual(read(one["crossed"]["text"]), one["crossed"]["value"], 9, one)
                    self.assertNotAlmostEqual(one["crossed"]["value"], one["value"], 6)
                continue
            said = re.search(r"(\d*\.?\d+)(?: THRU(?: ALL)?)?(?: BC)?(?: \d (?:PLCS|PLACES)| TYP)?$", one["text"])
            self.assertAlmostEqual(float(said[1]), one["value"], 9, one)

    def places(self, labels):
        """All is on the page, no words lie on others, and what is no view is beside the views."""
        wide, high = labels["page"]["width"], labels["page"]["height"]
        views, sizes = ([one["box"] for one in labels[k]] for k in ("views", "sizes"))
        others = [one for one in labels["others"] if one["kind"] != "frame"]
        for box in views + sizes + [one["box"] for one in others]:
            self.assertTrue(0 <= box[0] < box[2] <= wide and 0 <= box[1] < box[3] <= high, box)
        for i, a in enumerate(sizes):
            for b in sizes[i + 1:] + [one["box"] for one in others]:
                self.assertTrue(apart(a, b), (a, b))
        for i, a in enumerate(views):
            for b in views[i + 1:] + [one["box"] for one in others]:
                self.assertTrue(apart(a, b), (a, b))

    def words(self, s, labels):
        """Each piece of text in the PDF stands in a label; and where letters are no text, there is ink at each size."""
        drawn = "\n".join(s.out)
        found = [re.sub(r"\\(.)", r"\1", t) for t in re.findall(r"\(((?:[^()\\]|\\.)*)\) Tj", drawn)]
        letter = {font.code(c): c for c in [" ", *letters.ALL]}
        found += ["".join(letter[int(t[i:i + 4], 16)] for i in range(0, len(t), 4)) for t in re.findall(r"<([0-9A-F]+)> Tj", drawn)]
        said = json.dumps([labels["sizes"], labels["others"]], ensure_ascii=False)
        for words in found:
            self.assertIn(words, said)
        if s.letters in ("helvetica", "font"):
            self.assertGreater(len(found), len(labels["sizes"]))
            return
        inked = sorted(s.shown(float(x), float(y)) for x, y in re.findall(r"(-?[\d.]+) (-?[\d.]+) [ml]\b", drawn))
        for one in labels["sizes"]:
            a, b, c, d = one["box"]
            self.assertGreaterEqual(sum(b <= y <= d for _, y in inked[bisect.bisect_left(inked, [a]):bisect.bisect_right(inked, [c, math.inf])]), 2 * len(one["text"].replace(" ", "")), one)

    def spots(self, s, labels):
        """Each piece of text in the PDF begins in the box of a label that has these words."""
        letter = {font.code(c): c for c in [" ", *letters.ALL]}
        boxes = [(one["box"], json.dumps(one, ensure_ascii=False)) for one in labels["sizes"] + labels["others"]]
        for x, y, plain, coded in re.findall(r"(-?[\d.]+) (-?[\d.]+) Tm (?:\(((?:[^()\\]|\\.)*)\)|<([0-9A-F]+)>) Tj", "\n".join(s.out)):
            words = "".join(letter[int(coded[i:i + 4], 16)] for i in range(0, len(coded), 4)) if coded else re.sub(r"\\(.)", r"\1", plain)
            x, y = s.shown(float(x), float(y))
            self.assertTrue(any(words in said and a - 0.1 <= x <= c + 0.1 and b - 0.1 <= y <= d + 0.1 for (a, b, c, d), said in boxes), (words, x, y))
    def test_the_full_sheets(self):
        """Those in the repository are what the command makes, and their labels are right."""
        for ribs, left_out in ((14, 0), (6, 2)):
            with self.subTest(ribs):
                s, _ = make.full(ribs, left_out)
                self.assertTrue((HERE.parent / "full" / f"full-{ribs}-{left_out}-0.pdf").read_bytes() == s.pdf(), "make it again")
                labels = json.loads(make.in_lines(s.labels))
                self.values(labels)
                self.words(s, labels)

    def test_the_font(self):
        """Its tables have the sums that they say, and with its table of letters each letter leads to its shape."""
        for own_table in (True, False):
            data, wide = font.font(0.5, 0.09, own_table)
            self.assertEqual(font.total(data), 0xB1B0AFBA)
            rows = [struct.unpack(">4sIII", data[12 + 16 * i:28 + 16 * i]) for i in range(struct.unpack(">H", data[4:6])[0])]
            tables = {name.decode(): data[at:at + long] for name, _, at, long in rows}
            for name, said, at, long in rows:
                if name != b"head":  # it holds the sum of the whole
                    self.assertEqual(font.total(data[at:at + long]), said, name)
            self.assertEqual("cmap" in tables, own_table)
            self.assertEqual(len(tables["hmtx"]), 4 * len(wide))
            self.assertEqual(struct.unpack(">I", tables["loca"][-4:])[0], len(tables["glyf"]))

    def test_troubles_of_pictures(self):
        """A trouble of pictures is no style of the tables, and gives a picture with the same bytes each time; its heads are slim, on heavy lines."""
        for name, trouble in make.PICTURES.items():
            self.assertNotIn(name, make.STYLES)
            self.assertEqual(trouble["picture"], "screen")
            first, second = (make.save(tempfile.mkdtemp(), "one", *make.sheet("bracket", name, 3), "words").read_bytes() for _ in range(2))
            self.assertEqual(first, second)
            self.assertEqual(first[:8], b"\x89PNG\r\n\x1a\n")
        look = make.looks("slim-heads", make.Luck("bracket/slim-heads/3"))
        self.assertGreater(look["thin"], 0.7 * look["thick"])
        self.assertLess(look["arrow"], look["size"])
        self.assertEqual(make.looks("dots", make.Luck("bracket/dots/2"))["arrows"], "dot")
        for seed in range(9):  # 80 to 90 degrees, and no longer than half a letter
            look = make.looks("wide-heads", make.Luck(f"bracket/wide-heads/{seed}"))
            self.assertTrue(40 < math.degrees(look["spread"]) <= 45 and look["arrow"] < 0.55 * look["size"], look["arrow"])
        # The words of the watermark are pale, wide lines; without it the sheet is as it was.
        pale = [line for line in make.sheet("bracket", "watermark", 3)[0].out if line.endswith(" S") and float(line.split()[0]) > 10]
        self.assertGreater(len(pale), 6)
        self.assertFalse(any(make.looks(style, make.Luck(style))["watermark"] for style in make.STYLES))
        # A lump has eight corners, a head three: there are as many of them as of heads, or one more.
        shapes = [line.count(" l") for line in make.sheet("bracket", "worn-heads", 4)[0].out if line.endswith(" h f")]
        self.assertIn(shapes.count(7) - shapes.count(2), (0, 1))
        self.assertGreaterEqual(shapes.count(7), 10)
        # A dot is a filled round of 24 corners, and no line of an arrow head is drawn.
        sheet = make.sheet("bracket", "dots", 2)[0]
        rounds = [line for line in sheet.out if line.endswith(" h f") and line.count(" l") == 23]
        self.assertGreaterEqual(len(rounds), 2 * 9)
        # Those in colours have one width for all lines; one colour is the same sheet once more; the stamp is on the sheet and names itself.
        for name in ("coloured-sizes", "coloured-edges", "one-colour", "red-stamp"):
            look = make.looks(name, make.Luck("bracket/x"))
            self.assertEqual((look["thin"], look["colours"]), (look["thick"], True), name)
        self.assertTrue(any(o["kind"] == "stamp" for o in make.sheet("bracket", "red-stamp", 1)[0].labels["others"]))

    def test_a_picture(self):
        """The screenshot and the scan show the same sheet, and the labels lead to the ink: at the words, and at the ends of each size."""
        for part in ("bracket", "bushing"):
            for seed in (1, 5):
                screen, scan = (make.sheet(part, style, seed)[0] for style in ("screenshot", "scan"))
                self.assertEqual(screen.out, scan.out)
                for s in (screen, scan):
                    data, end, said = raster.picture(s, "words", make.Luck("words"))
                    wide, high, (a, b, c, d, e, f) = said["width"], said["height"], said["matrix"]
                    if end == ".png":
                        rows = zlib.decompress(data[data.index(b"IDAT") + 4:-16])
                        light = lambda x, y: rows[y * (wide + 1) + 1 + x]
                    elif b"/BitsPerComponent 8" in data:
                        at = data.index(b"stream\n", data.index(b"/Image")) + 7
                        light = lambda x, y: data[at + y * wide + x]
                    else:
                        at, long = data.index(b"stream\n", data.index(b"/Image")) + 7, -(-wide // 8)
                        light = lambda x, y: 255 * (data[at + y * long + x // 8] >> (7 - x % 8) & 1)

                    def darkest(x1, y1, x2, y2):
                        spots = [(a * x + c * y + e, b * x + d * y + f) for x in (x1, x2) for y in (y1, y2)]
                        us, vs = zip(*spots)
                        return min(light(x, y) for x in range(max(0, int(min(us))), min(wide, int(max(us)) + 1)) for y in range(max(0, int(min(vs))), min(high, int(max(vs)) + 1)))
                    for one in s.labels["sizes"]:
                        self.assertLess(darkest(*one["box"]), 110, (part, end, one))
                        for x, y in one["line"] or ():
                            self.assertLess(darkest(x - 1.5, y - 1.5, x + 1.5, y + 1.5), 160, (part, end, one))
                    if end == ".png":
                        self.assertEqual(darkest(2, 2, 8, 8), 255, "nothing in the corner of the page")

    def test_the_pdf_can_be_read(self):
        """The table of the file leads to each object, and the page has its size."""
        self.each("table_of_the_file", [3])

    def table_of_the_file(self, s, _):
        data = s.pdf()
        at = int(re.search(rb"startxref\n(\d+)", data)[1])
        for i, place in enumerate(re.findall(rb"(\d{10}) 00000 n", data[at:]), 1):
            self.assertTrue(data[int(place):].startswith(b"%d 0 obj" % i))


if __name__ == "__main__":
    unittest.main()
