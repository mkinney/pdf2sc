"""The frame, three usual forms of a title block, the notes and the symbol of the projection, for the made-up sheets (#266). All names and
numbers are made up. Original code, no packages.
"""

import wording
from paper import PM

UNITS = {"mm": ["DIMENSIONS IN MILLIMETERS", "ALL DIMENSIONS IN MM", "UNITS: MM"], "inch": ["DIMENSIONS IN INCHES", "ALL DIMENSIONS IN INCHES", "UNITS: INCHES"]}
TOLERANCES = {"mm": [f"{PM}0.2", f"{PM}0.1", "ISO 2768-M"], "inch": [f"{PM}.005", f".XXX {PM}.005", f"{PM}.010"]}
NOTES = ["BREAK SHARP EDGES", "REMOVE ALL BURRS", "PARTS TO BE CLEAN AND DRY", "NO SCRATCHES ON THE FACES", "PACK EACH PART ALONE"]
MARGIN = 24


def fields(part, look, scale, luck):
    """What the title block says: (label, words), the name of the part first."""
    if look["by_hand"]:
        return wording.fields(part, look, scale, luck)
    out = [("TITLE", part.title), ("DWG NO", f"{luck.pick('ABCDEFGH')}{int(luck.between(1000, 9999))}"), ("REV", luck.pick("ABCD")), ("SCALE", scale),
           ("MATERIAL", part.material)]
    # "other": the words and the tolerance are left over from the template for the other unit.
    named = {"mm": "inch", "inch": "mm"}[part.unit] if look["names_unit"] == "other" else part.unit
    unit, tolerance = luck.pick(UNITS[named]), luck.pick(TOLERANCES[named])
    if look["names_unit"]:
        out.append(("UNITS", unit.removeprefix("UNITS: ")))
    if look["tolerance"]:
        out.append(("TOLERANCES", tolerance))
    if look["names_angle"]:
        out.append(("PROJECTION", f"{look['angle'].upper()} ANGLE"))
    out += [("DRAWN", "BY A SCRIPT"), ("DATE", f"2026-{int(luck.between(1, 12)):02d}-{int(luck.between(1, 28)):02d}"), ("SHEET", "1 OF 1")]
    return out


def symbol(s, x, y, h, angle):
    """A cone from the side and from its end, in a box 3 h wide and h high: the circles stand beside its narrow end for third angle, beside
    its wide end for first angle."""
    width, half = 0.9, h / 2
    cone, ring = (x + 1.45 * h, x + 0.5 * h) if angle == "third" else (x + 0.1 * h, x + 2.3 * h)
    narrow, wide = (cone, cone + 1.3 * h) if angle == "third" else (cone, cone + 1.3 * h)
    s.path([(narrow, y + half - h / 4), (wide, y), (wide, y + h), (narrow, y + half + h / 4)], width, close=True)
    for r in (half, h / 4):
        s.ring(ring, y + half, r, width)
    s.line(cone - 0.12 * h, y + half, cone + 1.42 * h, y + half, 0.35, "5 1.5 1.5 1.5")
    s.line(ring - 0.62 * h, y + half, ring + 0.62 * h, y + half, 0.35, "5 1.5 1.5 1.5")
    s.line(ring, y - 0.12 * h, ring, y + 1.12 * h, 0.35, "5 1.5 1.5 1.5")
    return x - 0.15 * h, y - 0.12 * h, x + 3 * h, y + 1.12 * h


