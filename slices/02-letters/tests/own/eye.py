"""Sheets for the eye of our own values (#529): about 100 on each, drawn above, and below what it is -> what was read, in the color of the verdict.
A person sees in a minute whether the generator draws what it says, and what goes wrong. PNG after its specification
(https://www.w3.org/TR/png-3/). Original code, no packages.
"""

import collections
import functools
import math
import multiprocessing
import random
import struct
import zlib

import draw
import judge

ACROSS, DOWN, WIDE, HIGH, HEAD, FOOT = 10, 10, 250, 130, 76, 34
COLORS = dict(zip(judge.VERDICTS, ((27, 143, 58), (140, 198, 63), (58, 123, 213), (240, 160, 0), (209, 26, 26), (153, 153, 153))))
BLACK, WHITE = (0, 0, 0), (255, 255, 255)


class Sheet:
    def __init__(self, wide, high):
        self.wide, self.high, self.dots = wide, high, bytearray(b"\xff" * (3 * wide * high))

    def block(self, x, y, wide, high, color):
        for row in range(y, y + high):
            at = 3 * (row * self.wide + x)
            self.dots[at:at + 3 * wide] = bytes(color) * wide

    def grey(self, x, y, wide, high, grey):
        for row in range(high):
            at = 3 * ((y + row) * self.wide + x)
            self.dots[at:at + 3 * wide] = bytes(v for v in grey[row * wide:(row + 1) * wide] for _ in range(3))

    def text(self, x, y, words, high, color, paper):
        """Letters whose capitals are `high` dots high, from the top left corner. Returns how wide they are."""
        wide, tall, ink = lettered(words, high)
        for row in range(tall):
            at = 3 * ((y + row - high // 3) * self.wide + x)
            for i, n in enumerate(ink[row * wide:(row + 1) * wide]):
                if n:
                    self.dots[at + 3 * i:at + 3 * i + 3] = bytes(int(p + (c - p) * n) for c, p in zip(color, paper))
        return wide

    def png(self):
        part = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
        rows = b"".join(b"\0" + self.dots[3 * self.wide * y:3 * self.wide * (y + 1)] for y in range(self.high))
        return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", self.wide, self.high, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress(rows, 6)) + part(b"IEND", b"")


@functools.lru_cache(maxsize=512)
def lettered(words, high):
    words = "".join(c if c == " " or draw.fonts.font("plain").has(c) or c in "Ø↧⌴⌵°±" else "?" for c in words)
    marks, wide = draw.row("plain", words, random.Random(0))
    paper = draw.paint.Paper(math.ceil(wide * high) + 2, 2 * high)
    for half, lines in marks:
        lines = [[(x * high + 1, high * 4 // 3 - y * high) for x, y in line] for line in lines]
        if half is None:
            paper.fill(lines)
        else:
            for line in lines:
                for p, q in zip(line, line[1:]):
                    paper.segment(p, q, half * high)
    return paper.w, paper.h, paper.ink


def fitted(words, wide, high):
    """The words with as high letters as there is room for, cut off when even small ones do not fit."""
    while lettered(words, high)[0] > wide:
        if high > 7:
            high -= 1
        else:
            words = words[:-4] + ".."
    return words, high


def small(p, wide, high):
    """The picture as large as the cell has room, at most twice."""
    k = min(wide / p["w"], high / p["h"])
    if k < 1:
        return draw.damage.shrunk(p, k, k)
    if k >= 2:
        rows = [p["grey"][y * p["w"]:(y + 1) * p["w"]] for y in range(p["h"])]
        return {**p, "w": 2 * p["w"], "h": 2 * p["h"], "grey": b"".join(bytes(v for v in row for _ in (0, 1)) * 2 for row in rows)}
    return p


def sheet(job):
    rows, file, title, counts, page_of, says = job
    out = Sheet(ACROSS * WIDE, HEAD + -(-len(rows) // ACROSS) * HIGH)
    out.text(12, 14, title, 18, BLACK, WHITE)
    x = 12
    for verdict, color in COLORS.items():
        out.block(x, 46, 20, 20, color)
        x += 62 + out.text(x + 26, 50, f"{verdict}: {counts[verdict]}", 13, BLACK, WHITE)
    for i, (case, verdict, read, _) in enumerate(rows):
        x, y, color = i % ACROSS * WIDE, HEAD + i // ACROSS * HIGH, COLORS[verdict]
        _, page, p = page_of(case)
        p = small(p or page.picture("clean", random.Random(0)), WIDE - 12, HIGH - FOOT - 8)
        out.block(x + 2, y + 2, WIDE - 4, HIGH - 4, color)
        out.block(x + 5, y + 5, WIDE - 10, HIGH - FOOT - 6, WHITE)
        out.grey(x + (WIDE - p["w"]) // 2, y + 5 + (HIGH - FOOT - 6 - p["h"]) // 2, p["w"], p["h"], p["grey"])
        ink = BLACK if verdict == judge.MARKED else WHITE
        words = [f"{says(case)} -> {read or 'nothing'}", ", ".join([case.font, f"{case.size} pt", *(w for w in (case.quality, case.done) if w != "clean"), *([f"{case.angle}°"] if case.angle else []), case.door])]
        for line, (high, at) in zip(words, ((12, HIGH - FOOT + 3), (8, HIGH - 14))):
            line, high = fitted(line.replace("⏎", "/").replace("¦", "|").replace("\ufffd", "?"), WIDE - 14, high)
            out.text(x + (WIDE - lettered(line, high)[0]) // 2, y + at, line, high, ink, color)
    file.write_bytes(out.png())


def sheets(rows, folder, title, page_of, says, jobs):
    """Into the folder: own-01.png and so on. What is there already stays, when its name is another one."""
    folder.mkdir(parents=True, exist_ok=True)
    each, name = ACROSS * DOWN, "".join(c if c.isalnum() else "-" for c in title)
    many, counts = -(-len(rows) // each), collections.Counter(r[1] for r in rows)
    work = [(rows[i * each:(i + 1) * each], folder / f"{name}-{i + 1:02}.png", f"Our own values, {title}: page {i + 1} of {many}", counts, page_of, says) for i in range(many)]
    with multiprocessing.Pool(jobs) as pool:
        pool.map(sheet, work, chunksize=1)
    print(f"\n{many} sheets for the eye")
