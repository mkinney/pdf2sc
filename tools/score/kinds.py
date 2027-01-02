"""The small cases by the kind of line that they try (#658), in two tables: is the kind seen, and is the line used as that kind? The judge is that of
cases.py. A case belongs to a kind by its name: `kind-hidden-level`, `pair-hidden-stitch` (two kinds side by side), `use-hidden-...` in a
view and `built-hidden-...` in a part. Original code, no packages.

    python3 -I tools/score/kinds.py
"""

import collections
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
import cases  # noqa: E402

# In the order of #658, and what each is called there. `sizes`: the three lines of a size in one case.
KINDS = {
    "visible": "Visible line", "hidden": "Hidden line", "centre": "Centre line", "symmetry": "Line of symmetry", "freehand": "Freehand break",
    "long-break": "Long break", "dimension": "Dimension line", "extension": "Extension line", "leader": "Leader", "sizes": "All lines of a size",
    "section": "Section lines", "cutting": "Cutting plane", "phantom": "Phantom line", "stitch": "Stitch line", "chain": "Chain line",
    "pair": "Two kinds side by side"}
SEEN, USED = ("kind", "pair"), ("use", "built")


def kind_of(name):
    """(question, kind) of a case, or None when it tries no kind of line."""
    first, _, rest = name.partition("-")
    if first == "pair":
        return SEEN, "pair"
    asks = next((q for q in (SEEN, USED) if first in q), None)
    kind = next((k for k in KINDS if rest == k or rest.startswith(k + "-")), None)
    return (asks, kind) if asks and kind else None


def words(text, said):
    """What the program says where it was asked for a kind and does not give the right one."""
    want = [line[2:] for line in text.splitlines() if line.startswith("= ")]
    return [s.split()[3] for s in said if s.startswith("kind ") and len(s.split()) == 4 and not any(cases.same(w, s) for w in want)]


def table(question, rows, texts):
    count, says = collections.defaultdict(collections.Counter), collections.defaultdict(collections.Counter)
    for folder, name, state, said in rows:
        if (found := kind_of(name)) and found[0] == question:
            count[found[1]][state] += 1
            says[found[1]].update(words(texts[folder, name], said))
    last = " | says instead |" if question == SEEN else " |"
    out = ["| kind | cases | right | right, marked | asked | wrong, marked | WRONG without a mark" + last, "|---" * (7 + (question == SEEN)) + "|"]
    for kind, called in [*KINDS.items(), ("all", "**All**")]:
        its = count[kind] if kind != "all" else sum(count.values(), collections.Counter())
        if its:
            numbers = " | ".join(f"**{its[s]}**" if s == cases.STATES[4] and its[s] else str(its[s]) for s in cases.STATES)
            instead = f" | {', '.join(w for w, _ in says[kind].most_common())} |" if question == SEEN else " |"
            out.append(f"| {called} | {sum(its.values())} | {numbers}{instead}")
    return out


def main():
    found = [c for c in cases.found() if kind_of(c[1])]
    texts = {(folder, name): text for folder, name, text in found}
    rows = cases.run(found)
    print("Which kind of line is it?\n", *table(SEEN, rows, texts), "\nIs it used as that kind?\n", *table(USED, rows, texts), sep="\n")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
