"""A made-up sheet as a picture (#266): a clean screenshot as a PNG, or a rough scan of the same sheet as a PDF that holds only a picture. It
paints the few commands that paper.py writes, lines and filled shapes, so a sheet that becomes a picture has no letters of a font. How
dark a point is follows from how far it lies from the line. PNG after its specification (https://www.w3.org/TR/png-3/), not packed, so
that each computer writes the same bytes. Original code, no packages.
"""

import hashlib
import math
import struct
import zlib


def commands(out):
    """What is painted: (how dark, width of the line or none when it is filled, [points of each piece])."""
    dark = 1.0
    for words in " ".join(out).split(" RG "):  # each piece but the first begins with "r g b rg"
        now = words.split()
        if "rg" in now[:4]:
            r, g, b = map(float, now[:3])
            dark, now = 1 - (0.299 * r + 0.587 * g + 0.114 * b), now[4:]
        numbers, runs, width = [], [], 0.0
        now = iter(now)
        for word in now:
            if word == "w":
                width, numbers = numbers[-1], []
            elif word in ("[]", "d", "J", "j"):  # each line has round ends here anyway
                numbers = []
            elif word == "m":
                runs.append([tuple(numbers)])
                numbers = []
            elif word == "l":
                runs[-1].append(tuple(numbers))
                numbers = []
            elif word == "c":
                a, b, c, d = runs[-1][-1], *(tuple(numbers[i:i + 2]) for i in (0, 2, 4))
                for i in range(1, 17):
                    t = i / 16
                    parts = (1 - t)**3, 3 * t * (1 - t)**2, 3 * t * t * (1 - t), t**3
                    runs[-1].append(tuple(sum(p * q[k] for p, q in zip(parts, (a, b, c, d))) for k in (0, 1)))
                numbers = []
            elif word == "h":
                runs[-1].append(runs[-1][0])
            elif word in ("S", "f"):
                yield dark, width if word == "S" else None, runs
                numbers, runs = [], []
            elif word in ("q", "Q", "cm"):  # around a picture
                pass
            elif word == "BI":
                yield from points(numbers, now)
                numbers = []
            else:
                numbers.append(float(word))  # a word that is no number is something that can not be painted here


def points(place, words):
    """A small picture of points inside of the sheet, as asides.py writes it: runs of one grey, each a filled shape. `place`: its size and corner."""
    wide, _, _, high, left, low = place
    said = [*iter(lambda: next(words), "EI")]
    columns, rows, colours = int(said[1]), int(said[3]), said[-1].rstrip(">")
    tones = [1 - sum(int(colours[i + k:i + k + 2], 16) * n for k, n in ((0, 0.299), (2, 0.587), (4, 0.114))) / 255 for i in range(0, 6 * columns * rows, 6)]
    for j in range(rows):
        row, top, i = tones[j * columns:(j + 1) * columns], low + high * (rows - j) / rows, 0
        while i < columns:
            n = next((n for n in range(i, columns) if row[n] != row[i]), columns)
            if row[i] > 0.004:
                a, b, under = left + wide * i / columns, left + wide * n / columns, top - 1.5 * high / rows  # no white seam between two rows
                yield row[i], None, [[(a, under), (b, under), (b, top), (a, top), (a, under)]]
            i = n


