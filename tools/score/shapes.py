"""The small cases for holes and key slots (#660) by their shape, in one table, with what the program says where it builds no part. The judge is
that of cases.py. A case belongs to a shape by its name: `shape-keyway-mm`; `near-...` is a drawing that looks like another shape, or whose
words and lines name two. Original code, no packages.

    python3 -I tools/score/shapes.py
"""

import collections
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import cases  # noqa: E402

# In the order of #660, and what each is called there.
SHAPES = {
    "hole": "Plain hole with unequal limits", "counterbore": "Counterbore", "countersink": "Countersink", "spotface": "Spotface",
    "cut": "Holes cut in a section", "centres": "Centre lines longer than the part", "keyway": "Keyway in a bore",
    "keyslot": "Key slot in a shaft, open at its end", "roundslot": "Key slot with round ends", "woodruff": "Woodruff key slot",
    "near": "Looks like another shape"}


def shape_of(name):
    """The shape of a case, or None when it tries none."""
    first, _, rest = name.partition("-")
    if first == "near":
        return "near"
    return next((s for s in SHAPES if first == "shape" and rest.startswith(s + "-")), None)


def reason(said):
    """Why it asks, in the words of the program, without the place."""
    why = next((s for s in said if s.startswith("asked ")), "")
    return why.removeprefix("asked ").split(": ")[0]


def table(rows):
    count, says = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    for _, name, state, said in rows:
        if shape := shape_of(name):
            count[shape][state] += 1
            says[shape].update(filter(None, [reason(said)]))
    out = ["| shape | cases | right | right, marked | asked | wrong, marked | WRONG without a mark | its questions |", "|---" * 8 + "|"]
    for shape, called in [*SHAPES.items(), ("all", "**All**")]:
        its = count[shape] if shape != "all" else sum(count.values(), collections.Counter())
        if its:
            numbers = " | ".join(f"**{its[s]}**" if s == cases.STATES[4] and its[s] else str(its[s]) for s in cases.STATES)
            out.append(f"| {called} | {sum(its.values())} | {numbers} | {'; '.join(w for w, _ in says[shape].most_common())} |")
    return out


def main():
    print(*table(cases.run([c for c in cases.found() if shape_of(c[1])])), sep="\n")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
