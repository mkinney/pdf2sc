"""What a mark names (#301). `marked Check Ø8 mm: does it go through?` speaks of the depth of a hole of 8, and of nothing else in the answer:
a mark covers only the thing that it names. Nothing of the program is used for that. Original code, no packages.
"""

import re

# A thing that has no number of its own is named by words. A kind that is neither here nor in SIZED is named by no mark.
WORDS = {
    "unit": r"\bthe unit\b", "scale": r"\bthe scale\b", "projection": r"\bprojection\b", "parts": r"\bone part\b|\bseveral parts\b",
    "view": r"\bviews of one part\b", "kind": r"\bflat plate\b", "check": r"\bheld against the sheet\b|\bnot the whole part\b|\bline that no other view shows\b|\bwithout its hidden lines\b",
    "hidden": r"\bmay be hidden\b"}
SIZED = {"box", "hole", "deep"}
SIZE = re.compile(r"(?<!about )(?<![\d.])(Ø|\bR|\bhole of )?(\d+(?:\.\d+)?)(?: (mm\b|in\b(?! [a-z])))?")
DEPTH = re.compile(r"\b(thru|through|deep)\b", re.I)
PLACE = re.compile(r"\b(middle|where)\b", re.I)


def sizes(mark):
    """[(is it a diameter, mm)]: a number counts with its unit or its sign, so `2 in the front view` is none."""
    out = []
    for sign, digits, unit in SIZE.findall(mark):
        if sign or unit:
            out.append((bool(sign), float(digits) * (25.4 if unit == "in" else 1) * (2 if sign == "R" else 1)))
    return out


def near(a, b):
    return abs(a - b) < 0.05


def of_a_hole(mark, kind, words, long):
    """Which words of `hole D AXIS U V` or `deep D DEPTH` a mark names."""
    out = set()
    far = [length for axis, length in zip("xyz", long) if axis != words[1]]
    for is_wide, size in sizes(mark):
        if is_wide and near(size, float(words[0])):  # it is this hole, and the words say what of it: its depth, its place or its width
            if DEPTH.search(mark):
                out |= {2} if kind == "deep" else set()
            elif PLACE.search(mark):
                out |= {3, 4} if kind == "hole" else set()
            else:
                out.add(1)
        elif not is_wide and kind == "deep" and words[1] != "through" and near(size, float(words[1])):
            out.add(2)
        elif not is_wide and kind == "hole" and "how thick" not in mark:
            places = [float(word) for word in words[2:]]
            out |= {n for n, at in enumerate(places, 3) if near(size, at) or far and near(size, far[n - 3] - at)}
    return out


def named(mark, line, long=()):
    """Which words of this line the mark names, by their place in it. `long`: how long the part is along x, y and z, for a place that is
    measured from the far edge."""
    kind, *words = line.split()
    everything = set(range(1, len(words) + 1))
    if kind == "tie":
        return everything if mark.startswith(words[0] + ":") else set()
    if kind == "kind" and len(words) == 3:  # slice 1: what a line is, and not what kind of part
        return everything if mark == f"the line at {words[0]} {words[1]}" else set()
    if kind in WORDS:
        if re.search(WORDS[kind], mark):
            return everything
        # The projection decides from where a view is seen, and never its outline.
        return {5} if kind == "view" and re.search(WORDS["projection"], mark) else set()
    if kind == "box":
        return {n for n, word in enumerate(words, 1) if any(near(size, float(word)) for _, size in sizes(mark))}
    return of_a_hole(mark, kind, words, long) if kind in SIZED else set()


def names_a_size(mark):
    """Or a shape that the part lacks: that changes its volume as well."""
    return bool(sizes(mark) or re.search(WORDS["kind"] + r"|\bthat the part does not have\b", mark))
