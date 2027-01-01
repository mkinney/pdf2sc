"""Sheets of one block whose note at the hole is in English, in Chinese or in German (#495): the same part in each.

python3 -I tests/sheets/tongues.py <form> [--seed 0] [--out folder]    three files, as make.py writes them
python3 -I tests/sheets/tongues.py --list                              the forms, and what has to come out

A form is named by what the note says and its language: `en`, `zh`, `de`. The notes of NOT_SURE say something that no reader may pass over
in silence: a word that is not in the table, not through, through to the pocket. The truth also has `note`: what a person reads in it. The
looks and the pen are those of notes.py, and one seed gives one look in all languages. The Chinese signs are those of a real font under the
Open Font License, cut down to the signs of these notes (fonts/README.md). Parts, numbers and notes are made up. No one who speaks the
languages from home has looked at the words. Original code, no packages.
"""

import argparse
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from cut_font import objects  # noqa: E402
from dual import Rows  # noqa: E402
from letters import CBORE, DEEP, DEG, DIA  # noqa: E402
from make import in_lines  # noqa: E402
from notes import Form  # noqa: E402
from notes import sheet as noted  # noqa: E402
from paper import Paper  # noqa: E402

LANGUAGES = {"en": "English", "zh": "Chinese", "de": "German"}
HOLE, BORE, LOW, SINK, DEPTH = 6.6, 10.5, 5, 12.6, 12
# The signs in the font, in its order. A new sign goes to the end, and the font is cut once more.
SIGNS = "完全贯穿通孔深度沉埋头不底至腔未盲钻螺纹倒角半径直典型两侧面均匀分布剖视图比例厚材料公差"
O = f"{DIA}6.6"
K = f"{DIA}6,60"  # as a German sheet has it
THROUGH, BLIND = ((HOLE, None),), ((HOLE, DEPTH),)
MOUTH, CONE = ((BORE, LOW), (HOLE, None)), ((SINK, (SINK - HOLE) / 2), (HOLE, None))
# What the note says: (what is cut, at how many holes, the words in each language with / between two rows).
SURE = {
    "through": (THROUGH, 1, {"en": f"{O} THRU ALL", "zh": f"{O} 完全贯穿", "de": f"{K} DURCH"}),
    "through-hole": (THROUGH, 1, {"en": f"{O} THRU", "zh": f"{O} 通孔", "de": f"{K} DURCHGANGSBOHRUNG"}),
    "four": (THROUGH, 4, {"en": f"4X {O} THRU", "zh": f"4-{O} 贯穿", "de": f"4X {K} DURCH"}),
    "blind": (BLIND, 1, {"en": f"{O} {DEEP}12", "zh": f"{O} 深12", "de": f"{K} TIEFE 12"}),
    "blind-behind": (BLIND, 1, {"en": f"{O} X 12 DEEP", "zh": f"{O} 深度 12", "de": f"{K} 12 TIEF"}),
    "bore": (MOUTH, 4, {"en": f"4 x {O} THRU ALL/{CBORE} {DIA}10.5 {DEEP} 5", "zh": f"4 x {O} 完全贯穿/{CBORE} {DIA}10.5 {DEEP} 5", "de": f"4 x {K} DURCH/{CBORE} {DIA}10.5 {DEEP} 5"}),
    "bore-words": (MOUTH, 1, {"en": f"{O} THRU/C'BORE {DIA}10.5 X 5 DEEP", "zh": f"{O} 贯穿/沉孔 {DIA}10.5 深5", "de": f"{K} DURCH/ZYLINDERSENKUNG {DIA}10,5 5 TIEF"}),
    "sink": (CONE, 1, {"en": f"{O} THRU/CSK {DIA}12.6 X 90{DEG}", "zh": f"{O} 贯穿/埋头孔 {DIA}12.6 X 90{DEG}", "de": f"{K} DURCH/SENKUNG {DIA}12,6 X 90{DEG}"}),
}
# The same four holes have a counterbore in each face, and each note stands at the view of its own face: neither takes the place of the other.
FACES = ((12.5, 4), (HOLE, 30 - LOW), (BORE, None))
AT_FACES = {"en": f"4 X {O} THRU ALL", "zh": f"4 X {O} 完全贯穿", "de": f"4 X {K} DURCH"}
NOT_SURE = {
    "unknown-word": (BLIND, 1, {"en": f"{O} 12 DEEP WHAT", "zh": f"{O} 深12 底孔", "de": f"{K} 12 TIEF WOZU"}),
    "not-through": (BLIND, 1, {"en": f"{O} NOT THRU", "zh": f"{O} 不贯穿", "de": f"{K} NICHT DURCH"}),
    "to-the-pocket": (BLIND, 1, {"en": f"{O} THRU TO POCKET", "zh": f"{O} 贯穿至腔", "de": f"{K} DURCH BIS TASCHE"}),
}


