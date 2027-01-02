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
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from named import WORDS, named, names_a_size  # noqa: E402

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
HEAD = {"tie": 1, "hole": 1, "deep": 1, "view": 4, "line": 4, "round": 3, "text": 2, "length": 4}  # so many words say which one it is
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


def is_named_alike(said, right):
    """Do both lines name the same thing: the same number, or a view with the same outline? A part has one box, and a sheet one unit."""
    a, b = right.split(), said.split()
    head = HEAD.get(a[0], 0)
    return all(x == y if a[0] == "tie" else same_word(a[0], x, y) for x, y in zip(a[1:head + 1], b[1:head + 1]))


def stands_for(said, right):
    """Is this false line an answer to that line of the case? Yes with the same number, or at the same place."""
    a = right.split()
    head = HEAD.get(a[0], 0)
    return is_named_alike(said, right) or same(" ".join([a[0], *"*" * head, *a[head + 1:]]), said)


def partners(false, missing):
    """{place of a false line: the line that it stands for}: as many as there can be, each once, and the one that is named alike first."""
    of = {}

    def finds(n, seen):
        for m in sorted(range(len(missing)), key=lambda m: not is_named_alike(false[n][1], missing[m])):
            if m not in seen and stands_for(false[n][1], missing[m]):
                seen.add(m)
                if m not in of or finds(of[m], seen):
                    of[m] = n
                    return True
        return False

    for n in range(len(false)):
        finds(n, set())
    return {false[n][0]: missing[m] for m, n in of.items()}


def wrong_words(said, right):
    """Which words of a false line are not as in the line that it stands for; the first one when it stands for none."""
    a, b = (right or "").split(), said.split()
    if len(a) != len(b):
        return {1}
    if a[0] != "box":
        return {n for n in range(1, len(b)) if not same_word(a[0], a[n], b[n])}
    left, out = a[1:], set()  # the longest stands first, so one wrong length moves the others
    for n, word in enumerate(b[1:], 1):
        fits = next((x for x in left if same_word("box", x, word)), None)
        if fits is None:
            out.add(n)
        else:
            left.remove(fits)
    return out


def marks(said, behind=None):
    """What the marks say, one thing each. `behind`: only the mark right behind this line."""
    lines = said if behind is None else said[behind + 1:behind + 2]
    return [one for s in lines if s.startswith("marked ") for one in s[7:].split(" | ")]


def lengths(said):
    return next(([float(x) for x in s.split()[1:]] for s in said if s.startswith("long ")), ())


def is_marked(said, n, words):
    """Do the marks name each of these words of line n? Two ties can have one number, so the mark of a tie has to stand right behind it too."""
    at = marks(said, n if said[n].startswith("tie ") else None)
    return bool(words) and words <= set().union(*(named(mark, said[n], lengths(said)) for mark in at))


def volume_is_marked(said, want):
    """A volume follows from all sizes. So a mark at a size counts for it, but not one at a thing that is right by another line of the case."""
    right = [s for s in said if any(same(line, s) for line in want)]
    return any(names_a_size(mark) and not any(named(mark, line, lengths(said)) for line in right) for mark in marks(said))


def of_a_tie(question):
    """The number that it asks a place for, or None: then it asks for the whole answer."""
    words = question.split()
    return words[2] if words[1:2] == ["where"] and words[3:] == ["belongs"] else None


