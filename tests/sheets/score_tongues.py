"""What does the reader make of a note in another language (#495)? It reads the sheets of tongues.py, and what it says at the hole is
compared with what a person reads there, and with what it says of the same note in English.

python3 -I tests/sheets/score_tongues.py <example program "sizes" of reader/> [--seeds 2] [--list] [--strict]

right, marked, asked, left out, WRONG, NO MARK: as in score_dual.py. Of a note that is not sure, `asked` is what is wanted, and an answer
without any question is WRONG, NO MARK. Worse than in English: the same note on the same sheet does better there. `--strict` ends with an
error when a sheet is one of the last two. The judge shares no code with what it judges. Original code, no packages.
"""

import argparse
import collections
import json
import pathlib
import sys
import tempfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from score_dual import NUMBER, STATES, WRONG, judged, read  # noqa: E402
from tongues import FORMS, LANGUAGES, write  # noqa: E402

WORSE = "worse than in English"


def state_of(truth, got):
    """(the state, what was read at the hole)"""
    if "must_ask" not in truth:
        # Which of two notes the reader names first is its own affair.
        depth = lambda one: float((NUMBER.findall(one["text"]) or [0])[0])
        note = truth["note"] | {"single": None, "depths": sorted(truth["note"]["depths"])}
        return judged(truth | {"note": note}, got | {"notes": sorted(got.get("notes", []), key=depth)})
    rounds = [one for one in got.get("sizes", []) if one["kind"] != "length" or not one["points"]]
    asks = any(not one["sure"] for one in rounds) or any(one["doubts"] for one in got.get("notes", []))
    said = "; ".join(f"{one['text']} {'sure' if one['sure'] else [d[0] for d in one['doubts']]} {' '.join(one['words'])}" for one in rounds)
    return ("left out" if not rounds else "asked" if asks else WRONG), said


def main():
    ask = argparse.ArgumentParser(description="Counts what the reader finds in notes of other languages.")
    ask.add_argument("program")
    ask.add_argument("--seeds", type=int, default=2)
    ask.add_argument("--list", action="store_true", help="each sheet that is not as it should be")
    ask.add_argument("--strict", action="store_true")
    said = ask.parse_args()
    names = [(name, seed) for name in FORMS for seed in range(said.seeds)]
    with tempfile.TemporaryDirectory() as folder:
        paths = [write(folder, *one) for one in names]
        truths = [json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8")) for path in paths]
        found = [state_of(*both) for both in zip(truths, read(said.program, paths))]
    count, states = collections.defaultdict(collections.Counter), dict(zip(names, (state for state, _ in found)))
    for (name, seed), truth, (state, why) in zip(names, truths, found):
        what, tongue = name.rsplit("-", 1)
        group = f"{LANGUAGES[tongue]}, {'not sure' if 'must_ask' in truth else 'sure'}"
        count[group][state] += 1
        count[group][WORSE] += STATES.index(state) > STATES.index(states[f"{what}-en", seed])
        if said.list and state != ("asked" if "must_ask" in truth else "right"):
            print(f"{name} {seed}: {state}. {FORMS[name].about}\n    {why or 'nothing'}")
    print(f"| The note | Sheets | {' | '.join((*STATES, WORSE))} |\n|{'---|' * (len(STATES) + 3)}")
    for group, own in count.items():
        print(f"| {group} | {sum(own[s] for s in STATES)} | {' | '.join(str(own[s]) for s in (*STATES, WORSE))} |")
    if said.strict and any(own[WRONG] or own[WORSE] for own in count.values()):
        sys.exit("some are wrong without a mark, or worse than in English: --list names them")


if __name__ == "__main__":
    main()
