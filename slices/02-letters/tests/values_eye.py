"""Sheets for the eye (#525): each value as it is drawn, and below it what it is -> what was read, in the colours of the verdict, so
that a person can check a page of 80 in a minute.

    python3 -I slices/02-letters/tests/values_eye.py sheets CASES ANSWERS OUT        OUT/KIND NN.png, the most frequent first
    python3 -I slices/02-letters/tests/values_eye.py shapes CASES OUT LABELS ...     OUT/new-NN.png and OUT/new.tsv: the shapes that
                                                                                    have no label yet, each in its value, in red

Pictures of private drawings are private: then OUT lies outside of this repository. It needs Pillow (MIT-CMU) and a font with the
signs, and runs by hand only, in no CI. Original code.
"""

import collections
import multiprocessing
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import values  # noqa: E402

COLOURS = dict(zip(values.VERDICTS, ("#1b8f3a", "#8cc63f", "#f0a000", "#d11a1a", "#999999", "#7a5cc0")))
FONTS = ("/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc", "/System/Library/Fonts/Supplemental/Arial Unicode.ttf")
SIGNS = ("/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf", "/usr/share/fonts/truetype/noto/NotoSansSymbols2-Regular.ttf",
         "/usr/share/fonts/truetype/noto/NotoSansMath-Regular.ttf", "/usr/share/fonts/truetype/noto/NotoSansSymbols-Regular.ttf")
ACROSS, DOWN = 8, 10
WIDE, HIGH, LINE = 330, 222, 66
FINE = 3  # so many times larger it is painted, and then made smaller


def font(size, _kept={}):
    if size not in _kept:
        _kept[size] = ImageFont.truetype(next(f for f in FONTS if pathlib.Path(f).exists()), size)
    return _kept[size]


def has(path, c, _kept={}):
    """Has the font this sign? One that it has not looks like the one of a place that no font uses."""
    if (path, c) not in _kept:
        own = ImageFont.truetype(path, 24)
        _kept[path, c] = own.getmask(c).getbbox() and bytes(own.getmask(c)) != bytes(own.getmask("\U0010fffe"))
    return _kept[path, c]


def pieces_of(text, size, _kept={}):
    """(piece, font) where the signs that the first font lacks come from another."""
    first = next(f for f in FONTS if pathlib.Path(f).exists())
    for c in text:
        path = next((f for f in (first, *SIGNS) if pathlib.Path(f).exists() and has(f, c)), first) if ord(c) > 126 else first
        if (path, size) not in _kept:
            _kept[path, size] = ImageFont.truetype(path, size)
        yield c, _kept[path, size]


def write(draw, middle, text, size, fill, most):
    """Words with their middle at `middle`, smaller when they are longer than `most`, and cut when they are too long even so."""
    while size > 13 and sum(f.getlength(c) for c, f in pieces_of(text, size)) > most:
        size -= 1
    own = list(pieces_of(text, size))
    while sum(f.getlength(c) for c, f in own) > most:
        own = [*own[:-2], ("…", font(size))]
    x = middle[0] - sum(f.getlength(c) for c, f in own) / 2
    for c, f in own:
        draw.text((x, middle[1]), c, fill=fill, font=f, anchor="lm")
        x += f.getlength(c)


def marks(ink):
    """[(pen or None when it is filled, [[(x, y), ...], ...])] in hundredths of a point."""
    out = []
    for word in ink.split(" "):
        if word[0] in "FS":
            out.append((int(word[1:]) if word[0] == "S" else None, [[]]))
        elif word == "/":
            out[-1][1].append([])
        else:
            x, y = word.split(",")
            out[-1][1][-1].append((int(x), int(y)))
    return out


def turns(ring):
    return sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(ring, ring[1:] + ring[:1]))


def paint(case, wide, high, red=None, most=6.0):
    """The value in a box of so many pixels. `red`: the number of the mark that is shown in red."""
    across, down = max(int(case["wide"]), 1), max(int(case["high"]), 1)
    z = min((wide - 16) * 100 / across, (high - 16) * 100 / down, most * 100 / 72 * 2) / 100 * FINE
    image = Image.new("RGB", (wide * FINE, high * FINE), "white")
    x0, y0 = (image.width - across * z) / 2, (image.height - down * z) / 2
    for n, (pen, lines) in enumerate(marks(case["ink"])):
        colour = (200, 0, 0) if n == red else (0, 0, 0)
        lines = [[(x0 + x * z, y0 + y * z) for x, y in line] for line in lines if line]
        if pen is not None:
            draw, thick = ImageDraw.Draw(image), max(FINE, round(pen * z))
            for line in lines:
                draw.line(line, fill=colour, width=thick, joint="curve")
            continue
        mask = Image.new("1", image.size)
        draw = ImageDraw.Draw(mask)
        rings = sorted((r for r in lines if len(r) > 2), key=lambda r: -abs(turns(r)))
        for ring in rings:
            draw.polygon(ring, fill=int(turns(ring) * turns(rings[0]) > 0))
        image.paste(colour, mask=mask)
    return image.resize((wide, high), Image.LANCZOS)


