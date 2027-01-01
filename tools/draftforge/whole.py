"""Is each PDF of topdf.py whole (#115)? Two looks by programs that are not ours: pdftotext has to find each letter of the SVG, and
pdftoppm paints the page, on which there has to be ink wherever the picture of the set is dark, and none where it has none.
Usage: python3 -I tools/draftforge/whole.py <folder> [name of a sheet]...      needs poppler-utils; original code.

The font is another one than in the picture, so the boxes of the text are left out of the second look: a size by its box in the set,
all else by where pdftotext finds the words. The small grey picture of the part is left out too, if the PDF has one in that place:
its soft edges depend on the program that paints it. OFF is how far ink may be from its place, in dots of 100 to the inch."""

import collections
import concurrent.futures
import json
import pathlib
import re
import subprocess
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from topdf import unpacked  # noqa: E402

DOTS, OFF, FEW = 100, 3, 5
DARK, INK = 170, 235  # a dot that is surely drawn, and one that has at least the edge of a line on it


def run(*words):
    return subprocess.run(words, check=True, capture_output=True).stdout


def bare(text):
    return re.sub(r"\s", "", text)


def dots(wide, high, data, w, h):
    """The darkness of a picture in RGB on w x h dots: for each the darkest of what falls on it, so that a thin line stays."""
    out = bytearray(b"\xff" * (w * h))
    places = [x * w // wide for x in range(wide)]
    data = bytes(map(min, data[::3], data[1::3], data[2::3]))
    for y in range(high):
        row, at = data[y * wide:(y + 1) * wide], (y * h // high) * w
        for x, v in enumerate(row):
            if v < INK and v < out[at + places[x]]:
                out[at + places[x]] = v
    return out


def lost(a, b, w, h, skip):
    """The dark dots of `a` that have no ink in `b` close by."""
    ink, found = bytes(v < INK for v in b), []
    for i, v in enumerate(a):
        if v < DARK and not skip[i] and not ink[i]:
            y, x = divmod(i, w)
            left, right = max(0, x - OFF), min(w, x + OFF + 1)
            if not any(1 in ink[j * w + left:j * w + right] for j in range(max(0, y - OFF), min(h, y + OFF + 1))):
                found.append((x, y))
    return found


def insets(svg, wide):
    """The places of the small pictures in the SVG, as shares of the width of the sheet."""
    x0, y0, w, _ = (float(v) for v in re.search(r'viewBox="([^"]+)"', svg)[1].split())
    for tag in re.findall(r"<image [^>]*>", svg):
        x, y, a, b = (float(re.search(rf'\s{name}="([^"]+)"', tag)[1]) for name in ("x", "y", "width", "height"))
        yield [v / w * wide for v in (x - x0, y - y0, x - x0 + a, y - y0 + b)]


def look(folder, name, texts):
    file = folder / "pdf" / f"{name}.pdf"
    said = collections.Counter(bare(run("pdftotext", "-raw", str(file), "-").decode()))
    gone = collections.Counter(bare("".join(texts))) - said
    ppm = run("pdftoppm", "-r", str(DOTS), "-singlefile", str(file))
    head = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", ppm)
    w, h = int(head[1]), int(head[2])
    mine = dots(w, h, ppm[head.end():], w, h)
    wide, high, data = unpacked((folder / "sheets" / f"{name}.png").read_bytes())
    its, skip = dots(wide, high, data, w, h), bytearray(w * h)
    page = run("pdftotext", "-bbox", str(file), "-").decode()
    boxes = [[float(v) * DOTS / 72 + more for v, more in zip(b, (-12, 0, 12, 0))]
             for b in re.findall(r'<word xMin="([^"]+)" yMin="([^"]+)" xMax="([^"]+)" yMax="([^"]+)"', page)]
    meta = json.loads((folder / "sheets" / f"{name}.meta.json").read_text(encoding="utf-8"))
    boxes += [[v * w / wide for v in a["text_box"]] for a in meta["annotations"]]
    small = list(insets((folder / "sheets" / f"{name}.svg").read_text(encoding="utf-8"), w))
    shown = len(run("pdfimages", "-list", str(file)).decode().splitlines()) - 2
    bad = [] if len(small) == max(0, shown) else ["a small picture is missing"]
    for left, top, right, low in small:
        darker = [sum(1 for y in range(int(top), int(low)) for x in range(int(left), int(right)) if part[y * w + x] < INK) for part in (its, mine)]
        if abs(darker[0] - darker[1]) > 0.05 * max(darker) + 20:
            bad.append(f"the small picture has {darker[1]} dots of ink and not {darker[0]}")
    for left, top, right, low in boxes + small:
        for y in range(max(0, int(top) - 2), min(h, int(low) + 3)):
            a, b = max(0, int(left) - 3), min(w, int(right) + 4)
            skip[y * w + a:y * w + b] = b"\1" * max(0, b - a)
    if gone:
        bad.append(f"letters are gone: {''.join(gone.elements())}")
    for word, found in (("lost", lost(its, mine, w, h, skip)), ("too much", lost(mine, its, w, h, skip))):
        if len(found) > FEW:
            bad.append(f"ink {word} at {len(found)} dots, as at {found[:3]}")
    return name, bad


def main(folder, *names):
    folder = pathlib.Path(folder).resolve()
    texts = json.loads((folder / "pdf" / "texts.json").read_text(encoding="utf-8"))
    names = names or list(texts)
    with concurrent.futures.ProcessPoolExecutor(5) as pool:
        found = list(pool.map(look, [folder] * len(names), names, [texts[x] for x in names]))
    for name, bad in found:
        if bad:
            print(f"{name}: {'; '.join(bad)}")
    good = sum(not bad for _, bad in found)
    print(f"{good} of {len(found)} PDFs have each letter of the SVG and the ink of the picture")
    return good < len(found)


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    sys.exit(main(*sys.argv[1:]))
