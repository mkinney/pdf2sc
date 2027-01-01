"""Words as the outlines of a real typeface, each letter one filled path and no text (#492): so a program writes them that "explodes" its
letters. The typefaces are the free ones of tests/charts/fonts. Original code, no packages.
"""

import functools
import importlib.util
import pathlib

import letters

CHARTS = pathlib.Path(__file__).resolve().parent.parent / "charts"
spec = importlib.util.spec_from_file_location("typeface", CHARTS / "typeface.py")
typeface = importlib.util.module_from_spec(spec)
spec.loader.exec_module(typeface)
PEN = 0.09  # of the signs that a typeface does not have


@functools.lru_cache(maxsize=None)
def face_of(name):
    return typeface.Typeface((CHARTS / f"fonts/{name}.ttf").read_bytes())


def one(face, c):
    """(how wide a letter is, its closed lines), in parts of its size."""
    if face.has(c):
        return face.wide(face.chars[ord(c)]) / face.em, face.outline(c)
    return letters.strokes(c)[0], letters.shapes(c, None, PEN)


def word_of(face, words, long, size, place, narrow=1.0):
    """The same words as one filled path in the units of the page, as other programs write them: no matrix, and each line of text at once."""
    out = []
    for shape in shapes_of(face, words, long, size, place, narrow):
        a, b, c, d, e, f = (float(v) for v in shape.split()[1:7])
        numbers = []
        for token in shape.split()[8:-2]:
            try:
                numbers.append(float(token))
            except ValueError:
                if numbers:
                    p, q = numbers
                    out.append(f"{a * p + c * q + e:.3f} {b * p + d * q + f:.3f}")
                    numbers = []
                out.append(token)
    return [f"{' '.join(out)} f"] if out else []


def path(line):
    return " ".join(f"{1000 * p:.1f} {1000 * q:.1f} {'l' if i else 'm'}" for i, (p, q) in enumerate(line)) + " h"


def shapes_of(face, words, long, size, place, narrow=1.0):
    """The operators for words that are `long` points, or `narrow` times that in the middle of it: each letter in units of its own, with a
    matrix before it that puts it on the page."""
    x, y, co, si = place
    squeeze = narrow * long / (sum(one(face, c)[0] for c in words) * size or 1)
    u, out = (1 / narrow - 1) / 2 * sum(one(face, c)[0] for c in words), []
    for c in words:
        wide, lines = one(face, c)
        if lines:
            a, d, far = size * squeeze / 1000, size / 1000, u * size * squeeze
            way = f"{a * co:.6f} {a * si:.6f} {-d * si:.6f} {d * co:.6f} {x + far * co:.3f} {y + far * si:.3f} cm"
            # The lines of a drawn sign overlap, so they are filled by the other rule.
            out.append(f"q {way} {' '.join(map(path, lines))} {'f*' if face.has(c) else 'f'} Q")
        u += wide
    return out
