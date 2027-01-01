"""A made-up plate that stands aslant on the sheet, with its sizes along its sides (#361): 60 from the other side is a clean 09, and 86 is 98.

python3 -I tests/sheets/aslant.py [--seed 0] [--turn 30] [--black] [--out folder]    a PNG and its .labels.json

It is a picture for the reader (reader/tests/colored_pictures.rs) and no style, because no part of parts.py stands aslant. The sizes are green on
thin black edges, or all is black. Original code, no packages.
"""

import argparse
import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from paper import CAP, Paper  # noqa: E402
from raster import picture  # noqa: E402
from styles import Luck, looks  # noqa: E402

LONG, HIGH, ROUND = 86, 60, 24  # mm
K = 3.2  # points of the page for one of them


def sheet(seed=0, turn=30, black=False):
    words = f"plate/aslant/{seed}"
    look = looks("coloured-sizes", Luck(words))
    look |= {"sheet": words, "ink_sizes": (0, 0, 0) if black else (0, 0.6, 0.1), "arrows": "fill"}
    s = Paper(595, 595, look)
    co, si = math.cos(math.radians(turn)), math.sin(math.radians(turn))
    on = lambda u, v: (297 + (u - LONG / 2) * K * co - (v - HIGH / 2) * K * si, 297 + (u - LONG / 2) * K * si + (v - HIGH / 2) * K * co)
    line = lambda a, b, width: s.line(*on(*a), *on(*b), width)
    corners = [(0, 0), (LONG, 0), (LONG, HIGH), (0, HIGH)]
    for a, b in zip(corners, [*corners[1:], corners[0]]):
        line(a, b, look["thick"])
    s.ring(*on(LONG / 2, HIGH / 2), ROUND / 2 * K, look["thick"])
    s.ink(look["ink_sizes"])

    def size(value, a, b, way, angle, gap):
        """From corner to corner; `way`: to which side its line stands off."""
        off = lambda p, d: (p[0] + way[0] * d, p[1] + way[1] * d)
        for p in (a, b):
            line(off(p, 1), off(p, 14), look["thin"])
        p, q, words = on(*off(a, 12)), on(*off(b, 12)), str(value)
        s.tip(*p, math.degrees(math.atan2(p[1] - q[1], p[0] - q[0])))
        s.tip(*q, math.degrees(math.atan2(q[1] - p[1], q[0] - p[0])))
        long, wide = math.dist(p, q), s.wide(words)
        at = lambda t: (p[0] + (q[0] - p[0]) * t / long, p[1] + (q[1] - p[1]) * t / long)
        for start, end in ((0, long / 2 - wide / 2 - 4), (long / 2 + wide / 2 + 4, long)) if gap else ((0, long),):
            s.line(*at(start), *at(end), look["thin"])
        a, down = math.radians(angle), CAP / 2 * s.size if gap else -4
        x, y = at(long / 2)
        box = s.put(x - wide / 2 * math.cos(a) + down * math.sin(a), y - wide / 2 * math.sin(a) - down * math.cos(a), words, turn=angle)
        s.is_size(words, value, "length", box, [s.shown(*p), s.shown(*q)], (p, q), turn=angle)

    size(HIGH, (LONG, 0), (LONG, HIGH), (1, 0), turn - 90 if turn > 0 else turn + 90, True)
    size(LONG, (0, 0), (LONG, 0), (0, -1), turn, False)
    x, y = on(LONG / 2 + ROUND / 2 * math.cos(2.2), HIGH / 2 + ROUND / 2 * math.sin(2.2))
    away = math.atan2(y - on(LONG / 2, HIGH / 2)[1], x - on(LONG / 2, HIGH / 2)[0])
    end = x + 118 * math.cos(away), y + 118 * math.sin(away)
    s.tip(x, y, math.degrees(away) + 180)
    s.line(x, y, *end, look["thin"])
    side = 1 if end[0] > x else -1
    s.line(*end, end[0] + side * 12, end[1], look["thin"])
    words = f"Ø{ROUND}"
    s.put(end[0] + side * 16 - (s.wide(words) if side < 0 else 0), end[1] - CAP / 2 * s.size, words)
    s.ink((0, 0, 0))
    # Level words, so that the letters have a height to go by.
    s.put(40, 40, "PLATE 5 THICK, ALL SIZES IN MM")
    return s


def main():
    ask = argparse.ArgumentParser(description="A plate that stands aslant, as a picture.")
    ask.add_argument("--seed", type=int, default=0)
    ask.add_argument("--turn", type=float, default=30, help="degrees")
    ask.add_argument("--black", action="store_true", help="the sizes are black as well")
    ask.add_argument("--out", default="target/sheets")
    said = ask.parse_args()
    s = sheet(said.seed, said.turn, said.black)
    data, end, s.labels["picture"] = picture(s, "plate/aslant", Luck("plate/aslant"))
    out = pathlib.Path(said.out)
    out.mkdir(parents=True, exist_ok=True)
    path = out / f"plate-aslant{'-black' if said.black else ''}-{said.turn:g}{end}"
    path.write_bytes(data)
    path.with_suffix(".labels.json").write_text(json.dumps(s.labels) + "\n", encoding="utf-8")
    print(path)


if __name__ == "__main__":
    main()
