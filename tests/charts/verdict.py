"""What came out for one case of the table (#301): one word for all of its sizes, and why. The comparison itself is that of compare.py, and for the
tolerance sheets that of their own score.py; no line of the reader is used. Original code, no packages.

    right    as the table says, and nothing asks
    marked   the same, with a "check this"
    asked    not right, but the reader asks: a person looks
    missed   nothing came out, and nothing asks
    wrong    another size, or one that is not there, and nothing asks: the worst
"""

import json
import re
import subprocess
import sys

from compare import compare, grown, in_row, letters
from ink import said

STATES = ("right", "marked", "asked", "missed", "wrong")
FROM_SCORE = {"other": "wrong"}  # the word of the tolerance sheets for a number that was taken for something else
AWAY = ", not at its place"  # the value is right, and it is tied to other points than those it measures


def one_word(rows):
    """(state, why) from the rows of compare(): the worst of them counts."""
    states, why = [], []
    away = False
    for state, want, reason, marked, tied in rows:
        if state in ("wrong", "invented"):
            state = "asked" if marked else "missed" if want and reason.startswith("a note: ") else "wrong"  # only told as a note: no size came out
        elif state == "missed" and marked:
            state = "asked"
        states.append(state)
        away = away or tied is False
        if state != "right" or tied is False:
            why.append((STATES.index(state), f"{want['text']}: {reason or 'at other points'}" if want else f"made up: {reason}"))
    state = max(states, key=STATES.index)
    return state + (AWAY if away and state in ("right", "marked") else ""), "; ".join(w for _, w in sorted(why, reverse=True)[:3])


def left_out(sizes):
    return {words.replace(" ", ""): why for words, why in sizes.get("left", [])}


OWN = re.compile(r"\d ?(?:(mm)|(?:in(?:ch)?\b\.?|\"))", re.IGNORECASE)
MM = {"mm": 1.0, "inch": 25.4}


def in_unit_of(labels, sizes):
    """The sizes that name their own unit, with their numbers in the unit of the labels: the reader gives 20 for `20 mm` when it knows no unit of the
    sheet, and also when it takes the sheet as one in mm. A number without a unit stays as it is."""
    out = []
    for size in sizes["sizes"]:
        own = OWN.search(size["text"] or "")
        if own and size["kind"] != "angle" and size["value"] is not None:
            k = MM[sizes.get("unit") or ("mm" if own[1] else "inch")] / MM[labels["unit"]]
            limits = size["tolerance"] and [k * v for v in size["tolerance"]]
            size = {**size, "value": k * size["value"], "tolerance": limits}
        out.append(size)
    return out


def of_shape(labels, sizes, number=0):
    """A case with a shape, by itself or as box `number` of a large sheet."""
    view = labels["views"][number]
    wants = [z for z in labels["sizes"] if z["view"] == number]
    if "refused" in sizes:
        return ("missed" if wants else "right"), f"the file is refused: {sizes['refused']}"
    left = left_out(sizes)
    rows = []
    for state, want, why, marked, tied in compare(wants, in_unit_of(labels, sizes) + sizes["notes"], view["box"]):
        if state == "missed" and not why:
            why = f"left out: {left[key]}" if (key := want["text"].replace(" ", "")) in left else "not found"
        rows.append((state, want, why, marked, tied))
    return one_word(rows)


def of_text(text, size, texts, sizes):
    """A row of words: its letters, and what it means. `size`: of the letters, in points."""
    words, box = said(text["parts"]), grown(text["box"], 0.4 * size)
    mine = lambda some: in_row(some, box, text["turn"], 1.3 * size)
    whole, lost = letters(words, mine(texts), box)
    if not whole:
        return "missed" if len(lost) == len(set(words) - {" "}) else "wrong", f"letters lost: {' '.join(lost) or 'none, but there are too many'}"
    if text["means"]["kind"] == "letters":
        return "right", ""
    found = sizes.get("sizes", []) + sizes.get("notes", [])
    rows = compare([{**text["means"], "text": words, "box": text["box"]}], mine(found), box, loose=("NotJoined",))
    left = left_out(sizes)
    named = [(state, want, why or (f"left out: {left[words.replace(' ', '')]}" if state == "missed" and words.replace(" ", "") in left else "not found" if state == "missed" else why), marked, None)
             for state, want, why, marked, _ in rows]
    return one_word(named)


def of_tolerance(known, found, number=None):
    """A box of a tolerance sheet, judged as tests/charts/tolerances does it. `number`: its box on the full sheet."""
    import score  # noqa: PLC0415  (tests/charts/tolerances/score.py)
    some = [r for r in score.sheet(known, found) if number in (None, r[0]["id"])]
    _, state, text, doubts = some[0]
    return FROM_SCORE.get(state, state), "" if state == "right" else text + (f"; it asks: {doubts[0]}" if doubts else "")


def ask(program, paths, each=40):
    """{path: what the program says}. A file that ends the program is asked for by itself, so that it does not take others with it."""
    out = {}
    for i in range(0, len(paths), each):
        some = paths[i:i + each]
        done = subprocess.run([str(program), *map(str, some)], capture_output=True, text=True, encoding="utf-8", timeout=120)
        lines = done.stdout.splitlines()
        if done.returncode == 0 and len(lines) == len(some):
            out |= {path: json.loads(line) for path, line in zip(some, lines)}
        elif len(some) > 1:
            out |= ask(program, some, 1)
        else:
            out[some[0]] = {"refused": done.stderr.strip() or "the program ended"}
            print(f"{program}: {out[some[0]]['refused']}", file=sys.stderr)
    return out
