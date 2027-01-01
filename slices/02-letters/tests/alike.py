"""Words of a drawing with letters and digits that look alike (O and 0, I, l and 1, S and 5, B and 8, Z and 2, G and 6), in each open
font, each face of single strokes and four hands (#309). None may be wrong without a mark, whatever the shape alone says.

    python3 -I slices/02-letters/tests/alike.py [--ask <the example ask>] [--worst 40]

It draws the words as doors.py draws those of tests/signs, asks the example `ask`, and compares the letters. The size of a letter is
not judged (`x` and `X`). It shares no code with the reader. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import doors  # noqa: E402

WORDS = """NO.10 NO.12 NO.10-32 NO.25 NO.2 NO.8 NO R10 R1 R100 R0.50 R0.2 R1.5 R5 R8 M10 M1.6 M8 M10X1.5 SR10 10MM 11MM 10X
2X 5X UN UNC UNF 20UNC 2B THRU 10THRU DIA DIA.50 SLOT 5SLOTS BOSS BASE SIZE ZINC GAGE EDGE B-B S-S G-G Z-Z O-O I-I 8-8 5-5
A1 B1 O1 S5 B8 Z2 G6 H11 REV0 NOTE1 HOLE8 10 100 101 0.10 1.01 205 58 85 60 26 0.625 Ø10 Ø0.5 Ø1.0 Ø5 Ø58 BOLT TITLE""".split()
WAYS = (("plain", 0), ("plain", 1), ("slanted", 0), ("unsteady", 0))


def cases(s):
    """(who wrote it, the word, the lines of its page)"""
    number = 0
    for word in WORDS:
        c = {"text": word, "sign": word, "way": 0, "trouble": "clean", "turned": False}
        for face in s.faces.FONTS:
            if all(s.faces.font(face).has(ch) for ch in word):
                yield face, word, doors.drawn(number, shapes=doors.by_letter(s, face, c))
                number += 1
        for face in s.faces.CAD:
            yield face, word, doors.drawn(number, doors.cad_line(s, face, word), half=s.faces.CAD[face][2])
            number += 1
        for trouble, way in WAYS:
            yield "hand", word, doors.drawn(number, s.hand.by_hand(s.cases.line_of(word, way), f"{word}/{way}", trouble))
            number += 1


def grade(word, said):
    texts = doors.in_order(said["texts"])
    got = "".join("".join(t["letters"].split()) for t in texts)
    same = got.upper() == word.upper()
    if not texts or not all(map(doors.sure, texts)) or "\ufffd" in got:
        return "right, marked" if same else "marked", got
    return "right" if same else "WRONG", got


def main():
    ask = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    ask.add_argument("--ask", default=str(doors.ROOT / "target/release/examples/ask"))
    ask.add_argument("--signs", default=str(doors.ROOT / "tests/signs"))
    ask.add_argument("--worst", type=int, default=40)
    given = ask.parse_args()
    s = doors.Signs(given.signs)
    all_cases = list(cases(s))
    pack = doors.ROOT / "target/letters/alike.pack"
    pack.parent.mkdir(parents=True, exist_ok=True)
    pack.write_text("\n".join(line for _, _, lines in all_cases for line in lines) + "\n", encoding="utf-8")
    done = subprocess.run([given.ask, pack], capture_output=True, text=True, encoding="utf-8")
    if done.returncode:
        sys.exit(done.stderr.strip())
    counts, wrong = collections.Counter(), []
    for (who, word, _), line in zip(all_cases, done.stdout.splitlines(), strict=True):
        what, got = grade(word, json.loads(line))
        counts[what] += 1
        if what == "WRONG":
            wrong.append(f"  {who}: {word} is read as a sure {got}")
    print(f"{len(all_cases)} words: " + ", ".join(f"{counts[g]} {g}" for g in ("right", "right, marked", "marked", "WRONG")))
    print("\n".join(sorted(wrong)[:given.worst]))
    sys.exit(1 if wrong else 0)


if __name__ == "__main__":
    main()
