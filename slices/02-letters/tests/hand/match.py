"""Which piece of ink is which sign of a text that is known (#477)? A person has read the text; this only counts the pieces along
the row, and never looks at what a reader says. Provenance: original code, no packages.

The text is written as it stands: `1/2` is a fraction with a level bar, `1|2` one with a stroke between its numbers, `{LL}` are
signs whose ink hangs together. A blank parts two words. Kinds that come out: `sign`, `bar` (of a fraction), `touch` (signs whose
ink hangs together, also a fraction with its bar), `part` (a bar with one of its numbers), `lost` (a line of the drawing took it).
"""

import functools

FLAT, LOW, HIGH = set("-="), set(".,"), set("\"'\u00b0")
NARROW = set("1Iil|!:;.,'")
TWO = {'"': (2, 1), "i": (2, 1), "j": (2, 1), ":": (2,), "=": (2,), ";": (2,), "\u00b1": (2, 1), "!": (2,), "?": (2, 1)}


def signs_of(text):
    """[(word number, kind, sign)]: kind `sign`, `touch`, `over` (a fraction: (above, below))."""
    out = []
    for n, word in enumerate(text.split()):
        i = 0
        while i < len(word):
            if word[i] == "{":
                end = word.index("}", i)
                out.append((n, "touch", word[i + 1:end]))
                i = end + 1
            elif word[i].isdigit():
                j = i
                while j < len(word) and word[j].isdigit():
                    j += 1
                k = j + 1
                while k < len(word) and word[k].isdigit():
                    k += 1
                if word[j:j + 1] == "/" and k > j + 1:
                    out.append((n, "over", (word[i:j], word[j + 1:k])))
                    i = k
                else:
                    out += [(n, "sign", c) for c in word[i:j]]
                    i = j
            else:
                out.append((n, "sign", word[i]))
                i += 1
    return out


class Spot:
    """A piece in the frame of its row."""

    def __init__(self, piece, turn):
        self.piece = piece
        self.left, self.right, self.top, self.bottom = piece.turned(turn)
        self.wide, self.high = self.right - self.left, self.bottom - self.top
        self.mid, self.level = (self.left + self.right) / 2, (self.top + self.bottom) / 2


def hull(spots):
    return min(s.left for s in spots), max(s.right for s in spots), min(s.top for s in spots), max(s.bottom for s in spots)


def _fits(sign, some, cap, middle):
    """How badly these pieces fit a sign, from 0. `cap`: how high a capital is, `middle`: of the row, across it."""
    left, right, top, bottom = hull(some)
    w, h, at = (right - left) / cap, (bottom - top) / cap, ((top + bottom) / 2 - middle) / cap
    wrong = 2.0 * abs(len(some) - TWO.get(sign, (1,))[0]) * (0.5 if len(some) in TWO.get(sign, (1,)) else 1)
    gaps = sum(max(0, b.left - max(a.right for a in some[:i + 1])) for i, b in enumerate(some[1:])) / cap
    wrong += 4 * max(0, gaps - (0.3 if sign == '"' else 0.0))
    if sign in LOW:
        return wrong + 4 * max(0, w - 0.35) + 4 * max(0, h - 0.4) + 3 * max(0, 0.1 - at)
    if sign in HIGH:
        return wrong + 4 * max(0, h - 0.75) + 4 * max(0, at + 0.1) + 3 * max(0, w - 0.7)
    if sign in FLAT:
        return wrong + 4 * max(0, h - 0.35) + 3 * max(0, abs(at) - 0.35) + 3 * max(0, w - 1.0)
    small = sign.islower() or sign in "+*#&:" or sign == "\u00b1"
    wrong += 6 * max(0, (0.35 if small else 0.55) - h) + 3 * max(0, h - 1.7)
    return wrong + (3 * max(0, w - 0.75) if sign in NARROW else 3 * max(0, 0.22 - w) + 3 * max(0, w - 1.5))


def _touch(said, some, cap):
    left, right, top, bottom = hull(some)
    return 2.0 * (len(some) - 1) + 6 * max(0, 0.5 - (bottom - top) / cap) + 2 * max(0, 0.3 * len(said) - (right - left) / cap)


def _over(above, below, inch, some, cap):
    """(how badly, [(kind, sign, pieces)]) of a fraction with a level bar, and the inch mark that can stand above its end."""
    best = (99.0, None)
    for bar in some:
        if bar.wide < 1.3 * bar.high or bar.wide < 0.2 * cap or bar.high > 0.4 * cap:
            continue
        rest = [s for s in some if s is not bar]
        ups, downs = ([s for s in rest if (s.level < bar.level) == up] for up in (True, False))
        mark = []
        over = [s for s in ups if s.mid > bar.left - 0.2 * cap]
        if len(over) < len(ups) or not ups or not downs:
            continue
        if inch:
            mark, ups = ups[len(above):], ups[:len(above)]
            if not 1 <= len(mark) <= 2:
                continue
        if len(ups) != len(above) or len(downs) != len(below):
            continue
        wrong, found = 0.0, [("bar", "/", [bar])]
        for text, row in ((above, ups), (below, downs)):
            high = max(s.high for s in row)
            for c, s in zip(text, row):
                wrong += 6 * max(0, 0.35 - s.high / cap) + 3 * max(0, 0.7 - s.high / high) + 4 * max(0, s.wide / cap - 1.1)
                wrong += 2 * max(0, max(bar.left - s.mid, s.mid - bar.right) / cap) * 3
                wrong += 3 * max(0, s.wide / s.high - 0.9) if c == "1" else 2 * max(0, 0.35 - s.wide / s.high)
                found.append(("sign", c, [s]))
        wrong += 3 * max(0, max(s.top for s in downs) - bar.bottom - 0.5 * cap) / cap
        if mark:
            wrong += 0.5 * (2 - len(mark)) + sum(5 * max(0, s.high / cap - 0.75) + 3 * max(0, (s.level - bar.top) / cap) for s in mark)
            found.append(("sign", '"', mark))
        best = min(best, (wrong, found), key=lambda b: b[0])
    return best if best[1] else _merged(above, below, inch, some, cap)


