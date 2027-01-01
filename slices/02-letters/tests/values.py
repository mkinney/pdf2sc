"""Judges what the letters slice reads in one value alone (#525): a size with its limits, a note, a sign with its number, a frame.

    python3 -I slices/02-letters/tests/values.py judge CASES ANSWERS [--a A.tsv ... --b B.tsv ...]      writes ANSWERS, says the counts
    python3 -I slices/02-letters/tests/values.py open CASES --a A.tsv ... --b B.tsv ...                 how many shapes have no label
    python3 -I slices/02-letters/tests/values.py agreed LIST --a A.tsv ... --b B.tsv ...                writes the labels for `values cut`

CASES is what `examples/values cut` wrote. What a value is comes from two lists of labels for its shapes, each made by somebody who
did not see the other (`catalogue.py`, #493); several files of one reader count as one list. Where the two differ there is no answer
and so no test. ANSWERS has each different value once, with how often it comes: for private drawings it is as private as they are.
What is printed is counts by kind, and no value.

A gap counts. `4` with a lower limit of `0` is never `40`, and a sign of a surface finish of which only the number is read is wrong.
Where two digits stand apart by more than 0.42 of a capital, one number (`40`) and two (`4` and `0`) look the same: what would be right
for one of them is `cannot tell`, and never right. Several sure texts for one piece of writing are wrong, wherever they are cut.
Original code, no packages; it shares no code with the reader.
"""

import argparse
import collections
import copy
import csv
import itertools
import pathlib
import re
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import catalogue  # noqa: E402

TOOL = HERE.parents[2] / "target" / "release" / "examples" / "values"
VERDICTS = ("right", "right, marked", "wrong, marked", "WRONG", "nothing", "cannot tell")
KINDS = ("plain sizes", "radii and chamfers", "holes and threads", "tolerances", "signs", "Chinese notes", "the rest")
FINISH = {"finish": "surface finish, machined", "finish-raw": "surface finish, not machined", "finish-any": "surface finish, any way"}
# What a reader of letters can say for each of them.
SAID = {"finish": "√", "finish-raw": "∀", "finish-any": "✓"}
LIMITS, ROW = " ¦ ", " ⏎ "
GEOMETRIC = set("⌖⏥∥⟂◎⌯↗⏤⌭⌓")
NARROW = "\u2009"  # a narrow gap, until it is known what stands on both sides of it
WIDE = "\u2003"  # a wide one
UNCLEAR = "\u200a"  # one beside a narrow digit, as 1 is, that can be no more than its room
GAPS = {"_": NARROW, "__": WIDE, "~": UNCLEAR}  # as `values cut` writes them
OPEN = "\u2007"  # between two digits that can be of one number or of two
MOST = 8  # so many of them in one value are tried in every way
NUMBER = r"\d*\.?\d+"


class Part:
    """Signs of one row and one height: `main`, `small` (a limit) or `sign`, with a box `[]` or a ring `()` or without."""

    def __init__(self, text):
        head, sides, *self.keys = text.split(" ")
        self.kind = head.rstrip("[]()")
        self.around = head[len(self.kind):]
        self.box = [int(n) for n in sides.split(",")]
        self.says, self.loose, self.two = None, False, False
        self.open = None  # what it says with OPEN in it, where nobody can tell one number from two

    def name(self, labels):
        """What it says, or None when a shape of it has no label. A shape that is no writing is left out."""
        out = ""
        for key in self.keys:
            label = GAPS.get(key) or labels.get(key)
            if label is None:
                return None
            if label != "none":
                out += label if label in FINISH else catalogue.NAMES.get(label, label)
        # At the point of a number a narrow gap is no blank, as some fonts leave much room there, and the reader may say either.
        between = rf"(?<=[\d.])[{NARROW}{UNCLEAR}](?=[\d.])"
        out = re.sub(rf"(?<=\d)[{NARROW}{UNCLEAR}](?=\d)", OPEN, out)
        self.loose = bool(re.search(between, out))
        out = re.sub(between, "", out).replace(NARROW, " ").replace(UNCLEAR, " ")
        # Two numbers far apart in one row are two values, but a 0 behind a size is its limit.
        out = re.sub(rf"(?<=[\d°]){WIDE}(?=0(\.0+)?($|[^\d.]))", LIMITS, out)
        self.two = bool(re.search(rf"[\d°.]{WIDE}[\d.]", out))
        out = re.sub(" +", " ", out.replace(WIDE, " ")).strip(" ")
        self.open = out if OPEN in out else None
        self.says = out.replace(OPEN, "")
        return self.says

    def join(self, other):
        """Another piece of the same row, to the right."""
        a, b = self.box, other.box
        self.box = [min(a[0], b[0]), min(a[1], b[1]), max(a[2], b[2]), max(a[3], b[3])]
        if self.open or other.open:
            self.open = f"{self.open or self.says} {other.open or other.says}"
        self.kind, self.says, self.loose, self.two = "main", f"{self.says} {other.says}", self.loose or other.loose, self.two or other.two

    def saying(self, says):
        out = copy.copy(self)
        out.says, out.open = says, None
        return out

    def ways(self):
        """What it can say: each OPEN is nothing (`40`), or it parts two numbers as a limit is parted from its size (`4 ¦ 0`)."""
        if not self.open:
            return [self.says]
        first, *rest = self.open.split(OPEN)
        every = itertools.product(("", LIMITS), repeat=len(rest)) if len(rest) <= MOST else ([""] * len(rest), [LIMITS] * len(rest))
        return [first + "".join(gap + piece for gap, piece in zip(gaps, rest)) for gaps in every]


