#!/usr/bin/env python3
"""The round trip of look_trip.py with two ends of dimension lines that SolidCraft does not draw: a thick slash of two filled triangles (#577) and an
open arrow of 90 degrees (#578). SolidCraft draws the sheet, and here only its ends are drawn anew in the PDF, in the form and size in which
CADCraft draws them (tests/cadcraft/plain-tick.pdf, plain-open-90.pdf).

python3 tools/roundtrip/wide_ends.py <package folder pdf2sc-open> <folder> [--parts 0-29]

"own lines": from the looks slash and open. In a narrow place SolidCraft's line runs on through both tips there (#562). "cut lines": from the usual look, and
each line ends at its tips, as CADCraft's do. The thin slash and the narrow open arrow on the same lines stand beside them. Original code."""

import argparse
import collections
import math
import pathlib
import re
import sys
import zlib

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE)]
import look_trip  # noqa: E402
from sheet_look import LOOKS  # noqa: E402

# Millimetres on the paper.
SLASH, WIDE = 3.5, 0.4375
LEG = 3.5 / math.sqrt(2)
NARROW = (3.0, 0.529)  # an open arrow of SolidCraft: how long, and half of how wide
NEAR = 1e-3
N = r"(-?[\d.]+) (-?[\d.]+)"
STROKE = re.compile(rf"{N} m\n{N} l\nS\n")
HEAD = re.compile(rf"{N} m\n{N} l\n{N} l\nh\nf\*\n")
OPEN = re.compile(rf"{N} m\n{N} l\n{N} l\nS\n")
# Each look: the one of SolidCraft that it is made from, and its ends.
WAYS = {"own lines, slash": ("slash", None), "own lines, thick slash": ("slash", "thick"), "own lines, open": ("open", None), "own lines, open-90": ("open", "open-90"),
        "cut lines, slash": ("usual", "slash"), "cut lines, thick slash": ("usual", "thick"), "cut lines, open": ("usual", "open"), "cut lines, open-90": ("usual", "open-90")}


def points(m):
    numbers = list(map(float, m.groups()))
    return list(zip(numbers[::2], numbers[1::2]))


def turned(way, degrees):
    a = math.radians(degrees)
    return way[0] * math.cos(a) - way[1] * math.sin(a), way[0] * math.sin(a) + way[1] * math.cos(a)


def on(p, way, far):
    return p[0] + way[0] * far, p[1] + way[1] * far


def way_of(a, b):
    long = math.dist(a, b)
    return (b[0] - a[0]) / long, (b[1] - a[1]) / long


def path(corners, end):
    first, *rest = (f"{x:.5f} {y:.5f}" for x, y in corners)
    return f"{first} m\n" + "".join(f"{p} l\n" for p in rest) + end


def drawn(kind, tip, way):
    """One end at this tip; `way` points out of its line over the tip."""
    slant = turned(way, 45)
    low, high = on(tip, slant, -SLASH / 2), on(tip, slant, SLASH / 2)
    if kind == "slash":
        return path([low, high], "S\n")
    if kind == "thick":
        side = turned(slant, 90)
        a, b, c, d = on(low, side, WIDE / 2), on(low, side, -WIDE / 2), on(high, side, -WIDE / 2), on(high, side, WIDE / 2)
        return path([d, c, b], "h\nf*\n") + path([a, d, b], "h\nf*\n")
    if kind == "open":
        foot, side = on(tip, way, -NARROW[0]), turned(way, 90)
        legs = [on(foot, side, s * NARROW[1]) for s in (1, -1)]
    else:
        legs = [on(tip, turned(way, 180 + s * 45), LEG) for s in (1, -1)]
    return "".join(path([leg, tip], "S\n") for leg in legs)