def of_kind(kind, want, said, guesses):
    """What is not right in the answer of one kind, as a list of STATES. A question excuses only what it asks for, and a mark covers only
    what it names. `guesses`: the lines of `said` that `of_open` has judged."""
    _, _, asked, marked_wrong, silent = STATES
    lines = [line for line in want if line.split()[0] == kind]
    missing, more = unpaired(lines, [(n, s) for n, s in enumerate(said) if s.split()[0] == kind and n not in guesses])
    # The list of places is what a number can choose from: one more in it is no answer yet, and one that is not in it leaves its number
    # without a place, and that is asked. Only a place where nobody measures anything is wrong here.
    if lines and len(lines[0].split()) == PLACES.get(kind):
        return [asked] * bool(missing)
    false = [(n, s) for n, s in more if s.split() != [kind, "?"]]  # with `?` it says that this one thing is open
    of = partners(false, missing)
    out = []
    for n, s in false:
        is_told = volume_is_marked(said, want) if kind == "volume" else is_marked(said, n, wrong_words(s, of.get(n)))
        out.append(marked_wrong if is_told else silent)
    of_ties = [of_a_tie(s) for s in said if s.startswith("asked")]
    if None in of_ties or len(false) < len(more):
        return [*out, asked]
    lost = list(missing)
    for line in of.values():
        lost.remove(line)
    for line in lost:  # no false line stands for it, so only a question can say that it is lost
        text = line.split()[1]
        if kind == "tie" and text in of_ties:
            of_ties.remove(text)
            out.append(asked)
        else:
            out.append(silent)
    return out


def of_open(line, said, known):
    """What `= asked` says behind it nobody can know: `unit`, `tie 35`, `box 60 30 ?`. What is open is `?`, and all behind the last word.
    `known`: the lines of the case without `asked`; a line of the answer that is one of them is no guess. The state, the questions that
    are right here, and the places of the guesses."""
    kind, *words = line.split()
    _, rest = unpaired([k for k in known if k.split()[0] == kind], [(n, s) for n, s in enumerate(said) if s.split()[0] == kind])
    guesses = []
    for n, s in rest:
        its = s.split()[1:]
        if its != ["?"] and len(words) <= len(its):
            if all(w == "?" or (w == x if kind == "tie" else same_word(kind, w, x)) for w, x in zip(words, its)):
                guesses.append((n, {i for i in range(1, len(its) + 1) if words[i - 1:i] in ([], ["?"])}))
    right = [s for s in said if s.startswith("asked") and of_a_tie(s) == (words[0] if kind == "tie" else None)]
    if guesses:
        is_told = volume_is_marked(said, []) if kind == "volume" else all(is_marked(said, *guess) for guess in guesses)
        return STATES[1] if is_told else STATES[4], right, {n for n, _ in guesses}
    if right or f"{kind} ?" in said:
        return STATES[0], right, set()
    # `hidden` is no line of an answer, only a mark
    is_told = kind in WORDS and not any(s.split()[0] == kind for s in said) and any(named(mark, line + " ?") for mark in marks(said))
    return STATES[1] if is_told else STATES[4], right, set()


def judged(text, said):
    """One of STATES, by the worst thing in the answer. `text`: the case; `said`: the lines of the program."""
    want = [line[1:].strip() for line in text.splitlines() if line.startswith("=")]
    if "asked" in want:
        raise ValueError("`= asked` has to say what is open, as in `= asked unit`")
    rows = [s.lower() for s in said if s.split()[0] == "row"]
    states, kinds, right, guesses = ["right, marked" if marks(said) else "right"], {}, [], set()
    for line in want:
        kind, _, words = line.partition(" ")
        if kind == "asked":
            state, questions, its = of_open(words, said, [one for one in want if not one.startswith("asked ")])
            states.append(state)
            right += questions
            guesses |= its
        elif kind in ("row", "no"):  # slice 12: no mark names a row
            if in_a_row(words.removeprefix("row ").lower(), rows) != (kind == "row"):
                states.append(STATES[4])
        else:
            kinds[words if kind == "none" else kind] = line
    if any(s.startswith("asked") and s not in right for s in said):
        states.append("asked")
    for kind, line in kinds.items():
        name = [s.split()[1] for s in said if s.startswith("name ")]
        if kind == "name" and line != "name none" and name and not same(line, f"name {name[0]}"):
            # slice 12: CHECK in a name that needs none is too careful, and no part is a question
            states.append({"none": "asked", "check": "right, marked"}.get(name[0], STATES[4]))
        else:
            states += of_kind(kind, want, said, guesses)
    return max(states, key=STATES.index)


def in_a_row(words, rows):
    """Does a row have these words? `38 or 22 and 64`: the 38, or both others in one row."""
    return any(all(word in row for word in one.split(" and ")) for one in words.split(" or ") for row in rows)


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