def rows_of(parts):
    """`4 x` and `M5 ↧ 10` that stand far apart in one row are one row, and so is the sign of a counterbore before its size."""
    out = []
    for part in sorted(parts, key=lambda p: p.box[0]):
        free = part.says and not part.around and part.kind != "small" and part.says not in FINISH
        high = part.box[3] - part.box[1]
        for row in out if free else ():
            least = min(high, row.box[3] - row.box[1])
            if row.says and not row.around and row.kind != "small" and row.says not in FINISH and abs(part.box[3] - row.box[3]) < 0.25 * least:
                row.join(part)
                break
        else:
            out.append(part)
    return [p for p in parts if p in out]


def is_piece(text):
    """Is this no whole value: a count or a sign without its number, a number that ends at its point, a bracket alone, a frame without
    its first cell? Or is it a bare sign of a finish with the size that stands beside it?"""
    head, _, rest = text.removeprefix("surface finish, ").partition(", ")
    if text.startswith("surface finish") and rest and not re.search(r"[\u3400-\u9fff]", rest):
        return not re.fullmatch(rf"(R[az] ?)?{NUMBER}", rest)
    if re.match(rf"\[Ø? ?{NUMBER}\]\[[A-Z]", text):
        return True
    rows = [r.strip() for r in re.split(f"{LIMITS}|{ROW}", text)]
    broken = r"\(?\d* ?[-xX*]|.*[Ø⌴⌵↧]|\d+ ?[-xX] ?[RMC]|.*\d\d\.|.*[A-Z]\d+\.|↧.*|.*- ?↧.*|[^\w√∀✓⟂∥◎⌯⌭⏥⌖↗]*|\d?H .*"
    return any(re.fullmatch(broken, r) for r in rows) or text.count("(") != text.count(")")


def plain(text):
    """Without blanks, but for one between two digits: `2x Ø4` is `2xØ4`, and `4 0` is not `40`."""
    text = text.translate(catalogue.SAME)
    return re.sub(r"(?<![\d.]) +| +(?![\d.])", "", " ".join(text.split()))


def whole(parts):
    """The value as one text for a person: `Ø10 ¦ +0.02 ¦ 0`, `surface finish, machined, 3.2`, `[⟂][0.02][A]`, `(3)`."""
    signs = [p for p in parts if p.says in FINISH]
    others = [p for p in parts if p.says and p not in signs]
    framed = bool(others) and all(p.around for p in others)
    if framed:
        others = sorted(others, key=lambda p: p.box[0])
        text = "".join(p.around[0] + p.says + p.around[1] for p in others)
    elif limited := len(others) == 2 and re.fullmatch(rf"[+-]{NUMBER}°?|0", others[0].says) and re.fullmatch(rf"(.*?\d°?) ?([+-]{NUMBER}°?)( .*)?", others[1].says):
        # Limits as high as the size: the lower one stands in its row, and the upper one above it.
        text = LIMITS.join((limited[1].strip(), others[0].says, limited[2])) + (limited[3] or "")
    else:
        text = ""
        for p in others:
            text += (LIMITS if p.kind == "small" else ROW) * bool(text) + p.says
    return ", ".join([FINISH[p.says] for p in signs] + [text] * bool(text))