def _merged(above, below, inch, some, cap):
    """The same, where the bar hangs together with the numbers above it, below it or both: that piece is no sign of its own."""
    best = (99.0, None)
    for blob in some:
        if blob.high < 0.4 * cap or blob.wide < 0.35 * cap:
            continue
        rest = sorted((s for s in some if s is not blob), key=lambda s: s.mid)
        mark = []
        if inch:
            mark = [s for s in rest if s.level < blob.level and s.high < 0.75 * cap][-2:]
            mark = mark[1:] if len(mark) == 2 and mark[1].left - mark[0].right > 0.25 * cap else mark
            if not mark:
                continue
            rest = [s for s in rest if s not in mark]
        ups = [s for s in rest if s.level < blob.top + 0.1 * cap]
        downs = [s for s in rest if s.level > blob.bottom - 0.1 * cap]
        if mark and (mark[0].level > min([s.level for s in ups] or [blob.level]) + 0.2 * cap or mark[0].wide > 2 * mark[0].high):
            continue  # a bar is no inch mark
        if len(ups) + len(downs) < len(rest) or len(ups) not in (0, len(above)) or len(downs) not in (0, len(below)) or ups and downs:
            continue
        left, right, top, bottom = hull([blob, *ups, *downs])
        wrong = 0.8 + 4 * max(0, 1.1 - (bottom - top) / cap) + 3 * max(0, (bottom - top) / cap - 2.6) + 0.5 * (len(mark) == 1)
        wrong += 3 * max(0, (right - left) / cap - 0.75 * max(len(above), len(below)) - 0.5)
        wrong += sum(6 * max(0, 0.35 - s.high / cap) for s in ups + downs) + sum(3 * max(0, (s.level - blob.level) / cap) for s in mark)
        found = [("sign", c, [s]) for c, s in zip(above if ups else below, ups or downs)]
        found.append(("touch" if not rest else "part", f"{above}/{below}", [blob]))
        found += [("sign", '"', mark)] if mark else []
        best = min(best, (wrong, found), key=lambda b: b[0])
    return best


def match(text, spots, cap):
    """(how badly it fits, [(word, kind, sign, pieces)], the pieces that were left out). None, when it does not fit at all."""
    spots = sorted(spots, key=lambda s: s.mid)
    wanted, tokens = signs_of(text), []
    for n, kind, sign in wanted:
        if kind == "sign" and sign == '"' and tokens and tokens[-1][1] == "over":
            tokens[-1] = (tokens[-1][0], "over", (*tokens[-1][2][:2], True))
        else:
            tokens.append((n, kind, (*sign, False) if kind == "over" else sign))
    full = [s for s in spots if s.high > 0.5 * cap] or spots
    middle = sum(s.level for s in full) / len(full) if full else 0
    tiny = lambda s: 0.3 + 3.0 * (max(s.wide, s.high) / cap)

    @functools.cache
    def best(i, t):
        if t == len(tokens):
            return sum(tiny(s) for s in spots[i:]), ()
        options = []
        if i < len(spots):
            cost, rest = best(i + 1, t)
            options.append((cost + tiny(spots[i]), rest))
        n, kind, sign = tokens[t]
        if kind == "sign":
            cost, rest = best(i, t + 1)  # lost in a line
            options.append((cost + (1.2 if sign in LOW else 2.5), ((n, (("lost", sign, []),)), *rest)))
            for many in (2, 3):  # one piece for two or three letters beside each other
                some = tokens[t:t + many]
                if i < len(spots) and len(some) == many and all(k == "sign" and w == n and (s.isalnum() or s in "-.,") for w, k, s in some):
                    said = "".join(s for _, _, s in some)
                    wide = sum(0.3 if s in NARROW else 0.6 for s in said)
                    cost, rest = best(i + 1, t + many)
                    wrong = 0.5 + 0.5 * many + _touch(said, spots[i:i + 1], cap) + 4 * max(0, wide - spots[i].wide / cap)
                    options.append((cost + wrong, ((n, (("touch", said, spots[i:i + 1]),)), *rest)))
        most = 2 + len(sign[0]) + len(sign[1]) + 1 if kind == "over" else 3
        for k in range(1, most + 1):
            some = spots[i:i + k]
            if len(some) < k:
                break
            found = None
            if kind == "over":
                wrong, found = _over(*sign, some, cap)
                if found is None:
                    continue
            else:
                wrong = _touch(sign, some, cap) if kind == "touch" else _fits(sign, some, cap, middle)
                found = [(kind, sign, some)]
            cost, rest = best(i + k, t + 1)
            options.append((cost + wrong, ((n, tuple(found)), *rest)))
        return min(options, key=lambda o: o[0]) if options else (999.0, ())

    cost, way = best(0, 0)
    if cost >= 99:
        return None
    found = [(n, kind, sign, some) for n, signs in way for kind, sign, some in signs]
    used = {id(s) for f in found for s in f[3]}
    return cost, found, [s for s in spots if id(s) not in used]
