"""The small cases of each slice (#301): one thing each, in one short text file, `slices/<slice>/cases/<name>.txt`. README.md beside this
file has their words. `pdf2sc-score cases` says what the program of today answers; whether that is right is judged here, by the lines of
the case that begin with `=`. Nothing of the program is used for that. Original code, no packages.

    python3 -I tools/score/cases.py                  each slice
    python3 -I tools/score/cases.py 05-views         one slice
    python3 -I tools/score/cases.py two-views        one case, with what came out
    python3 -I tools/score/cases.py --write          writes cases.tsv, what each case that is not right gives today
"""

import collections
import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
TOOL = HERE / "target" / "release" / "pdf2sc-score"
KNOWN = HERE / "cases.tsv"
STATES = ("right", "right, marked", "asked", "wrong, marked", "WRONG WITHOUT A MARK")
# How far a number may be off: points of the page where a case has points, mm where it has a part, and a share of a volume.
NEAR = {"line": 0.6, "round": 1, "text": 2, "view": 1.5, "length": 2, "tie": 2, "angle": 3, "box": 0.05, "hole": 0.05, "deep": 0.05, "says": 1e-6}
# The program has one word for the three lines of a size.
OF_A_SIZE = {"dimension", "extension", "leader"}
PLACES = {"length": 5, "round": 4, "angle": 3}  # slice 6, and how many words such a line has: a round of slice 1 has more
OWN_MARK = {"tie", "unit", "scale", "projection"}  # a mark of these stands right behind its line
SHARE = {"volume": 0.005, "scale": 0.01}


def number(word):
    try:
        return float(word)
    except ValueError:
        return None


def same_word(kind, a, b):
    """`*` in a case: whatever it is."""
    x, y = number(a), number(b)
    if a == "*" or a == b or kind == "kind" and b == "size" and a in OF_A_SIZE:
        return True
    if x is None or y is None:
        return a.lower() == b.lower()
    return abs(x - y) <= max(NEAR.get(kind, 1e-6), SHARE.get(kind, 0) * abs(x))


def same(right, said):
    """Is this line of the answer that line of the case? A line, a length and a tie may be named from either end."""
    a, b = right.split(), said.split()
    if len(a) != len(b) or a[0] != b[0]:
        return False
    turned = [b]
    first = {"line": 1, "length": 1, "tie": 2}.get(a[0])
    if first and len(b) >= first + 4 and number(b[first]) is not None:
        turned.append(b[:first] + b[first + 2:first + 4] + b[first:first + 2] + b[first + 4:])
    return any(all(same_word(a[0], x, y) for x, y in zip(a, one)) for one in turned)


def unpaired(right, said):
    """The lines of the case that the answer has not, and the (place, line) of the answer that the case has not."""
    missing, left = [], list(said)
    for one in right:
        fits = next((s for s in left if same(one, s[1])), None)
        if fits is None:
            missing.append(one)
        else:
            left.remove(fits)
    return missing, left


def of_kind(kind, lines, said):
    """What is not right in the answer of one kind, as a list of STATES. A question excuses only what it asks for, and a mark only what it
    stands at: behind its own line for a tie, a unit, a scale and a projection, anywhere for what is said of the whole part."""
    _, _, asked, marked_wrong, silent = STATES
    is_mark = lambda n: n < len(said) and said[n].split()[0] == "marked"
    any_mark = any(map(is_mark, range(len(said))))
    missing, more = unpaired(lines, [(n, s) for n, s in enumerate(said) if s.split()[0] == kind])
    # The list of places is what a number can choose from: one more in it is no answer yet, and one that is not in it leaves its number
    # without a place, and that is asked. Only a place where nobody measures anything is wrong here.
    if lines and len(lines[0].split()) == PLACES.get(kind):
        return [asked] * bool(missing)
    false = [n for n, s in more if s.split() != [kind, "?"]]  # with `?` it says that this one thing is open
    out = [marked_wrong if (is_mark(n + 1) if kind in OWN_MARK else any_mark) else silent for n in false]
    questions = [s.split() for s in said if s.split()[0] == "asked"]
    of_ties = [q[2] for q in questions if q[1:2] == ["where"] and q[3:] == ["belongs"]]
    if len(of_ties) < len(questions) or len(false) < len(more):
        return [*out, asked]
    lost = []
    for line in missing:
        text = line.split()[1]
        if kind == "tie" and text in of_ties:
            of_ties.remove(text)
            out.append(asked)
        else:
            lost.append(line)
    if len(lost) > len(false):  # a false line stands for one that is missing; what is lost beyond that is said nowhere
        out.append(marked_wrong if any_mark and kind not in OWN_MARK else silent)
    return out