def texts_of(line):
    """(sure, [(box, letters)]) from a line of `values ask`."""
    how, *texts = line.split("\t")
    out = []
    for text in texts:
        sides, letters = text.split(" ", 1)
        out.append(([int(n) for n in sides.split(",")[:4]], letters))
    return how == "sure", out


def middle_in(text, part, slack=60):
    x, y = (text[0] + text[2]) / 2, (text[1] + text[3]) / 2
    return part[0] - slack <= x <= part[2] + slack and part[1] - slack <= y <= part[3] + slack


def judge(parts, sure, texts):
    """One of VERDICTS. Each part has to be read right, and as a text of its own, or behind a blank where a text runs on."""
    if not any(p.open for p in parts):
        return judged(parts, sure, texts)
    first = judged(parts, sure, texts)
    for says in itertools.product(*(p.ways() for p in parts)):
        if judged([p.saying(s) for p, s in zip(parts, says)], sure, texts).startswith("right"):
            return "cannot tell"
    return first


def judged(parts, sure, texts):
    """`judge`, where it is known what each part says."""
    parts = [p for p in parts if p.says]
    if not any(c not in "\ufffd " for _, letters in texts for c in letters):
        return "nothing"
    left, good = list(texts), True
    for part in parts:
        want = SAID.get(part.says, part.says.replace(LIMITS, " "))
        own = [t for t in left if middle_in(t[0], part.box)]
        # A blank may stand at the point of a number whose digits stand wide; two texts for one number may not.
        each = [re.sub(r"(?<=\.) +| +(?=\.)", "", plain(t[1])) if part.loose else t[1] for t in own]
        if plain(" ".join(each)) != plain(want):
            good = False
        # Each sure text is taken for a value of its own: a loose 5 of `Ø5` for a length. Only a limit may be one.
        elif sure and len(own) > 1 and [plain(t) for t in each] != [plain(t) for t in part.says.split(LIMITS)]:
            good = False
        left = [t for t in left if t not in own]
    if not good or left:
        good = runs_on(parts, texts)
    # The letters alone do not say that a box or a ring stands around them.
    if any(p.around for p in parts):
        good = False
    if good:
        return "right" if sure else "right, marked"
    return "WRONG" if sure else "wrong, marked"


def runs_on(parts, texts):
    """A text that goes on from a size into its limit is right when a blank stands between the two. Each part once, nothing left."""
    if any(p.around or p.says in FINISH for p in parts):
        return False
    if len(parts) == 2 and parts[1].says[0] == "±" and len(texts) == 1:
        return plain(texts[0][1]) == plain(parts[0].says + parts[1].says)  # ± says itself where the limit begins
    if not texts or not parts:
        return not texts and not parts
    (box, letters), *rest = texts
    words = letters.split()
    for part in parts:
        others = [p for p in parts if p is not part]
        if plain(letters) == plain(part.says) and middle_in(box, part.box) and runs_on(others, rest):
            return True
        for n in range(1, len(words)):
            if plain(" ".join(words[:n])) == plain(part.says):  # behind it a blank, and then the limit
                behind = plain(" ".join(words[n:]))
                if any(behind == plain(p.says) and runs_on([q for q in others if q is not p], rest) for p in others if p.box[0] > part.box[0]):
                    return True
    return False


def kind_of(parts, text):
    """One of KINDS."""
    if re.search(r"[\u3400-\u9fff]", text):
        return "Chinese notes"
    if any(p.says in FINISH or p.around for p in parts) or set(text) & GEOMETRIC:
        return "signs"
    if LIMITS in text or re.search(r"±|^[+-]\d|\d [+-]\d", text):
        return "tolerances"
    if re.fullmatch(rf"{NUMBER}°?", text):
        return "plain sizes"
    if re.fullmatch(rf"(S?R|C)\s?{NUMBER}|{NUMBER} ?x ?{NUMBER}°", text):
        return "radii and chamfers"
    if re.search(r"[Ø↧⌴⌵]|\bM\d|\dx|^\d+-", text):
        return "holes and threads"
    return "the rest"


def table_of(path):
    csv.field_size_limit(1 << 26)
    with open(path, encoding="utf-8", newline="") as file:
        return list(csv.DictReader(file, delimiter="\t", quoting=csv.QUOTE_NONE))


def list_of(paths):
    """{key: label}: a later file fills what an earlier one leaves open."""
    out = {}
    for path in paths:
        for row in table_of(path):
            if out.get(row["key"], "unsure") in catalogue.NO_LABEL:
                out[row["key"]] = row["label"].strip()
    return out