class Picture:
    """`place`: from a point of the page to one of the picture, in dots from its top left corner. `soft`: over how many dots an edge fades."""

    def __init__(self, wide, high, place, soft=1.0):
        self.wide, self.high, self.place, self.soft = wide, high, place, soft
        self.ink = [bytearray(wide) for _ in range(high)]

    def stroke(self, p, q, half, dark):
        (x1, y1), (x2, y2) = p, q
        dx, dy = x2 - x1, y2 - y1
        long = dx * dx + dy * dy
        reach, soft, full = half + self.soft / 2, self.soft, 255 * dark
        for y in range(max(0, math.floor(min(y1, y2) - reach)), min(self.high, math.ceil(max(y1, y2) + reach) + 1)):
            low, high = min(x1, x2) - reach, max(x1, x2) + reach
            v = y + 0.5 - y1
            if abs(dy) > 1e-9:
                middle, side = x1 + v * dx / dy, reach * math.sqrt(long) / abs(dy)
                low, high = max(low, middle - side), min(high, middle + side)
            row = self.ink[y]
            for x in range(max(0, math.floor(low)), min(self.wide, math.ceil(high) + 1)):
                u = x + 0.5 - x1
                t = min(1.0, max(0.0, (u * dx + v * dy) / long)) if long else 0.0
                n = full * min(1.0, (reach - math.hypot(u - t * dx, v - t * dy)) / soft)
                if n > row[x]:
                    row[x] = int(n)

    def fill(self, runs, dark, steps=4):
        """All that the shapes go around at least once; they may lie over each other."""
        sides = [(a, b) for run in runs for a, b in zip(run, run[1:]) if a[1] != b[1]]
        if not sides:
            return
        ys = [p[1] for side in sides for p in side]
        for y in range(max(0, math.floor(min(ys))), min(self.high, math.ceil(max(ys)))):
            cover = {}
            for i in range(steps):
                at = y + (i + 0.5) / steps
                hits = sorted((a[0] + (at - a[1]) / (b[1] - a[1]) * (b[0] - a[0]), 1 if b[1] > a[1] else -1) for a, b in sides if min(a[1], b[1]) <= at < max(a[1], b[1]))
                turns = 0
                for (x, way), after in zip(hits, hits[1:]):
                    turns += way
                    if turns:
                        for k in range(max(0, math.floor(x)), min(self.wide, math.ceil(after[0]))):
                            cover[k] = cover.get(k, 0) + (min(k + 1, after[0]) - max(k, x)) / steps
            row = self.ink[y]
            for k, n in cover.items():
                row[k] = max(row[k], int(255 * dark * min(1.0, n)))

    def paint(self, out, dots):
        """`dots`: how many of them one point of the page has."""
        for dark, width, runs in commands(out):
            runs = [[self.place(p) for p in run] for run in runs]
            if width is None:
                self.fill(runs, dark)
            else:
                for run in runs:
                    for p, q in zip(run, run[1:]):
                        self.stroke(p, q, max(0.5, width * dots / 2), dark)
        return self


def chance(words, count):
    """So many bytes of noise, the same for the same words."""
    return hashlib.shake_256(words.encode()).digest(count)


def roughened(picture, words, luck, two):
    """The rows of a scan: grey paper that is not even, with noise; or only black and white (`two`), with ragged lines. Dust and a streak on both."""
    wide, high = picture.wide, picture.high
    for i in range(int(luck.between(25, 70) * wide * high / 2e6)):  # dust
        r = luck.between(0.4, 1.3)
        x, y = luck.between(0, wide), luck.between(0, high)
        picture.stroke((x, y), (x + r, y), r, luck.between(0.5, 1))
    if luck.pick([True, False]):  # dirt on the glass leaves a line down the sheet
        x = luck.between(0.02, 0.98) * wide
        picture.stroke((x, 0), (x + luck.between(-2, 2), high), 0.3, luck.between(0.25, 0.45))
    paper, ink, fall, grain = luck.between(222, 246), luck.between(25, 80), luck.between(0, 26), luck.between(5, 11)
    limit = luck.between(95, 140)
    for y, row in enumerate(picture.ink):
        noise = chance(f"{words}/{y}", wide)
        if two:
            # Only near a line does the noise matter: far from it there is nothing to tip over.
            yield bytes(0 if n + (m - 128) * 0.34 > limit else 255 for n, m in zip(row, noise)) if any(row) else b"\xff" * wide
        else:
            ground = paper - fall * y / high
            level = [ground - (ground - ink) * n / 255 for n in range(256)]
            grains = [(m - 127.5) / 127.5 * grain for m in range(256)]
            yield bytes(min(255, max(0, int(level[n] + grains[m]))) for n, m in zip(row, noise))


def png(wide, high, rows, colours=False):
    """In grey, or with three bytes for each dot."""
    def part(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))
    data = b"".join(b"\0" + row for row in rows)
    blocks = [data[i:i + 65535] for i in range(0, len(data), 65535)]
    # Pieces as they are, not packed: a program for packing may write other bytes in its next version.
    stream = b"\x78\x01" + b"".join(struct.pack("<BHH", i == len(blocks) - 1, len(b), 65535 - len(b)) + b for i, b in enumerate(blocks)) + struct.pack(">I", zlib.adler32(data))
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", wide, high, 8, 2 if colours else 0, 0, 0, 0)) + part(b"IDAT", stream) + part(b"IEND", b"")