def judged(text, said):
    """One of STATES, by the worst thing in the answer. `text`: the case; `said`: the lines of the program."""
    want = [line[1:].strip() for line in text.splitlines() if line.startswith("=")]
    marked, asked = (any(s.split()[0] == word for s in said) for word in ("marked", "asked"))
    if "asked" in want:  # nobody can know it: a question is right, and a mark at a guess is the next best
        return "right" if asked else "right, marked" if marked else STATES[4]
    kinds = collections.defaultdict(list)
    for line in want:
        kind = line.split()[0]
        if kind == "none":
            kinds[line.split()[1]] = []
        elif kind in ("row", "no"):
            words = line.split(None, 1)[1].removeprefix("row ").lower()
            kinds.setdefault("rows", []).append((kind == "row", words))
        else:
            kinds[kind].append(line)
    rows = " ¦ ".join(s for s in said if s.split()[0] == "row").lower()
    states = ["right, marked" if marked else "right", *["asked"] * asked]
    if not all((words in rows) == is_there for is_there, words in kinds.pop("rows", [])):
        states.append("wrong, marked" if marked else STATES[4])
    for kind, lines in kinds.items():
        name = [s.split()[1] for s in said if s.startswith("name ")]
        if kind == "name" and lines[0].split()[1] != "none" and name and not same(lines[0], f"name {name[0]}"):
            # slice 12: CHECK in a name that needs none is too careful, and no part is a question
            states.append({"none": "asked", "check": "right, marked"}.get(name[0], STATES[4]))
        else:
            states += of_kind(kind, lines, said)
    return max(states, key=STATES.index)


def found(only=""):
    """[(slice, name, text)]: all cases, or those of a slice, or the one with this name."""
    files = sorted((ROOT / "slices").glob("*/cases/*.txt"))
    all_cases = [(f.parents[1].name, f.stem, f.read_text(encoding="utf-8")) for f in files]
    return [c for c in all_cases if not only or only in c[:2]]


def number_of(folder):
    """The number of a slice from the name of its folder: 05-views is 5."""
    return folder.split("-")[0].lstrip("0")


def run(cases, tool=TOOL):
    """[(slice, name, state, what was said)]"""
    jobs = [json.dumps({"slice": number_of(folder), "name": f"{folder}/{name}", "text": text}) for folder, name, text in cases]
    done = subprocess.run([tool, "cases"], input="\n".join(jobs), stdout=subprocess.PIPE, text=True, check=True)
    said = {r["name"]: r for r in map(json.loads, done.stdout.splitlines())}
    out = []
    for folder, name, text in cases:
        row = said[f"{folder}/{name}"]
        if "fault" in row:
            raise SystemExit(f"{folder}/{name}: {row['fault']}")
        out.append((folder, name, judged(text, row["said"]), row["said"]))
    return out


def counts(rows):
    """{slice: {state: how many}}"""
    out = collections.defaultdict(collections.Counter)
    for folder, _, state, _ in rows:
        out[folder][state] += 1
    return out


def known_lines(rows):
    return [f"{folder}/{name}\t{state}" for folder, name, state, _ in rows if not state.startswith("right")]


def main(args):
    write = "--write" in args
    only = next((a for a in args if not a.startswith("-")), "")
    rows = run(found("" if write else only))
    if not rows:
        raise SystemExit(f"no slice and no case is called {only}")
    if write:
        head = "# What a small case gives today where it is not right (#301): its slice and its name, and the verdict. cases.py --write makes it.\n"
        KNOWN.write_text(head + "\n".join(known_lines(rows)) + "\n", encoding="utf-8")
    for folder, name, state, said in rows:
        if only or not state.startswith("right"):
            print(f"{folder}: {name}: {state}")
            if only == name or only and not state.startswith("right"):
                print(*(f"    {s}" for s in said), sep="\n")
    for folder, count in counts(rows).items():
        print(f"{folder}: {sum(count.values())} cases, " + ", ".join(f"{count[s]} {s}" for s in STATES if count[s]))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main(sys.argv[1:])
