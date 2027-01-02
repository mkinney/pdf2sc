"""Pictures for the question what a value measures (#525, kind B): a person names the arrows, and nobody has to draw.

    python3 -I slices/07-ties/sheets/values_eye.py ask PICKED LINES OUT       OUT/ask-NN.png: the value in red, each arrow with a letter
    python3 -I slices/07-ties/sheets/values_eye.py sheets PICKED LINES ANSWERS OUT    OUT/measures NN.png: what it measures in blue

PICKED: a table `sheet kind case says place turned cap`; LINES: what `examples/values lines` wrote for the same sheets (slice 2).
Pictures of private drawings are private: then OUT lies outside of this repository. It needs Pillow (MIT-CMU), and runs by hand only.
Original code.
"""

import csv
import math
import multiprocessing
import pathlib
import sys

from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import values_cut  # noqa: E402

FONTS = ("/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf", "/System/Library/Fonts/Supplemental/Arial Bold.ttf")
LETTERS = "ABCDEFGHJKLMNPQRSTUVWXYZabcdefghjkmnpqrstuvwxyz"
WIDE, HIGH, NEAR, FAR = 560, 500, 62, 420
COLOURS = {"right": "#1b8f3a", "right, marked": "#8cc63f", "asked": "#999999", "wrong, marked": "#f0a000", "WRONG": "#d11a1a"}


def font(size):
    return ImageFont.truetype(next(f for f in FONTS if pathlib.Path(f).exists()), size)


def table_of(path):
    csv.field_size_limit(1 << 28)
    with open(path, encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def heads_of(page, box, cap):
    """{letter: arrow}: those near the value, and those whose line runs past it."""
    middle = ((box[0] + box[2]) / 2, (box[1] + box[3]) / 2)
    half = max(box[2] - box[0], box[3] - box[1]) / 2
    found = []
    for h in page.heads:
        far = math.dist(h[0], middle)
        if far < half + 50 or (far < FAR and values_cut.aside(middle, h[0], h[1]) < 2.5 * cap + min(half, 3 * cap)):
            found.append((far, h))
    found.sort(key=lambda f: f[0])
    return dict(zip(LETTERS, (h for _, h in found)))


def panel(ink, page, heads, box, area, colours=None):
    """A part of the page. `colours`: {letter: colour}, else each arrow is blue with its letter."""
    z = min((WIDE - 10) / (area[2] - area[0]), (HIGH - 10) / (area[3] - area[1]))
    fine = 2
    image = Image.new("RGB", (WIDE * fine, HIGH * fine), "white")
    draw = ImageDraw.Draw(image)
    at = lambda p: ((5 + (p[0] - area[0]) * z) * fine, (5 + (p[1] - area[1]) * z) * fine)
    for pen, rings in ink:
        turn = [sum(a[0] * b[1] - b[0] * a[1] for a, b in zip(r, r[1:] + r[:1])) for r in rings]
        first = max(turn, key=abs)
        for ring, t in sorted(zip(rings, turn), key=lambda r: -abs(r[1])):
            if max(p[0] for p in ring) < area[0] or min(p[0] for p in ring) > area[2] or max(p[1] for p in ring) < area[1] or min(p[1] for p in ring) > area[3]:
                continue
            own = all(box[0] - 1 <= p[0] <= box[2] + 1 and box[1] - 1 <= p[1] <= box[3] + 1 for p in ring)
            colour = (200, 0, 0) if own else (0, 0, 0)
            points = [at(p) for p in ring]
            if pen is None and len(points) > 2:
                draw.polygon(points, fill=colour if t * first > 0 else "white")
            elif len(points) > 1:
                draw.line(points, fill=colour, width=max(2, round((pen or 0.2) * z * fine)))
    size = 17 * fine
    for letter, h in heads.items():
        if not (area[0] <= h[0][0] <= area[2] and area[1] <= h[0][1] <= area[3]):
            continue
        draw.polygon([at(p) for p in h[2]], fill="#0050e0")
        x, y = at((h[2][0][0] / 3 + h[2][1][0] / 3 + h[2][2][0] / 3, h[2][0][1] / 3 + h[2][1][1] / 3 + h[2][2][1] / 3))
        x, y = x - h[1][1] * size * 0.8, y + h[1][0] * size * 0.8
        draw.text((x, y), letter, fill="#0050e0", font=font(size), anchor="mm", stroke_width=3, stroke_fill="white")
    return image.resize((WIDE, HIGH), Image.LANCZOS)


def frame_of(heads, box):
    """The part of the page that shows the value and all arrows with a letter."""
    points = [h[0] for h in heads.values()] + [tuple(box[:2]), tuple(box[2:])]
    area = [min(p[0] for p in points) - 20, min(p[1] for p in points) - 20, max(p[0] for p in points) + 20, max(p[1] for p in points) + 20]
    return area


def both(row, text, mark=None):
    """Near by on the left, and as far as its arrows reach on the right."""
    ink, page = values_cut.marks(text), values_cut.Page(text)
    box = [float(n) for n in row["place"].split(",")]
    heads = heads_of(page, box, float(row["cap"]) / 100)
    if mark is not None:
        heads = {c: h for c, h in heads.items() if c in mark}
    close = [box[0] - NEAR, box[1] - NEAR, box[2] + NEAR, box[3] + NEAR]
    image = Image.new("RGB", (2 * WIDE + 10, HIGH), "#888888")
    image.paste(panel(ink, page, heads, box, close), (0, 0))
    image.paste(panel(ink, page, heads, box, frame_of(heads, box)), (WIDE + 10, 0))
    return image


def picture(job):
    """Four values below each other."""
    path, rows = job
    image = Image.new("RGB", (2 * WIDE + 30, len(rows) * (HIGH + 50)), "white")
    draw = ImageDraw.Draw(image)
    for k, (head, colour, row, text, mark) in enumerate(rows):
        draw.rectangle((0, k * (HIGH + 50), image.width, k * (HIGH + 50) + 40), fill=colour)
        draw.text((10, k * (HIGH + 50) + 6), head, fill="white", font=font(24))
        image.paste(both(row, text, mark), (10, k * (HIGH + 50) + 42))
    image.save(path)


def run(jobs):
    with multiprocessing.Pool(6) as pool:
        pool.map(picture, jobs, chunksize=1)
    print(f"{len(jobs)} pictures")


def main():
    match sys.argv[1:]:
        case ["ask", picked, lines, out]:
            rows = [(f"{n}:  {r['says']}", "#303030", r, None, None) for n, r in enumerate(table_of(picked))]
            name = "ask"
        case ["sheets", picked, lines, answers, out]:
            rows, name = [], "measures"
            answered = {int(a["number"]): a for a in table_of(answers)}
            for n, r in enumerate(table_of(picked)):
                if n in answered:
                    a = answered[n]
                    said = f"{n}:  {r['says']}   measures {a['answer']} {a['tips']}  →  {a['verdict']}"
                    rows.append((said, COLOURS[a["verdict"]], r, None, a["tips"]))
        case _:
            sys.exit(__doc__)
    ink, out = {r["sheet"]: r["ink"] for r in table_of(lines)}, pathlib.Path(out)
    out.mkdir(parents=True, exist_ok=True)
    rows = [(head, colour, r, ink[r["sheet"]], mark) for head, colour, r, _, mark in rows]
    run([(out / f"{name}-{k // 4 + 1:03}.png", rows[k:k + 4]) for k in range(0, len(rows), 4)])


if __name__ == "__main__":
    main()