def in_colours(out, wide, high, place, dots):
    """The rows of a screenshot that keeps its colours: what has one colour is painted alone, and where two meet the darker one is seen."""
    layers, now = {}, (0.0, 0.0, 0.0)
    for one in out:
        if one.endswith(" rg"):
            now = tuple(map(float, one.split()[-4:-1]))
        else:
            layers.setdefault(now, []).append(one)
    rows = [bytearray(b"\xff" * (3 * wide)) for _ in range(high)]
    for colour, own in layers.items():
        for row, ink in zip(rows, Picture(wide, high, place).paint(own, dots).ink):
            for x, n in enumerate(ink):
                if n:
                    for k in range(3):
                        row[3 * x + k] = min(row[3 * x + k], 255 - round(n * (1 - colour[k])))
    return [bytes(row) for row in rows]


def pdf(width, height, wide, high, rows, two, colours=None):
    """A page with nothing on it but this picture, as a scanner writes it. `colours`: what the numbers mean, six hexadecimal digits for each of
    256; else they are grey."""
    space = f"[/Indexed /DeviceRGB 255 <{colours}>]" if colours else "/DeviceGray"
    bits = b"".join(int("1" + bytes(row).translate(bytes([48] + [49] * 255)).decode().ljust(-(-wide // 8) * 8, "1"), 2).to_bytes(-(-wide // 8) + 1, "big")[1:] for row in rows) if two else b"".join(rows)
    shown = f"q {width} 0 0 {height} 0 0 cm /Im0 Do Q".encode()
    objects = [
        b"<< /Type /Catalog /Pages 2 0 R >>",
        b"<< /Type /Pages /Kids [3 0 R] /Count 1 >>",
        f"<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {width} {height}] /Contents 4 0 R /Resources << /XObject << /Im0 5 0 R >> >> >>".encode(),
        f"<< /Length {len(shown)} >>\nstream\n".encode() + shown + b"\nendstream",
        f"<< /Type /XObject /Subtype /Image /Width {wide} /Height {high} /ColorSpace {space} /BitsPerComponent {1 if two else 8} /Length {len(bits)} >>\nstream\n".encode() + bits + b"\nendstream",
    ]
    data, places = b"%PDF-1.4\n%\xe2\xe3\xcf\xd3\n", []
    for i, o in enumerate(objects, 1):
        places.append(len(data))
        data += f"{i} 0 obj\n".encode() + o + b"\nendobj\n"
    table = "".join(f"{p:010d} 00000 n \n" for p in places)
    return data + f"xref\n0 {len(objects) + 1}\n0000000000 65535 f \n{table}trailer\n<< /Size {len(objects) + 1} /Root 1 0 R >>\nstartxref\n{len(data)}\n%%EOF\n".encode()


def picture(s, words, luck):
    """(the bytes of the file, its ending, what the labels say of it) for a sheet whose style is a picture."""
    kind, dpi = s.look["picture"], s.look["dpi"]
    dots = dpi / 72
    wide, high = round(s.width * dots), round(s.height * dots)
    # From a place in the labels (points from the top left corner, y down) to a dot. A scan is turned a little, and pulled in one way.
    turn = math.radians(s.look["tilt"]) if kind != "screen" else 0.0
    pull = 1 + (s.look["pull"] if kind != "screen" else 0.0)
    a, b, c, d = dots * math.cos(turn), dots * math.sin(turn), -dots * math.sin(turn) * pull, dots * math.cos(turn) * pull
    e, f = wide / 2 - a * s.width / 2 - c * s.height / 2, high / 2 - b * s.width / 2 - d * s.height / 2
    place = lambda p: (a * p[0] + c * (s.height - p[1]) + e, b * p[0] + d * (s.height - p[1]) + f)
    if kind == "screen" and s.look["colours"]:
        said = {"kind": "screenshot", "dots_per_inch": dpi, "width": wide, "height": high, "matrix": [round(n, 6) for n in (a, b, c, d, e, f)]}
        return png(wide, high, in_colours(s.out, wide, high, place, dots), True), ".png", said
    done = Picture(wide, high, place, 1.0 if kind == "screen" else s.look["soft"]).paint(s.out, dots)
    said = {"kind": "screenshot" if kind == "screen" else "scan", "dots_per_inch": dpi, "width": wide, "height": high, "matrix": [round(n, 6) for n in (a, b, c, d, e, f)]}
    if kind == "screen":
        return png(wide, high, [bytes(255 - n for n in row) for row in done.ink]), ".png", said
    two = kind == "two"
    return pdf(s.width, s.height, wide, high, list(roughened(done, words, luck, two)), two), ".pdf", said
