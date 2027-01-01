"""Grey pictures for the cutting of hand letters (#477): a PNG in, a PNG out, and the ink of a picture as pieces that hang together.

No part of a reader is used: what is ink is decided here from the paper beside it. Provenance: original code; the PNG filters
follow the PNG specification of the W3C. No packages.
"""

import math
import re
import struct
import zlib

FIELD = 64  # pixels: the paper is measured in fields of this size
INK = 0.66  # ink is darker than this part of the paper


def read_png(data):
    """(width, height, grey bytes) of a PNG without interlace, with 1 to 8 bits: grey, colours or a palette."""
    at, parts = 8, {}
    while at < len(data):
        long, kind = struct.unpack(">I4s", data[at:at + 8])
        parts[kind] = parts.get(kind, b"") + data[at + 8:at + 8 + long]
        at += 12 + long
    w, h, bits, colour = struct.unpack(">IIBB", parts[b"IHDR"][:10])
    n = {0: 1, 2: 3, 3: 1, 4: 2, 6: 4}[colour]
    if parts[b"IHDR"][12] or bits > 8:
        raise ValueError("a PNG with at most 8 bits and without interlace is wanted")
    wide, step = (w * n * bits + 7) // 8, max(1, n * bits // 8)
    raw, rows, last = zlib.decompress(parts[b"IDAT"]), [], bytearray(wide)
    for j in range(h):
        kind, row = raw[j * (wide + 1)], bytearray(raw[j * (wide + 1) + 1:(j + 1) * (wide + 1)])
        if kind == 2:
            row = bytearray((a + b) & 255 for a, b in zip(row, last))
        elif kind:
            for i in range(wide):
                a, b, c = (row[i - step], last[i], last[i - step]) if i >= step else (0, last[i], 0)
                p = a + b - c
                near = a if abs(p - a) <= abs(p - b) and abs(p - a) <= abs(p - c) else b if abs(p - b) <= abs(p - c) else c
                row[i] = (row[i] + {1: a, 3: (a + b) // 2, 4: near}[kind]) & 255
        rows.append(row)
        last = row
    if bits < 8:
        most = (1 << bits) - 1
        rows = [bytearray((byte >> s) & most for byte in row for s in range(8 - bits, -1, -bits))[:w] for row in rows]
        if colour == 0:
            rows = [bytearray(v * 255 // most for v in row) for row in rows]
    if colour == 3:
        tones = [round(0.299 * r + 0.587 * g + 0.114 * b) for r, g, b in zip(*[iter(parts[b"PLTE"])] * 3)]
        rows = [bytes(tones[v] for v in row) for row in rows]
    elif colour == 4:
        rows = [row[::2] for row in rows]
    elif colour in (2, 6):
        rows = [bytes(round(0.299 * r + 0.587 * g + 0.114 * b) for r, g, b in zip(row[::n], row[1::n], row[2::n])) for row in rows]
    return w, h, b"".join(map(bytes, rows))


def write_png(w, h, grey):
    """A PNG with 8 bits of grey. For each row the filter that leaves the smallest numbers."""
    rows, last = bytearray(), bytes(w)
    for j in range(h):
        row = grey[j * w:(j + 1) * w]
        ways = (row, bytes((a - b) & 255 for a, b in zip(row, b"\0" + row)), bytes((a - b) & 255 for a, b in zip(row, last)))
        best = min(range(3), key=lambda k: sum(min(v, 256 - v) for v in ways[k]))
        rows += bytes([best]) + ways[best]
        last = row
    part = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    head = struct.pack(">IIBBBBB", w, h, 8, 0, 0, 0, 0)
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", head) + part(b"IDAT", zlib.compress(bytes(rows), 9)) + part(b"IEND", b"")


class Piece:
    """Ink that hangs together: its runs `(y, first x, x after the last)`."""

    def __init__(self, runs):
        self.runs = runs
        self.box = min(r[1] for r in runs), min(r[0] for r in runs), max(r[2] for r in runs), max(r[0] for r in runs) + 1
        self.area = sum(r[2] - r[1] for r in runs)

    def turned(self, turn):
        """(first, last along the row; highest, lowest across it) where the row runs `turn` degrees against the clock."""
        c, s = math.cos(math.radians(turn)), math.sin(math.radians(turn))
        ends = [(x, y) for y, a, b in self.runs for x in (a, b) for y in (y, y + 1)]
        along, down = [x * c - y * s for x, y in ends], [x * s + y * c for x, y in ends]
        return min(along), max(along), min(down), max(down)


class Plate:
    def __init__(self, data):
        self.w, self.h, self.grey = read_png(data)
        self.paper = [[self._paper(i, j) for i in range(0, self.w, FIELD)] for j in range(0, self.h, FIELD)]
        self.pieces = self._pieces()

    def _paper(self, i, j):
        """The paper of a field: seven of ten pixels are not lighter."""
        some = sorted(b"".join(self.grey[y * self.w + i:y * self.w + min(i + FIELD, self.w)] for y in range(j, min(j + FIELD, self.h), 2)))
        return some[len(some) * 7 // 10]

    def paper_at(self, x, y):
        return self.paper[min(int(y), self.h - 1) // FIELD][min(int(x), self.w - 1) // FIELD]

    def _pieces(self):
        tables = [bytes(1 if v < INK * p else 0 for v in range(256)) for p in range(256)]
        up, last, runs = [], [], []

        def top(k):
            while up[k] != k:
                up[k] = up[up[k]]
                k = up[k]
            return k

        for y in range(self.h):
            row = b"".join(self.grey[y * self.w + i * FIELD:y * self.w + min((i + 1) * FIELD, self.w)].translate(tables[p])
                           for i, p in enumerate(self.paper[y // FIELD]))
            now, k = [], 0
            for m in re.finditer(b"\x01+", row):
                a, b = m.span()
                own = len(up)
                up.append(own)
                runs.append((y, a, b))
                while k < len(last) and last[k][1] < a:
                    k += 1
                i = k
                while i < len(last) and last[i][0] <= b:  # also at the corners
                    up[top(own)] = top(last[i][2])
                    i += 1
                now.append((a, b, own))
            last = now
        groups = {}
        for k, run in enumerate(runs):
            groups.setdefault(top(k), []).append(run)
        return [Piece(g) for g in groups.values() if sum(r[2] - r[1] for r in g) >= 4]

    def cut(self, pieces, turn, room=3):
        """(width, height, grey) of these pieces, set upright: their own pixels and those next to them, all else is paper."""
        if not pieces:
            raise ValueError("nothing to cut")
        keep = {}
        for p in pieces:
            for y, a, b in p.runs:
                for j in range(y - 2, y + 3):
                    if 0 <= j < self.h:
                        keep.setdefault(j, set()).update(range(max(0, a - 2), min(self.w, b + 2)))
        x0, y0 = min(p.box[0] for p in pieces), min(p.box[1] for p in pieces)
        x1, y1 = max(p.box[2] for p in pieces), max(p.box[3] for p in pieces)
        paper = self.paper_at((x0 + x1) / 2, (y0 + y1) / 2)
        others = {(r[0], x) for q in self.near((x0 - 3, y0 - 3, x1 + 3, y1 + 3)) if q not in pieces
                  for r in q.runs if y0 - 3 <= r[0] < y1 + 3 for x in range(max(r[1], x0 - 3) - 1, min(r[2], x1 + 3) + 1)}
        spot = lambda x, y: self.grey[y * self.w + x] if x in keep.get(y, ()) and (y, x) not in others else paper
        quarter = turn % 360
        if quarter % 90 == 0:
            w, h = x1 - x0 + 2 * room, y1 - y0 + 2 * room
            at = lambda i, j: (x0 - room + i, y0 - room + j)
            ways = {0: (w, h, at), 90: (h, w, lambda i, j: at(j, h - 1 - i)), 180: (w, h, lambda i, j: at(w - 1 - i, h - 1 - j)),
                    270: (h, w, lambda i, j: at(w - 1 - j, i))}
            wide, high, way = ways[quarter]
            return wide, high, bytes(spot(*way(i, j)) for j in range(high) for i in range(wide))
        sides = [p.turned(turn) for p in pieces]
        u0, v0 = min(s[0] for s in sides) - room, min(s[2] for s in sides) - room
        w, h = math.ceil(max(s[1] for s in sides) + room - u0), math.ceil(max(s[3] for s in sides) + room - v0)
        c, s, out = math.cos(math.radians(turn)), math.sin(math.radians(turn)), bytearray()
        for j in range(h):
            for i in range(w):
                u, v = u0 + i + 0.5, v0 + j + 0.5
                x, y = u * c + v * s - 0.5, v * c - u * s - 0.5
                a, b = math.floor(x), math.floor(y)
                fx, fy = x - a, y - b
                out.append(round((spot(a, b) * (1 - fx) + spot(a + 1, b) * fx) * (1 - fy) + (spot(a, b + 1) * (1 - fx) + spot(a + 1, b + 1) * fx) * fy))
        return w, h, bytes(out)

    def near(self, box):
        return [p for p in self.pieces if p.box[0] < box[2] and p.box[2] > box[0] and p.box[1] < box[3] and p.box[3] > box[1]]
