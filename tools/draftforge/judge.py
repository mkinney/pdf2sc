"""Compares what was read and built with what DraftForge says of the sheet (#115). Shares no code with the reader and asks for no data:
test_judge.py has its tests. Original code, no packages.

READING. An annotation with a value is a size; labels, heads and the cells of a table are none. What was read belongs to the
annotation in whose box its middle lies. What the sheet says and what was read are two lists of (kind, number), each thing once as often
as it stands there: the value, a count where one is written, a depth, a pitch, each further size. Equal ones are paired off one by one.
What is left of the sheet is lost, what is left of the reading is made up, and the size is right only when nothing is left.
A number whose kind the sheet does not tell (the 1.1 of Ø22.4 X 1.1) has the kind None: it is compared by its number, and counted apart.
"Marked" is what says something about this one number: a doubt, or that it does not fit its line. That all numbers of a picture
come from a picture is told once for the sheet, and is no mark here.

PART. Right is one body whose volume is within 0.1 % and whose box is within 0.01 mm, wide, deep and high as the sheet has it. Volume and
box do not see a hole in a wrong place, or a part that is the mirror image."""

import math
import re

READ = ("right", "right, marked", "wrong, marked", "wrong", "not found")
BUILT = ("right", "right, marked", "wrong, marked", "wrong", "sketch", "refused")
MARK = "?? check this: "  # plugin/importer/ci/units.py
NO_SIZE = {"table_cell", "table_head", "table", "both_ends", "symmetry_note"}
NUMBER = r"\d+(?:\.\d+)?|\.\d+"
SIZES = ("length", "diameter", "radius", "angle")  # what the reader calls a size
BY = "[xX×]"
SIGNS = ((r"Ø|[PB]CD", "diameter"), (r"(?<![A-Z])M", "thread"), (r"(?<![A-Z])C", "chamfer"), (r"(?<![A-Z])S?R", "radius"), (r"DEPTH|↧", "depth"))


def is_size(a):
    return bool(a["value"]) and a["kind"] not in ("label", "projection") and a.get("role") not in NO_SIZE


def numbers(text):
    return [float(n) for n in re.findall(NUMBER, text)]


def is_count(before, number, after):
    """4X Ø5, 4 X Ø5, 4X 13, 4 HOLES Ø5, Ø5 (4), 1.3 WIDE, 2X. In 2 x 45° the 2 is a size, in 2X 45° it is a count."""
    if not number.isdigit():
        return False
    if re.match(r" ?(?:HOLES|SLOTS|PLACES|PLCS|SIDES|OFF)\b", after) or before.endswith(" (") and after.startswith(")"):
        return True
    if re.search(r"(?:^|\n)\s*$", before):
        return bool(re.match(rf" ?{BY}(?=\s*[A-WYZØ?]|$)|{BY}(?=\s|[\d.]+\s?°)", after))
    return bool(re.search(r"[\s,]$", before) and re.fullmatch(f"{BY}[?]?", after))


def items(text, alone=None):
    """[(kind, number)] of a text, in its order. `alone` is the kind of a number without a sign that has only a count beside it."""
    out, end = [], 0
    for found in re.finditer(NUMBER, text):
        before, after = text[:found.start()], text[found.end():]
        sign = next((kind for s, kind in SIGNS if re.search(rf"(?:{s})\s*$", before.upper())), None)
        letters = re.search(r"([A-Z]+)$", re.sub(f"{BY}$", "", before)) or re.match(r"([A-WYZ])(?![A-Za-z])", after)
        if sign:
            kind = sign
        elif is_count(before, found[0], after):
            kind = "count"
        elif re.match(r"\s*(?:DEEP|DP|DEPTH)\b", after):
            kind = "depth"
        elif re.match(r"\s*°", after):
            kind = "angle"
        elif re.match(rf"\s*{BY}\s*(?:{NUMBER})\s*°", after):
            kind = "chamfer"
        elif out and out[-1][0] == "thread" and re.fullmatch(rf"\s*{BY}\s*", text[end:found.start()]):
            kind = "pitch"
        elif re.match(r"\s*WIDE\b", after):
            kind = "length"
        else:
            kind = f"letter {letters[1]}" if letters else None  # the fit of Ø10 H7 and of M8 - 6H
        out.append((kind, float(found[0])))
        end = found.end()
    sizes = [i for i, (kind, _) in enumerate(out) if kind != "count"]
    if len(sizes) == 1 and out[sizes[0]][0] is None:
        out[sizes[0]] = (alone, out[sizes[0]][1])
    return out


def written(a):
    """What the sheet says in one callout. FULL R has a value only in the set, and nobody can read it: it is never right."""
    return items(a["text"], "length" if a["kind"] in ("linear", "aligned") else None) or [(None, a["value"])]


def said(r):
    """What one reading says: its text, its value, its count and its words. A value or a count that its text or words have too is there
    once, and so is a word that only repeats the text. A size without a value (?122) has read no number but those of its words."""
    value, text = r.get("value"), "" if r.get("value", 0) is None else r["text"]
    alone = r["kind"] if r["kind"] in (*SIZES, "depth") else None
    out = items(text, alone)
    words = [w for w in r.get("words", ()) if w != text]
    if value is not None:
        kind, at = r["kind"], next((i for i, (_, n) in enumerate(out) if n == value), None)
        # The reader has no word for a thread or a chamfer at a line: M8 is a diameter to it, and 2 with x 45° beside it a length.
        if at is not None and (out[at][0], kind) in (("thread", "diameter"), ("chamfer", "length")):
            kind = out[at][0]
        elif kind == "length" and any(re.match(rf"{BY}\s*(?:{NUMBER})\s*°", w) for w in words):
            kind = "chamfer"
        out[slice(0, 0) if at is None else slice(at, at + 1)] = [(kind, value)]
    for w in words:
        out += [("count", float(w[1:-1]))] if re.fullmatch(r"\(\d+\)", w) else items(w, alone if w == r["text"] else None)
    if r["count"] != 1 and ("count", r["count"]) not in out:
        out.append(("count", float(r["count"])))
    return out


