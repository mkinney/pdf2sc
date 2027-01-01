"""Ordinary parts for the round trip in all looks of SolidCraft's drawings (#554), each from its number alone: plates with holes and slots, blocks
with steps and pockets, turned parts. Every second three of them have inch sizes, in sixteenths; the others millimetres, some with one decimal. No real part
stands behind them. Original code.
Usage: python3 tools/roundtrip/look_parts.py <empty folder> <how many> [<first number>]"""

import pathlib
import random
import sys

from cad import run
from own_parts import box, corners, hole, plate, rounds, shaft, slot

SIXTEENTH = 25.4 / 16
PLAIN = -1  # the number of the smallest one: a plate of 60 x 40 x 10 mm with one hole, to show a fault


class Dice(random.Random):
    """Sizes by chance: millimetres, some with one decimal, or sixteenths of an inch."""

    def __init__(self, number, inch):
        super().__init__(f"look {number}")
        self.step = SIXTEENTH if inch else 1.0

    def size(self, low, high, of=1):
        """A size between these millimetres; a multiple of `of` steps."""
        step = self.step * of
        if of == 1 and step == 1 and self.yes(0.4):  # a decimal mark has to stand somewhere on the sheets in mm too
            return round(self.uniform(low, high) * 2) / 2 if self.yes(0.5) else round(self.uniform(low, high), 1)
        return round(max(1, round(self.uniform(low, high) / step)) * step, 5)

    def yes(self, share):
        return self.random() < share


def even(value):
    return round(value, 5)


def flat(d):
    """A plate with holes at its corners or in a row, and a bore or a slot or both."""
    a, b, h = d.size(90, 160, 2), d.size(50, 90, 2), d.size(5, 14)
    m, wide = d.size(8, 12), d.size(4, 8)
    out = plate(a, b, h)
    if d.yes(0.3):
        out.append(rounds(corners(a, b, h), d.size(4, 7)))
    spots = [(x, y) for x in (m, even(a - m)) for y in (m, even(b - m))]
    out += [hole(x, y, 0, wide, h) for x, y in d.choice((spots, spots, [spots[0], spots[3]]))]
    bore, cut = d.choice(((True, True), (True, False), (False, True)))
    if bore:
        out.append(hole(d.size(0.28 * a, 0.34 * a), even(b / 2), 0, d.size(12, 0.3 * b), h))
    if cut:
        out += slot(d.size(0.58 * a, 0.62 * a), d.size(0.72 * a, 0.78 * a), even(b / 2), d.size(8, 12, 2), h)
    return out


def block(d):
    """A block with a step on one side, a pocket or a groove in the lower side, and a hole."""
    a, b, low, up = d.size(70, 140, 2), d.size(40, 80, 2), d.size(14, 30), d.size(8, 25)
    wide = d.size(0.3 * a, 0.42 * a)
    out = [box(0, 0, 0, a, b, low), box(0, 0, low, wide, b, up, "join")]
    x, long, deep = even(wide + d.size(8, 12)), d.size(0.2 * a, 0.28 * a), d.size(4, 0.6 * low)
    if d.yes(0.6):  # a pocket that is closed on all sides
        y, across = d.size(7, 11), d.size(0.4 * b, 0.55 * b)
        out.append(box(x, y, even(low - deep), long, across, deep, "cut"))
    else:
        out.append(box(x, 0, even(low - deep), long, b, deep, "cut"))
    size, high = d.size(6, 10), even(low + up)
    at = d.size(0.4 * wide, 0.6 * wide), d.size(0.35 * b, 0.65 * b)
    if d.yes(0.3):
        deep = d.size(8, 0.7 * high)
        out.append(hole(*at, even(high - deep), size, deep))
    else:
        out.append(hole(*at, 0, size, high))
    return out


def turned(d):
    """A stepped shaft, three times out of four with a bore, through or blind."""
    count = d.choice((2, 3, 3))
    wide = sorted({d.size(20, 64, 2) for _ in range(count)})
    d.shuffle(wide)
    steps = [(w, d.size(10, 40)) for w in wide]
    out, long = shaft(*steps), even(sum(s[1] for s in steps))
    if d.yes(0.75):
        size = d.size(6, 0.6 * min(wide))
        deep = long if d.yes(0.5) else d.size(0.3 * long, 0.7 * long)
        out.append(hole(0, 0, 0, size, deep, "X"))
    return out


KINDS = (flat, block, turned)


def is_inch(number):
    return number != PLAIN and number // len(KINDS) % 2 == 1


def name_of(number):
    if number == PLAIN:
        return "plain"
    return f"{number:03}-{KINDS[number % len(KINDS)].__name__}-{'inch' if is_inch(number) else 'mm'}"


def part(number):
    """The commands that make the part with this number."""
    if number == PLAIN:
        return [*plate(60, 40, 10), hole(18, 15, 0, 12, 10)]
    return KINDS[number % len(KINDS)](Dice(number, is_inch(number)))


def write(folder, number):
    """The STEP file of this part."""
    file = pathlib.Path(folder).resolve() / f"{name_of(number)}.step"
    run([*part(number), ("file.export_step", {"path": str(file)})])
    return file


if __name__ == "__main__":
    pathlib.Path(sys.argv[1]).mkdir(parents=True, exist_ok=True)
    first = int(sys.argv[3]) if len(sys.argv) > 3 else 0
    print(f"{len([write(sys.argv[1], n) for n in range(first, first + int(sys.argv[2]))])} files")
