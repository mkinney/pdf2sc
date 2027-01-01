"""What does the reader make of the notes with both units (#418)? It reads the sheets of dual.py, and what it says at the hole is compared
with what a person reads there: each diameter, each depth, the angle of a countersink and how many holes, in the unit of the sheet.

python3 -I tests/sheets/score_dual.py <example program "sizes" of reader/> [--seeds 2] [--list] [--strict]

right: all of it, and nothing asks. marked: all of it, and something asks. asked: something is not right or not there, and something asks.
left out: no round is read there, and the note stands in the list of what was left out. WRONG, NO MARK: something is not right or not
there, and nothing says so; of a note with two numbers that do not agree, also each answer that takes one of them and does not say that
they differ, and of a size with the number of the other unit only, each answer that takes it and does not ask there. Worse than in one unit: the
same note on the same sheet with one number for each size does better. `--strict` ends with an error when a sheet is one of the last two.
The judge shares no code with what it judges. Original code, no packages.
"""

import argparse
import collections
import concurrent.futures
import json
import pathlib
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from dual import FORMS, write  # noqa: E402

STATES = ("right", "marked", "asked", "left out", "WRONG, NO MARK")
WRONG, WORSE = STATES[-1], "worse than in one unit"
AT_ONCE = 40  # files for one run of the program
FIRST = re.compile("\u00d8 ?[.0-9]")
NUMBER = re.compile(r"\d*\.?\d+")
UNIT = {"mm": "mm", "inch": "in"}
BOTH, KIND = re.compile("-(own|other)"), re.compile("-(square|round)")


def read(program, paths):
    some = [paths[i:i + AT_ONCE] for i in range(0, len(paths), AT_ONCE)]
    ask = lambda part: subprocess.run([str(program), *map(str, part)], capture_output=True, text=True, check=True).stdout.splitlines()
    with concurrent.futures.ThreadPoolExecutor(4) as pool:
        return [json.loads(line) for lines in pool.map(ask, some) for line in lines]


def judged(truth, got):
    """(the state, what was read at the hole)"""
    note = truth["note"]
    # The lengths of the block stand at their lines; a number of the note that was taken for a length stands at none.
    rounds = [one for one in got.get("sizes", []) if one["kind"] != "length" or not one["points"]]
    depths = [one for one in got.get("notes", []) if one["about"] == "depth"]
    said = [f"{one['text']} = {one['value']}, {one['count']}x, {' '.join(one['words'])}{'' if one['sure'] else ' ' + str([d[0] for d in one['doubts']])}" for one in rounds]
    said += [f"{one['text']}{' ' + str([d[0] for d in one['doubts']]) if one['doubts'] else ''}" for one in depths]
    asks = any(not one["sure"] for one in rounds) or any(one["doubts"] for one in depths)
    # A depth is right when its note has this number and no other one.
    deep = [[float(n) for n in NUMBER.findall(one["text"])] for one in depths]
    words = " ".join(word for one in rounds for word in one["words"])
    right = (sorted(one["value"] or 0 for one in rounds) == sorted(note["diameters"]) and deep == [[n] for n in note["depths"]]
             and (note["angle"] is None or f"{note['angle']}°" in words) and all(one["count"] == note["count"] for one in rounds[:1])
             and got.get("unit") in (truth["unit"], UNIT[truth["unit"]]))
    if not rounds and any(FIRST.search(text) for text, _ in got.get("left", [])):
        return "left out", ""
    if note["single"] is not None:
        # The question has to stand at this number, and not at another one of the note.
        sure = [one["value"] for one in rounds if one["sure"]] + [n for one, numbers in zip(depths, deep) if not one["doubts"] for n in numbers]
        return (WRONG if note["single"] in sure or not asks else "asked"), "; ".join(said)
    if "must_ask" in truth:
        differ = any(doubt[0] == "NotTheSame" for one in [*rounds, *depths] for doubt in one["doubts"])
        is_taken = note["not_sure"] in [one["value"] for one in rounds] + [n for numbers in deep for n in numbers]
        return ("asked" if differ or (asks and not is_taken) else WRONG), "; ".join(said)
    return (("marked" if asks else "right") if right else "asked" if asks else WRONG), "; ".join(said)


def main():
    ask = argparse.ArgumentParser(description="Counts what the reader finds in notes with mm and inches.")
    ask.add_argument("program")
    ask.add_argument("--seeds", type=int, default=2)
    ask.add_argument("--list", action="store_true", help="each sheet that is not as it should be")
    ask.add_argument("--strict", action="store_true")
    said = ask.parse_args()
    names = [(name, seed) for name in FORMS for seed in range(said.seeds)]
    with tempfile.TemporaryDirectory() as folder:
        paths = [write(folder, *one) for one in names]
        truths = [json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8")) for path in paths]
        found = [judged(*both) for both in zip(truths, read(said.program, paths))]
    count, state_of = collections.defaultdict(collections.Counter), dict(zip(names, (state for state, _ in found)))
    for (name, seed), truth, (state, why) in zip(names, truths, found):
        group = "one number, of the other unit" if "-single-" in name else "two numbers that do not agree" if "must_ask" in truth else ", ".join(
            [name.split("-mm-")[0].split("-inch-")[0], "one unit" if "-alone" in name else "(  )" if "-round" in name else "[  ]"])
        count[group][state] += 1
        alone = state_of[KIND.sub("", BOTH.sub("-alone", name)), seed] if "must_ask" not in truth else state
        if STATES.index(state) > STATES.index(alone):
            count[group][WORSE] += 1
        if said.list and state != ("asked" if "must_ask" in truth else "right"):
            print(f"{name} {seed}: {state}. {FORMS[name].about}\n    {why or 'nothing'}")
    print(f"| The note | Sheets | {' | '.join((*STATES, WORSE))} |\n|{'---|' * (len(STATES) + 3)}")
    count["all"] = sum(count.values(), collections.Counter())
    for group, states in count.items():
        print(f"| {group} | {sum(states[s] for s in STATES)} | {' | '.join(str(states[s]) for s in (*STATES, WORSE))} |")
    if said.strict and (count["all"][WRONG] or count["all"][WORSE]):
        sys.exit("some are wrong without a mark, or worse than in one unit: --list names them")


if __name__ == "__main__":
    main()