def redrawn(text, source, kind):
    """(the content of the page with these ends, how many there are)."""
    count = 0

    def slash(m):
        nonlocal count
        a, b = points(m)
        if abs(math.dist(a, b) - 3) > NEAR or min(abs(a[0] - b[0]), abs(a[1] - b[1])) < NEAR:
            return m[0]
        count += 1
        return drawn(kind, ((a[0] + b[0]) / 2, (a[1] + b[1]) / 2), turned(way_of(a, b), -45))

    def head(m):
        nonlocal count
        a, b, c = points(m)
        tip, left, right = (b, a, c) if source == "open" else (a, b, c)
        foot = (left[0] + right[0]) / 2, (left[1] + right[1]) / 2
        if abs(math.dist(tip, foot) - NARROW[0]) > NEAR or abs(math.dist(left, right) - 2 * NARROW[1]) > 2 * NEAR:
            return m[0]
        count += 1
        tips.append((tip, foot))
        return drawn(kind, tip, way_of(foot, tip))

    def line(m):
        """A line that stops at the back of a head goes on to its tip, and one that goes through a tip is cut there."""
        ends = points(m)
        ends = [next((tip for tip, foot in tips if math.dist(p, foot) < 2 * NEAR), p) for p in ends]
        (a, b), long = ends, math.dist(*ends)
        if long < 2 * NEAR:
            return m[0]
        way, cuts = way_of(a, b), []
        for tip, foot in tips:
            out = way_of(foot, tip)
            s = (tip[0] - a[0]) * way[0] + (tip[1] - a[1]) * way[1]
            if abs(way[0] * out[1] - way[1] * out[0]) < 0.01 and math.dist(tip, on(a, way, s)) < 0.01 and 0.01 < s < long - 0.01:
                cuts.append(s)
        stops = [a, *(on(a, way, s) for s in sorted(cuts)), b]
        return "".join(path(pair, "S\n") for pair in zip(stops, stops[1:]))

    tips = []
    if source == "slash":
        return STROKE.sub(slash, text), count
    if source == "open":
        return OPEN.sub(head, text), count
    HEAD.sub(head, text)
    text, count = STROKE.sub(line, text), 0
    return HEAD.sub(head, text), count


def rewrite(pdf, source, kind):
    """Puts the new content behind the old one, as PDF's incremental updates do (ISO 32000-1, 7.5.6)."""
    data = pdf.read_bytes()
    for m in re.finditer(rb"(\d+) 0 obj\n<<\n  /Length (\d+)\n  /Filter /FlateDecode\n>>\nstream\n", data):
        text = zlib.decompress(data[m.end():m.end() + int(m[2])])
        if b"/OC /L2 BDC" in text:
            break
    else:
        raise ValueError(f"{pdf.name}: no page content as SolidCraft writes it")
    new, count = redrawn(text.decode("latin-1"), source, kind)
    if not count:
        raise ValueError(f"{pdf.name}: no end was found")
    body, number = zlib.compress(new.encode("latin-1")), int(m[1])
    before = re.search(rb"startxref\n(\d+)\n%%EOF\s*$", data)[1].decode()
    trailer = re.search(rb"trailer\n<<\n(.*?)>>\nstartxref", data, re.S)[1].decode("latin-1")
    data += b"\n"
    at = len(data)
    data += f"{number} 0 obj\n<< /Length {len(body)} /Filter /FlateDecode >>\nstream\n".encode() + body + b"\nendstream\nendobj\n"
    table = len(data)
    data += f"xref\n{number} 1\n{at:010} 00000 n \ntrailer\n<<\n{trailer}  /Prev {before}\n>>\nstartxref\n{table}\n%%EOF\n".encode("latin-1")
    pdf.write_bytes(data)


class WideTrip(look_trip.Trip):
    def sheet(self, name, look):
        pdf, sheet = super().sheet(re.sub(r"\W+", "-", name), look)
        source, kind = WAYS[name]
        if kind:
            rewrite(pdf, source, kind)
        return pdf, sheet


def base(name):
    return LOOKS[WAYS[name][0]]


def one_part(job):
    return look_trip.one_part(job, WideTrip, base)


def main():
    ask = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("folder", type=pathlib.Path)
    ask.add_argument("--parts", type=look_trip.numbers, default=list(range(30)))
    said = ask.parse_args()
    folder = said.folder.resolve()
    folder.mkdir(parents=True, exist_ok=True)
    rows = look_trip.trips({n: list(WAYS) for n in said.parts}, folder, said.package.resolve(), lambda line: print(line, flush=True), one_part).values()
    print("\n| Look | " + " | ".join(look_trip.STATES) + " |\n|---|" + "---|" * len(look_trip.STATES))
    for name in WAYS:
        mine = collections.Counter(r["is"] for r in rows if r["look"] == name)
        print(f"| {name} | " + " | ".join(str(mine[s] or "") for s in look_trip.STATES) + " |")


if __name__ == "__main__":
    main()