def cells(rows):
    """Pages of [(row, column, line, how many columns)]: a long note takes more columns."""
    pages, x, y = [[]], 0, 0
    for row in rows:
        long = int(row["drawn"]["wide"]) / max(int(row["drawn"]["cap"]), 1)
        need = 1 if long < 14 else 2 if long < 30 else 4
        if x + need > ACROSS:
            x, y = 0, y + 1
        if y == DOWN:
            pages.append([])
            x = y = 0
        pages[-1].append((row, x, y, need))
        x += need
    return pages


def page(job):
    out, kind, n, many, own, made = job
    down = max(c[2] for c in own) + 1
    image = Image.new("RGB", (ACROSS * WIDE + 40, 130 + down * HIGH), "white")
    draw = ImageDraw.Draw(image)
    draw.text((20, 8), f"{kind[0].upper() + kind[1:]}, page {n} of {many}   (the same value once, ×N = how often)", fill="black", font=font(34))
    x = 20
    for verdict, colour in COLOURS.items():
        said = f"{verdict}: {made[verdict]:,}"
        draw.rectangle((x, 70, x + 28, 98), fill=colour)
        draw.text((x + 38, 64), said, fill="black", font=font(26))
        x += 80 + draw.textlength(said, font=font(26))
    for row, i, j, need in own:
        x, y, w, colour = 20 + i * WIDE, 120 + j * HIGH, need * WIDE - 6, COLOURS[row["verdict"]]
        image.paste(paint(row["drawn"], w - 8, HIGH - LINE - 16), (x + 4, y + 4))
        draw.rectangle((x, y, x + w, y + HIGH - 8), outline=colour, width=3)
        draw.rectangle((x, y + HIGH - LINE - 8, x + w, y + HIGH - 8), fill=colour)
        dark = row["verdict"] in ("right, marked", "wrong, marked")
        for text, up in ((row["says"], 0.74), (f"→ {row['read'] or 'nothing'}  ×{row['places']}", 0.27)):
            write(draw, (x + w / 2, y + HIGH - 8 - up * LINE), text, 25, "black" if dark else "white", w - 12)
    image.save(out / f"{kind} {n:02}.png")


def sheets(cases, answers, out):
    out.mkdir(parents=True, exist_ok=True)
    cases, jobs = values.table_of(cases), []
    rows = values.table_of(answers)
    for kind in values.KINDS:
        own = [r | {"drawn": cases[int(r["case"])]} for r in rows if r["kind"] == kind]
        made = collections.Counter()
        for r in own:
            made[r["verdict"]] += int(r["places"])
        pages = cells(own) if own else []
        jobs += [(out, kind, n, len(pages), p, made) for n, p in enumerate(pages, 1)]
    with multiprocessing.Pool(6) as pool:
        pool.map(page, jobs, chunksize=1)
    print(f"{len(jobs)} sheets")


def grid(job):
    out, n, own = job
    image = Image.new("RGB", (6 * 320, (len(own) + 5) // 6 * 150), "white")
    draw = ImageDraw.Draw(image)
    for k, (number, case, which) in enumerate(own):
        x, y = k % 6 * 320, k // 6 * 150
        image.paste(paint(case, 312, 118, red=which, most=9.0), (x + 4, y + 28))
        draw.rectangle((x, y, x + 319, y + 149), outline="#aaaaaa")
        draw.text((x + 6, y + 2), str(number), fill="#0040c0", font=font(20))
    image.save(out / f"new-{n:02}.png")


def shapes(cases, out, lists):
    """What no list names, the most frequent first."""
    out.mkdir(parents=True, exist_ok=True)
    known, seen, first = values.list_of(lists), collections.Counter(), {}
    for case in values.table_of(cases):
        keys = [k for p in case["parts"].split("|") for k in p.split(" ")[2:] if k not in values.GAPS]
        for which, key in enumerate(keys):
            if key not in known:
                seen[key] += 1
                # A short value shows its sign larger, but one sign alone shows no row.
                if key not in first or len(first[key][1]) < 3 or 3 <= len(keys) < len(first[key][1]):
                    first[key] = (case | {}, keys, which)
    order = [key for key, _ in seen.most_common()]
    (out / "new.tsv").write_text("number\tkey\tplaces\n" + "".join(f"{n}\t{k}\t{seen[k]}\n" for n, k in enumerate(order)), encoding="utf-8")
    cells_ = [(n, first[k][0], first[k][2]) for n, k in enumerate(order)]
    with multiprocessing.Pool(6) as pool:
        pool.map(grid, [(out, n // 48 + 1, cells_[n:n + 48]) for n in range(0, len(cells_), 48)], chunksize=1)
    print(f"{len(order)} shapes without a label, {(len(order) + 47) // 48} pictures")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    match sys.argv[1:]:
        case ["sheets", cases_, answers_, out_]:
            sheets(pathlib.Path(cases_), pathlib.Path(answers_), pathlib.Path(out_))
        case ["shapes", cases_, out_, *lists_] if lists_:
            shapes(pathlib.Path(cases_), pathlib.Path(out_), [pathlib.Path(p) for p in lists_])
        case _:
            sys.exit(__doc__)