class Title:
    """A block at the lower right corner. Its size is known before it is drawn."""

    def __init__(self, look, said, width):
        self.form, self.said = look["title"], said
        self.letters = 8 if self.form == "rows" else 7.5
        self.symbol = look["angle"] if look["angle_symbol"] else None
        if self.form == "rows":  # label and words side by side, one row for each
            self.wide, self.row, self.columns = 250, 15, 1
        elif self.form == "cells":  # small labels over the words, two in a row, and the name over all
            self.wide, self.row, self.columns = 290, 24, 2
        else:  # one low strip along the whole frame
            self.wide, self.row, self.columns = width - 2 * MARGIN, 26, 5
        self.rows = -(-len(self.said) // self.columns)
        self.body = self.rows * self.row
        self.high = self.body + (30 if self.symbol else 0)

    def draw(self, s, right, low):
        same = s.letters
        hand = s.look["by_hand"]  # then only the labels are printed
        s.letters = word_letters = s.look["block_letters"] or s.letters
        label_letters = "printed" if hand else s.letters
        x, top, line = right - self.wide, low + self.body, 0.7
        self.box = x, low, right, low + self.high
        s.path([(x, low), (right, low), (right, low + self.high), (x, low + self.high)], line, close=True)
        column = self.wide / self.columns
        for i in range(self.rows + 1):
            s.line(x, top - i * self.row, right, top - i * self.row, line)
        for j in range(1, self.columns):
            s.line(x + j * column, low, x + j * column, top, line)
        if self.form == "rows":
            s.line(x + 85, low, x + 85, top, line)
        for i, (label, words) in enumerate(self.said):
            u, v = x + i % self.columns * column + 4, top - (i // self.columns + 1) * self.row
            s.letters = label_letters
            if self.form == "rows":
                s.put(u, v + 4.5, label, self.letters)
                s.letters = word_letters
                s.put(x + 89, v + 4.5 - hand, words, min(10, 10 * (self.wide - 95) / s.wide(words, 10)) if hand else self.letters)
            else:
                s.put(u, v + self.row - 7, label, 5)
                s.letters, size = word_letters, 10.5 if hand else 9
                # Long words get smaller letters, as programs do it.
                s.put(u, v + 5 - 1.5 * hand, words, min(size, size * (column - 8) / s.wide(words, size)))
        s.is_other("title block", self.box, [list(f) for f in self.said])
        if self.symbol:
            put = symbol(s, right - 66, top + 7, 16, self.symbol)
            s.is_other("projection symbol", put, means=self.symbol)
        s.letters = same


def frame(s, look):
    w, h, m = s.width, s.height, MARGIN
    s.path([(m, m), (w - m, m), (w - m, h - m), (m, h - m)], look["border"], close=True)
    s.is_other("frame", (m, m, w - m, h - m))
    if not look["zones"]:
        return
    for count, long, spots in ((4, w, lambda u: ((u, m / 2 - 3), (u, h - m / 2 - 3))), (2, h, lambda u: ((m / 2 - 3, u), (w - m / 2 - 3, u)))):
        step = (long - 2 * m) / count
        for i in range(count):
            for x, y in spots(m + (i + 0.5) * step):
                words = "4321"[i] if count == 4 else "AB"[i]
                s.is_other("zone", s.put(x, y, words, 8), words)


def note_lines(look, some, changes=()):
    """The lines of the notes, and how high all of them are; by hand they are larger. `changes`: the rows that say what was changed."""
    lines = [*(["NOTES:"] if some else []), *(f"{i}. {words}" for i, words in enumerate(some, 1)), *changes]
    return lines, (15 if look["by_hand"] else 12) * len(lines) + 6 if lines else 0


def notes(s, some, x, low, changes=()):
    """Lines of notes from the lower left corner of the frame up."""
    lines, _ = note_lines(s.look, some, changes)
    hand, luck = s.look["by_hand"], s.luck
    row, size = (15, 10) if hand else (12, 8)
    off = lambda much: luck.between(-much, much) if hand else 0
    boxes = [s.put(x + 2 + off(2) if hand else x, low + row * (len(lines) - 1 - i) + off(1), words, size) for i, words in enumerate(lines)]
    s.is_other("notes", (min(b[0] for b in boxes), boxes[-1][1], max(b[2] for b in boxes), boxes[0][3]), lines)
