"""Counts what run.py wrote down against what DraftForge says of each sheet (#115), and prints the tables of docs/draftforge.md.
Usage: python3 -I tools/draftforge/count.py <folder of sample.py> [--list]
--list names each sheet that became a part, and each number that is lost, made up or invented without a mark. Original code, no packages."""

import collections
import json
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from judge import BUILT, MARK, READ, differs, reading  # noqa: E402

WAYS = {"pdf": "PDF", "picture": "picture", "dirty": "dirty picture"}
# The first reason of the report in one word. What is not here keeps its sentence, so that a new reason is seen.
REASONS = {
    "where one size belongs": "leader", "a small shape is a view": "specks", "views do not line up": "views", "one round corner was not found": "corner",
    "where its size is marked": "diameter", "one circle was not found": "circle", "drill of one thread": "drill", "which holes have one thread": "thread",
    "one size was not found": "size", "one diameter was not found": "size", "more or fewer rounds": "count", "stands at no view": "length",
    "make another shape": "differs", "made another shape": "differs", "shown only from the side": "hidden", "more or fewer edges": "chamfer",
    "first or third angle": "projection", "slanted length": "slanted", "slanted dashed": "slanted", "a word beside a hole": "countersink",
    "all equal rounds": "equal", "which rounds one size": "equal", "drawn as straight lines": "straight", "which hole one depth": "depth",
    "depth of one hole": "depth", "how deep the hole": "depth", "at which angles": "angles", "signs for mm and for inches": "unit",
    "outer edge of one view": "outline", "outline of one view": "outline", "no outline was found": "outline", "too close to tell": "close",
    "not drawn as a whole circle": "gap", "two sizes": "twice", "view or the frame": "frame", "a photo": "photo", "too many pixels": "pixels",
}


def word_of(sentence):
    return next((word for part, word in REASONS.items() if part in sentence), sentence)


def built(meta, part):
    """(the verdict, the reason in one word or what is not as it should be). A part is marked when one of its sizes says "check this"
    or its name begins with CHECK, as the importer promises (AGENTS.md)."""
    if "refused" in part or "broke" in part:
        return "refused", word_of(part.get("refused") or part["broke"])
    if not part["bodies"]:
        return "sketch", word_of(next((r["title"] for r in part["rows"] if r["title"].startswith("No part: ")), part["summary"]))
    off = differs(meta, part)
    marked = part["name"].startswith("CHECK") or any(comment.startswith(MARK) for _, _, comment in part["sizes"])
    return ("wrong" if off else "right") + (", marked" if marked else ""), off


def table(head, rows):
    return "\n".join([f"| {' | '.join(head)} |", "|---" + "|---:" * (len(head) - 1) + "|", *(f"| {' | '.join(map(str, r))} |" for r in rows)])


def sums(groups, count, columns):
    return [[name, sum(count[name][c] for c in columns), *(count[name][c] for c in columns)] for name in groups]


def loaded(folder):
    """Each opened file: (name, way, family, projection, what its annotations say, reading, part)"""
    read, parts = (json.loads((folder / f"{n}.json").read_text(encoding="utf-8")) for n in ("read", "parts"))
    for s in json.loads((folder / "sample.json").read_text(encoding="utf-8")):
        meta = json.loads((folder / "sheets" / f"{s['id']}.meta.json").read_text(encoding="utf-8"))
        for way in ("picture",) if s["dirty"] else ("pdf", "picture"):
            key = f"{s['id']}/{way}"
            yield s["id"], "dirty" if s["dirty"] else way, s["family"], meta["drawing"]["projection"], meta, read[key], parts[key]


def main(folder, *options):
    sizes, parts, reasons, more, cells = (collections.defaultdict(collections.Counter) for _ in range(5))
    listed = []
    for name, way, family, angle, meta, read, part in loaded(pathlib.Path(folder).resolve()):
        groups = [WAYS[way], f"{WAYS[way]}, {angle} angle"] + [f"{family}, {WAYS[way]}"] * (way != "dirty")
        verdicts, invented = reading(meta, read)
        state, why = built(meta, part)
        for group in groups:
            sizes[group].update(v["now"] for v in verdicts)
            sizes[group].update("invented, marked" if i["marked"] else "invented" for i in invented)
            parts[group][state] += 1
        if state in ("sketch", "refused"):
            reasons[way][why] += 1
        for v in verdicts:
            for what in ("lost", "made up"):
                for *_, marked in v[what]:
                    more[way][f"number {what}, {'marked' if marked else 'without a mark'}"] += 1
            if v["not told"]:
                more[way][f"callout with a number whose kind the sheet does not tell, {v['now'].split(',')[0]}"] += 1
            if v["now"] == "not found":
                more[way]["not found, named as text that is not used" if v["named"] else "not found, not named at all"] += 1
            if v["now"] == "wrong" or not all(found[-1] for found in v["lost"] + v["made up"]):
                listed.append(f"{name}, {way}: {v}")
        listed += [f"{name}, {way}: invented {i['text']}" for i in invented if not i["marked"]]
        if state not in ("sketch", "refused"):
            listed.append(f"{name}, {way}: {state} {why}")
        unused = collections.Counter(text for text, _ in read.get("left", []))
        for a in meta["annotations"]:
            if a.get("role") == "table_cell" and a["value"]:
                cells[way]["kept as text" if unused[a["text"]] else "lost"] += 1
                unused[a["text"]] -= 1
    top = [g for way in WAYS.values() for g in (way, f"{way}, first angle", f"{way}, third angle")]
    families = sorted({g.split(",")[0] for g in parts if g not in top})
    invented = ("invented, marked", "invented")
    print("## Sizes\n\n" + table(["Opened as", "Sizes", *READ, *invented], [r + [sizes[r[0]][c] for c in invented] for r in sums(top, sizes, READ)]))
    print("\n## Parts\n\n" + table(["Opened as", "Sheets", *BUILT], sums(top, parts, BUILT)))
    rows = []
    for family in families:
        row = [family]
        for way in ("PDF", "picture"):
            mine, its = sizes[f"{family}, {way}"], parts[f"{family}, {way}"]
            good = mine["right"] + mine["right, marked"]
            row += [f"{good} of {sum(mine[c] for c in READ)}", its["right"] + its["right, marked"], its["wrong"] + its["wrong, marked"], its["sketch"], its["refused"]]
        rows.append(row)
    print("\n## Families\n\n" + table(["Family", *(f"{way}: {c}" for way in ("PDF", "picture") for c in ("sizes right", "right part", "other part", "sketch", "refused"))], rows))
    words = sorted({w for c in reasons.values() for w in c}, key=lambda w: -sum(c[w] for c in reasons.values()))
    print("\n## Why there is no part\n\n" + table(["First reason", *WAYS.values()], [[w, *(reasons[way][w] for way in WAYS)] for w in words]))
    for title, count in (("Numbers that are lost or made up, and sizes that were not found", more), ("Numbers in tables of holes", cells)):
        print(f"\n## {title}\n\n" + "\n".join(f"- {WAYS[way]}: {dict(c)}" for way, c in count.items()))
    if "--list" in options:
        print("\n## List\n\n" + "\n".join(listed))


if __name__ == "__main__":
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    main(*sys.argv[1:])