def compared(a, its):
    """([[kind, number, is it marked]] that is lost, [[text, kind, number, is it marked]] that is made up). What is made up has the mark of
    its reading. What is lost has the mark of the reading that should have it: the one with the number before it in the callout, else
    with the one after it. A mark at the Ø says nothing of the depth beside it."""
    sheet, owner = written(a), {}
    untold = {n for kind, n in sheet if kind is None}
    # The reading with the fewest strange numbers takes its own first; of two alike the marked one, so that one without a mark is seen.
    order = sorted(its, key=lambda r: (sum(i not in sheet and i[1] not in untold for i in said(r)), not is_marked(r)))
    left = [(r, *item) for r in order for item in said(r)]
    for told in (True, False):  # first those of the same kind, then those whose kind the sheet does not tell
        for at, (kind, number) in enumerate(sheet):
            if at in owner or not told and kind is not None:
                continue
            pair = next((i for i, (_, k, n) in enumerate(left) if n == number and (k == kind or not told)), None)
            if pair is not None:
                owner[at] = left.pop(pair)[0]

    def marked(at):
        near = next((i for i in (*range(at - 1, -1, -1), *range(at + 1, len(sheet))) if i in owner), None)
        return all(map(is_marked, its)) if near is None else is_marked(owner[near])

    lost = [[*item, marked(at)] for at, item in enumerate(sheet) if at not in owner]
    return lost, [[r["text"], kind, number, is_marked(r)] for r, kind, number in left]


def owners(annotations, readings, wide, high):
    """{number of a reading: number of the annotation in whose box it stands}. Half a line around the box is its own too. A callout that
    the set writes in two lines has a box for the first one only, so what stands below it is its own when it shares a number."""
    out = {}
    for i, r in enumerate(readings):
        if not r["corners"]:
            continue
        x, y = (sum(p[k] for p in r["corners"]) / len(r["corners"]) * long for k, long in ((0, wide), (1, high)))
        near = []
        for j, a in enumerate(annotations):
            left, top, right, low = a["text_box"]
            line = min(right - left, low - top) / (a["text"].count("\n") + 1)
            below = 2 * line if set(numbers(r["text"])) & set(numbers(a["text"])) else line / 2
            if left - line / 2 <= x <= right + line / 2 and top - line / 2 <= y <= low + below:
                near.append((math.hypot(x - (left + right) / 2, y - (top + low) / 2), j))
        if near:
            out[i] = min(near)[1]
    return out


def is_marked(r):
    return bool(r["doubts"]) or r.get("fits") is False


def reading(meta, read):
    """(the verdict for each size of the sheet, with what was read there; what was read where the sheet has no size)"""
    wide, high, annotations = meta["drawing"]["image"]["width"], meta["drawing"]["image"]["height"], meta["annotations"]
    readings = read.get("sizes", []) + read.get("notes", [])
    owner = owners(annotations, readings, wide, high)
    unused = [re.sub(r"\s", "", text) for text, _ in read.get("left", [])]
    verdicts = []
    for j, a in enumerate(annotations):
        if not is_size(a):
            continue
        its = [r for i, r in enumerate(readings) if owner.get(i) == j]
        lost, made_up = compared(a, its) if its else ([], [])
        now = "not found"  # all of it is lost
        if its:
            wrong = lost + made_up
            now = ("wrong" if wrong else "right") + (", marked" if (all(w[-1] for w in wrong) if wrong else any(map(is_marked, its))) else "")
        verdicts.append({
            "text": a["text"], "now": now, "lost": lost, "made up": made_up, "not told": [n for kind, n in written(a) if kind is None],
            "named": any(re.sub(r"\s", "", line) in unused for line in a["text"].split("\n")),
            "read": [[r["text"], r.get("value"), r["count"], r.get("words", []), r["doubts"]] for r in its],
        })
    invented = [{"text": r["text"], "marked": is_marked(r), "other": i in owner} for i, r in enumerate(readings)
                if numbers(r["text"]) and not (i in owner and is_size(annotations[owner[i]]))]
    return verdicts, invented


def differs(meta, part):
    """What is not as it should be, in words; nothing when the part is right."""
    if len(part["bodies"]) != 1:
        return f"{len(part['bodies'])} bodies"
    (body,), check = part["bodies"], meta["check"]
    box = [b - a for a, b in zip(body["low"], body["high"])]
    right = [check["bbox_mm"][i + 3] - check["bbox_mm"][i] for i in range(3)]
    volume = body["volume"] / check["volume_mm3"] - 1
    out = []
    if any(abs(a - b) > 0.01 for a, b in zip(box, right)):
        turned = all(abs(a - b) <= 0.01 for a, b in zip(sorted(box), sorted(right)))
        out.append("turned" if turned else "box " + " x ".join(f"{v:.2f}" for v in box) + ", not " + " x ".join(f"{v:.2f}" for v in right))
    if abs(volume) > 0.001:
        out.append(f"volume {100 * volume:+.2f} %")
    return ", ".join(out)
