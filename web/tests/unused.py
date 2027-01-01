"""Sheets with a text or a line that is in no size, for unused.mjs and passed-over.mjs (#189): those of the importer
(plugin/importer/ci/sheets.py), and a plate with one view whose thickness stands only in a text. All made up. Original code.
And the made angle bar with a picture behind it that is too large as PNG. Usage: python3 -I web/tests/unused.py <folder>; it also
writes unused.json: the name of each sheet and the words to be shown."""

import importlib.util
import json
import pathlib
import random
import re
import sys

sys.dont_write_bytecode = True
ROOT = pathlib.Path(__file__).resolve().parents[2]


def module(path):
    spec = importlib.util.spec_from_file_location(pathlib.Path(path).stem, ROOT / path)
    out = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(out)
    return out


pen, sheets, example = module("tests/drawings/pen.py"), module("plugin/importer/ci/sheets.py"), module("web/example.py")


def one_view(text=None, material="STEEL", beside="THRU"):
    """A plate of 100 x 60 with a hole, and no size that says how thick it is."""
    s = pen.Sheet(size=12).view(200, 260)
    s.edge([(0, 0), (100, 0), (100, 60), (0, 60)], close=True)
    s.hole(30, 20, 12)
    s.across((0, 0), (100, 0), -64, "100", 100)
    s.across((0, 0), (0, 60), 64, "60", 60)
    s.across((0, 0), (30, 0), -34, "30", 30)
    s.across((0, 0), (0, 20), 34, "20", 20)
    s.leader(30, 20, 6, 45, 60, f"\u00d812 {beside}", 12, told=beside)
    s.frame([("TITLE", "PLATE"), ("MATERIAL", material), ("DIMENSIONS IN", "MILLIMETERS"), ("SCALE", "1:1")])
    if text:
        s.text(560, 420, text)
    return s.pdf()


def with_text(text):
    s = example.draw()
    s.text(480, 520, text)
    return s.pdf()


def on_noise(sheet, wide=3000, high=2120):
    """The sheet with a picture behind it in which no two pixels are alike: no PNG of it is small."""
    objects = re.findall(rb"\d+ 0 obj\n(.*?)\nendobj\n", sheet.pdf(), re.DOTALL)
    objects[2] = objects[2].replace(b"/X1 6 0 R", b"/X1 6 0 R /Im 7 0 R")
    content = f"q {sheet.width} 0 0 {sheet.height} 0 0 cm /Im Do Q\nq 1 0 0 1 0 0 cm /X1 Do Q".encode()
    objects[3] = b"<< /Length %d >>\nstream\n%s\nendstream" % (len(content), content)
    pixels = random.Random(189).randbytes(wide * high * 3)
    head = f"<< /Type /XObject /Subtype /Image /Width {wide} /Height {high} /ColorSpace /DeviceRGB /BitsPerComponent 8 /Length {len(pixels)} >>"
    objects.append(head.encode() + b"\nstream\n" + pixels + b"\nendstream")
    data, places = b"%PDF-1.4\n", []
    for i, o in enumerate(objects, 1):
        places.append(len(data))
        data += b"%d 0 obj\n%s\nendobj\n" % (i, o)
    table = "".join(f"{p:010d} 00000 n \n" for p in places)
    end = f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n"
    return data + end.encode()


# Where the page has other words than the importer.
OURS = {"a line of 60.0 mm has no number": "has no number", "the sheet says more than one thing": "another value for the same sizes",
        "1 text that nobody can see": "(1)"}
THICK = ["THK 12", "12 THICK", "PLATE THICKNESS 12"]
MATERIALS = ["12 PLATE", "PL 12", "STEEL 12", "AL 6061 .5 THK"]  # looked for in the question for the thickness, which alone names 12 PLATE and STEEL 12
FRACTIONS = ['1/4" STEEL', "PL 1/4", "STEEL 1/4 IN"]  # each looks like a scale, and the sheet has another one
HOLES = ["ALL HOLES 5 DEEP", "HOLES M6 TAPPED", "BREAK ALL EDGES 1 X 45\u00b0"]


def main(out):
    out.mkdir(parents=True, exist_ok=True)
    known = {}

    def put(name, words, pdf):
        (out / f"{name}.pdf").write_bytes(pdf)
        known[name] = words

    for i, (code, words, _, pdf) in enumerate(sheets.with_more()):
        put(f"more-{i + 1}-{code}", OURS.get(words, words), pdf)
    for i, text in enumerate(THICK):
        put(f"thick-{i + 1}", text, one_view(text))
    put("thick-material", "STEEL, 12 THICK", one_view(material="STEEL, 12 THICK"))
    for i, text in enumerate(FRACTIONS):
        put(f"thick-fraction-{i + 1}", text, one_view(material=text))
    for i, text in enumerate(HOLES):
        put(f"holes-{i + 1}", text, with_text(text))
    put("thick-nowhere", None, one_view())
    put("nothing-more", None, sheets.with_nothing_more())
    for i, text in enumerate(MATERIALS):
        (out / f"material-{i + 1}.pdf").write_bytes(one_view(material=text))
    (out / "materials.json").write_text(json.dumps(MATERIALS))
    for deep in (10, 30):
        (out / f"deep-{deep}.pdf").write_bytes(one_view(beside=f"X {deep} DEEP"))
    (out / "noise.pdf").write_bytes(on_noise(sheets.bar()[0]))
    (out / "unused.json").write_text(json.dumps(known))


if __name__ == "__main__":
    main(pathlib.Path(sys.argv[1]))
