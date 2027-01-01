"""A TrueType font for a PDF (#115): which shape a letter has, how wide it is, and a copy of the font in which only the used shapes are
left. From Microsoft's public OpenType specification (head, hhea, hmtx, cmap 4 and 12, loca, glyf). Original code, no packages."""

import pathlib
import struct

KEPT = ("cvt ", "fpgm", "glyf", "head", "hhea", "hmtx", "loca", "maxp", "prep")


class Font:
    def __init__(self, path):
        self.name = pathlib.Path(path).stem
        data = self.data = pathlib.Path(path).read_bytes()
        count = struct.unpack_from(">H", data, 4)[0]
        self.tables = {}
        for i in range(count):
            tag, _, at, long = struct.unpack_from(">4sLLL", data, 12 + 16 * i)
            self.tables[tag.decode("latin-1")] = data[at:at + long]
        head, hhea = self.tables["head"], self.tables["hhea"]
        self.em = struct.unpack_from(">H", head, 18)[0]
        self.box = [n * 1000 // self.em for n in struct.unpack_from(">4h", head, 36)]
        self.up, self.down = (n * 1000 // self.em for n in struct.unpack_from(">2h", hhea, 4))
        self.metrics = struct.unpack_from(">H", hhea, 34)[0]
        glyphs = struct.unpack_from(">H", self.tables["maxp"], 4)[0]
        if struct.unpack_from(">h", head, 50)[0]:
            self.loca = struct.unpack_from(f">{glyphs + 1}L", self.tables["loca"])
        else:
            self.loca = [2 * n for n in struct.unpack_from(f">{glyphs + 1}H", self.tables["loca"])]
        self.shapes = self.read_cmap()

    def read_cmap(self):
        table, out = self.tables["cmap"], {}
        for i in range(struct.unpack_from(">H", table, 2)[0]):
            platform, _, at = struct.unpack_from(">HHL", table, 4 + 8 * i)
            form = struct.unpack_from(">H", table, at)[0]
            if platform in (0, 3) and form == 12:
                for k in range(struct.unpack_from(">L", table, at + 12)[0]):
                    first, last, shape = struct.unpack_from(">3L", table, at + 16 + 12 * k)
                    out.update((c, shape + c - first) for c in range(first, last + 1))
            elif platform in (0, 3) and form == 4:
                n = struct.unpack_from(">H", table, at + 6)[0] // 2
                ends, starts = (struct.unpack_from(f">{n}H", table, at + o) for o in (14, 16 + 2 * n))
                moves, offs = (struct.unpack_from(f">{n}H", table, at + o) for o in (16 + 4 * n, 16 + 6 * n))
                for k in range(n):
                    for c in range(starts[k], min(ends[k], 0xFFFE) + 1):
                        shape = c
                        if offs[k]:
                            shape = struct.unpack_from(">H", table, at + 16 + 6 * n + 2 * k + offs[k] + 2 * (c - starts[k]))[0]
                        if shape or not offs[k]:
                            out.setdefault(c, (shape + moves[k]) & 0xFFFF)
        return out

    def wide(self, shape):
        """In thousandths of the height of the letters."""
        return struct.unpack_from(">H", self.tables["hmtx"], 4 * min(shape, self.metrics - 1))[0] * 1000 / self.em

    def ink(self, shape):
        """From where to where the ink of a letter goes; None for a space."""
        if self.loca[shape] == self.loca[shape + 1]:
            return None
        low, _, high, _ = struct.unpack_from(">4h", self.tables["glyf"], self.loca[shape] + 2)
        return low * 1000 / self.em, high * 1000 / self.em

    def parts(self, shape):
        """The shapes that a shape is put together from."""
        at, glyf = self.loca[shape], self.tables["glyf"]
        if at == self.loca[shape + 1] or struct.unpack_from(">h", glyf, at)[0] >= 0:
            return
        at, more = at + 10, True
        while more:
            flags, part = struct.unpack_from(">HH", glyf, at)
            yield part
            at += 4 + (4 if flags & 1 else 2) + (2 if flags & 8 else 4 if flags & 0x40 else 8 if flags & 0x80 else 0)
            more = flags & 0x20

    def only(self, shapes):
        """The font with nothing but zeros where other shapes were: each shape keeps its number, and the zeros pack to nothing."""
        kept, ask = set(), [0, *shapes]
        while ask:
            shape = ask.pop()
            if shape not in kept:
                kept.add(shape)
                ask.extend(self.parts(shape))
        glyf = bytearray(len(self.tables["glyf"]))
        for shape in kept:
            a, b = self.loca[shape], self.loca[shape + 1]
            glyf[a:b] = self.tables["glyf"][a:b]
        tables = [(tag, bytes(glyf) if tag == "glyf" else self.tables[tag]) for tag in KEPT if tag in self.tables]
        n = len(tables)
        power = n.bit_length() - 1
        head, body, at = struct.pack(">LHHHH", 0x10000, n, 16 << power, power, 16 * (n - (1 << power))), b"", 12 + 16 * n
        for tag, data in tables:
            whole = data + b"\0" * (-len(data) % 4)
            total = sum(struct.unpack(f">{len(whole) // 4}L", whole)) & 0xFFFFFFFF
            head += struct.pack(">4sLLL", tag.encode(), total, at + len(body), len(data))
            body += whole
        return head + body