def ask(cases):
    done = subprocess.run([TOOL, "ask", cases], capture_output=True, text=True, encoding="utf-8", check=False)
    if done.returncode:
        raise RuntimeError(done.stderr)
    return done.stdout.splitlines()


def counts(rows):
    """Markdown: a line for each kind, by places; the last column says how many different ones there are."""
    yield "| kind | " + " | ".join(VERDICTS) + " | places | different |"
    yield "|---|" + "---|" * (len(VERDICTS) + 2)
    for kind in (*KINDS, "all"):
        own = [r for r in rows if kind in (r["kind"], "all")]
        made = collections.Counter()
        for r in own:
            made[r["verdict"]] += r["places"]
        yield f"| {kind} | " + " | ".join(f"{made[v]:,}" for v in VERDICTS) + f" | {sum(made.values()):,} | {len(own):,} |"


def is_in_pieces(text, read):
    """Is every letter right, and only the texts are cut at a wrong place? Slice 3 joins texts, but nothing tells it that it should."""
    bare = lambda t: sorted(plain(t.replace(LIMITS, "").replace(ROW, "")).replace(" ", ""))
    return bare(text) == bare(read)


def merged(cases, said, labels):
    """(the different values with what was read, places without an answer, places where the cut is no whole value)"""
    found, unsure, broken = {}, 0, 0
    for n, (case, line) in enumerate(zip(cases, said, strict=True)):
        parts = [Part(p) for p in case["parts"].split("|")]
        if any(p.name(labels) is None for p in parts):
            unsure += 1
            continue
        parts = rows_of(parts)
        text = whole(parts)
        if not text or any(p.two for p in parts) or is_piece(text):
            broken += 1
            continue
        sure, texts = texts_of(line)
        verdict = judge(parts, sure, texts)
        read = LIMITS.join(letters for _, letters in texts)
        row = found.setdefault((text, read, verdict), {"kind": kind_of(parts, text), "says": text, "read": read, "verdict": verdict,
                                                       "places": 0, "case": n, "sheets": set()})
        row["places"] += 1
        row["sheets"].add(case["sheet"])
    return sorted(found.values(), key=lambda r: (KINDS.index(r["kind"]), -r["places"], r["says"])), unsure, broken


def main():
    arg = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    arg.add_argument("what", choices=("judge", "open", "agreed"))
    arg.add_argument("cases", type=pathlib.Path)
    arg.add_argument("answers", type=pathlib.Path, nargs="?")
    arg.add_argument("--a", nargs="+", required=True, type=pathlib.Path)
    arg.add_argument("--b", nargs="+", required=True, type=pathlib.Path)
    given = arg.parse_args()
    a, b = list_of(given.a), list_of(given.b)
    labels = catalogue.agreed(a, b)
    if given.what == "agreed":
        given.cases.write_text("key\tlabel\n" + "".join(f"{k}\t{v}\n" for k, v in labels.items() if v), encoding="utf-8")
        print(f"{sum(v is not None for v in labels.values())} of {len(labels)} shapes have one label")
        return
    cases = table_of(given.cases)
    if given.what == "open":
        keys = collections.Counter(k for c in cases for p in c["parts"].split("|") for k in p.split(" ")[2:] if k not in GAPS)
        none = {k: n for k, n in keys.items() if labels.get(k) is None}
        print(f"{len(keys)} shapes at {sum(keys.values())} places; {len(none)} at {sum(none.values())} places have no label, "
              f"{sum(k not in a for k in none)} of them were never looked at")
        return
    rows, unsure, broken = merged(cases, ask(given.cases), labels)
    with open(given.answers, "w", encoding="utf-8") as file:
        file.write("kind\tsays\tread\tverdict\tplaces\tsheets\tcase\n")
        for r in rows:
            file.write("\t".join(str(len(v) if isinstance(v, set) else v) for v in (r[k] for k in ("kind", "says", "read", "verdict", "places", "sheets", "case"))) + "\n")
    print("\n".join(counts(rows)))
    pieces = sum(r["places"] for r in rows if r["verdict"] == "WRONG" and r["kind"] != "signs" and is_in_pieces(r["says"], r["read"]))
    print(f"\n{pieces:,} of the WRONG have each letter right, and are cut into texts at a wrong place.")
    print(f"{unsure:,} places have a shape without a sure label and are no test; {broken:,} are a piece or two values in one cut, and no test either.")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
