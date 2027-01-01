"""The eight sheets of DraftForge (tests/draftforge, #115) as pairs for pairs.py (#492): as they are, with text, and with the same words as
the outlines of each typeface of tests/charts/fonts, at the same place and as wide: each letter a path (outlines), or each line of text (words).

python3 -I tests/sheets/pairs_draftforge.py --out target/draftforge-pairs
python3 -I tests/sheets/pairs.py --judge <program> --out target/draftforge-pairs --all --strict

It reads only what tools/draftforge/topdf.py writes: each line of text from BT to ET, in fonts with a table of their letters. All other
operators stay as they are. After ISO 32000. Original code, no packages.
"""

import argparse
import pathlib
import re
import sys
import unicodedata
import zlib

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import letters  # noqa: E402
import outlines  # noqa: E402
from pairs import FACES, NARROW  # noqa: E402

# In a stencil each letter has pieces, and a path that is a whole word does not say which of them belong together: 11 of 46 sizes are read.
IN_PIECES = ("StardosStencil",)
SHEETS = pathlib.Path(__file__).resolve().parents[1] / "draftforge"
OBJECT = re.compile(rb"(?<=\n)(\d+) 0 obj\n(.*?)\nendobj\n", re.S)
LINE = re.compile(r"BT (\S+ \S+ \S+ rg) (\S+) Tz (\S+) (\S+) \S+ \S+ (\S+) (\S+) Tm (.*?) ET")
RUN = re.compile(r"/F(\d) (\S+) Tf <([0-9a-f]*)> Tj")


def stream(data):
    head, body = data.split(b"\nstream\n", 1)
    return zlib.decompress(body[:int(re.search(rb"/Length (\d+)", head)[1])])


def parts_of(data):
    """({number: object}, the number of the page's operators, {font: {code: (letter, how wide)}})"""
    objects = {int(k): v for k, v in OBJECT.findall(data)}
    page = objects[3]
    fonts = {}
    for name, number in re.findall(rb"/F(\d) (\d+) 0 R", page):
        font = objects[int(number)]
        inner = objects[int(re.search(rb"/DescendantFonts\[(\d+) 0 R", font)[1])]
        widths = [float(w) for w in re.search(rb"/W\[1\[(.*?)\]\]", inner)[1].split()]
        table = stream(objects[int(re.search(rb"/ToUnicode (\d+) 0 R", font)[1])]).decode("ascii")
        rows = re.findall(r"^<([0-9a-f]{4})> <([0-9a-f]+)>$", table, re.M)
        fonts[name.decode()] = {int(a, 16): (bytes.fromhex(b).decode("utf-16-be"), widths[int(a, 16) - 1]) for a, b in rows}
    return objects, int(re.search(rb"/Contents (\d+) 0 R", page)[1]), fonts


def known(face, letter):
    """A letter that can be drawn. Names have some that neither the typeface nor letters.py has: they lose their accent, or are an O. Any
    other sign may belong to a size, so without it there is no pair."""
    for c in (letter, unicodedata.normalize("NFKD", letter)[0]):
        if c == " " or face.has(c) or c in letters.GRID:
            return c
    assert unicodedata.category(letter)[0] in "LM", f"no outline for {letter!r}"
    return "O"


def drawn(operators, fonts, face, narrow, shapes_of=outlines.shapes_of):
    """The operators with outlines in the place of each line of text."""
    def one(line):
        fill, stretch, co, si, x, y, runs = line.groups()
        words, long, size = "", 0.0, 0.0
        for font, size, codes in RUN.findall(runs):
            size = float(size)
            for i in range(0, len(codes), 4):
                letter, wide = fonts[font][int(codes[i:i + 4], 16)]
                words += known(face, letter)
                long += wide * size / 1000 * float(stretch) / 100
        place = float(x), float(y), float(co), float(si)
        return "\n".join([f"q {fill}", *shapes_of(face, words, long, size, place, narrow), "Q"])
    out, count = LINE.subn(one, operators)
    assert count and "BT" not in out, "a text that is written in another way"
    return out


def file_of(objects):
    out, places = bytearray(b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n"), []
    for number in sorted(objects):
        places.append(len(out))
        out += b"%d 0 obj\n" % number + objects[number] + b"\nendobj\n"
    table, size = len(out), len(objects) + 1
    out += b"xref\n0 %d\n0000000000 65535 f \n" % size + b"".join(b"%010d 00000 n \n" % p for p in places)
    return bytes(out + b"trailer\n<</Size %d/Root 1 0 R>>\nstartxref\n%d\n%%%%EOF\n" % (size, table))


def write(out):
    out.mkdir(parents=True, exist_ok=True)
    sheets = sorted(SHEETS.glob("*.pdf"))
    for i, path in enumerate(sheets):
        data = path.read_bytes()
        objects, page, fonts = parts_of(data)
        for k, name in enumerate(FACES):
            pair = f"{path.stem}-{name}"
            (out / f"{pair}.text.pdf").write_bytes(data)
            # The page names no font any more, as on a sheet whose program writes no text.
            bare = re.sub(rb"/Font<<.*?>>", b"", objects[3])
            for form, shapes_of in (("outlines", outlines.shapes_of), ("words", outlines.word_of)):
                if form == "words" and name in IN_PIECES:
                    continue
                operators = drawn(stream(objects[page]).decode("ascii"), fonts, outlines.face_of(name), NARROW[(i + k) % len(NARROW)], shapes_of)
                packed = zlib.compress(operators.encode("ascii"), 9)
                body = b"<</Filter/FlateDecode/Length %d>>\nstream\n" % len(packed) + packed + b"\nendstream"
                (out / f"{pair}.{form}.pdf").write_bytes(file_of({**objects, 3: bare, page: body}))
    return len(sheets) * len(FACES)


if __name__ == "__main__":
    ask = argparse.ArgumentParser(description="Makes the sheets of DraftForge with text and with drawn letters.")
    ask.add_argument("--out", type=pathlib.Path, default=pathlib.Path("target/draftforge-pairs"))
    print(f"{write(ask.parse_args().out)} pairs")