def is_sign(c):
    return c in SIGNS


class Signs(Paper):
    """Chinese signs in a font of their own, and all else as the sheet has it."""

    def pieces(self, words):
        out = []
        for c in words:
            if out and is_sign(out[-1][0]) == is_sign(c):
                out[-1] += c
            else:
                out.append(c)
        return out

    def wide(self, words, size=None):
        own = size or self.size
        return sum(len(p) * own if is_sign(p[0]) else super(Signs, self).wide(p, size) for p in self.pieces(words))

    def text(self, x, y, words, size=None, turn=0):
        own, way = size or self.size, {0: (1, 0), 90: (0, 1)}[turn]
        for p in self.pieces(words):
            if is_sign(p[0]):
                data = (HERE / "fonts/NotoSansSC-cut.ttf").read_bytes()
                self.fonts["F3"] = lambda first: objects(first, data, SIGNS, "CUTSGN+NotoSansSC-Thin")
                shown = "".join(f"{SIGNS.index(c) + 1:04X}" for c in p)
                self.out.append(f"BT /F3 {own} Tf {way[0]} {way[1]} {-way[1]} {way[0]} {x:.3f} {y:.3f} Tm <{shown}> Tj ET")
            else:
                super().text(x, y, p, size, turn)
            far = self.wide(p, size)
            x, y = x + far * way[0], y + far * way[1]


def forms():
    """The forms by name, and what a person reads in the note of each: its rounds, its depths, its angle, and at how many holes."""
    out, read = {}, {}
    for comes, some in (("part", SURE), ("mark", NOT_SURE)):
        for what, (cut, times, words) in some.items():
            sink = cut == CONE
            for tongue, said in words.items():
                name = f"{what}-{tongue}"
                out[name] = Form(f"{LANGUAGES[tongue]}: {said.replace('/', ' / ')}", comes, "mm", cut, ((said.replace("/", "\n"), HOLE, len(cut) - 1),),
                                 hidden=True, cone=(0, HOLE) if sink else (), times=times)
                read[name] = {"diameters": [HOLE, *(d for d, deep in cut[:-1])], "depths": [deep for _, deep in cut if deep and not sink],
                              "angle": 90 if sink else None, "count": times}
    for tongue, said in AT_FACES.items():
        name, mouths = f"both-faces-{tongue}", (f"{CBORE} 4 X {DIA}12.5 {DEEP} 4", f"{CBORE} 4 X {DIA}10.5 {DEEP} 5")
        notes = tuple((f"{said}\n{mouth}", HOLE, 1, {"view": view}) for mouth, view in zip(mouths, ("above", "below")))
        out[name] = Form(f"{LANGUAGES[tongue]}: {said} / {' and from below '.join(mouths)}", "part", "mm", FACES, notes, hidden=True, times=4,
                         views=("front", "side", "above", "below"), paper=(1684, 1191))
        read[name] = {"diameters": [HOLE, 12.5, HOLE, BORE], "depths": [4, LOW], "angle": None, "count": 4}
    return out, read


FORMS, READ = forms()


def sheet(name, seed=0):
    """(the sheet, the truth of its part, the part as it is drawn)"""
    s, truth, part = noted(name.rsplit("-", 1)[0], seed, FORMS[name], Rows, Signs)
    s.labels["made"]["note"] = name
    return s, truth | {"note": READ[name]}, part


def write(out, name, seed=0):
    """The three files; gives the path of the PDF."""
    s, truth, _ = sheet(name, seed)
    out = pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"tongue-{name}-{seed}.pdf"
    path.write_bytes(s.pdf())
    for what, said in (("truth", truth), ("labels", s.labels)):
        path.with_suffix(f".{what}.json").write_text(in_lines(said) + "\n", encoding="utf-8")
    return path


def main():
    ask = argparse.ArgumentParser(description="Makes one made-up test sheet whose note at the hole is in English, Chinese or German.")
    ask.add_argument("form", nargs="?", choices=FORMS, metavar="form")
    ask.add_argument("--seed", type=int, default=0, help="another number, another look of the same sheet")
    ask.add_argument("--out", default="target/sheets", help="the folder, by default target/sheets")
    ask.add_argument("--list", action="store_true", help="the forms")
    said = ask.parse_args()
    if said.list:
        print(*(f"{n:20} {form.about}: a {form.comes}" for n, form in FORMS.items()), sep="\n")
    elif said.form:
        print(write(said.out, said.form, said.seed))
    else:
        ask.error("name a form, or --list")


if __name__ == "__main__":
    main()
