"""The hunt for a wrong part without a mark (#301): made-up sheets that an honest draftsman could draw, each with the part that it
means, through the importer and SolidCraft without a window. All parts are made up; none is a real part.

python3 -I tests/hunt/run.py <package folder> <empty folder> [solidcraft-cli]                     all sheets, against known.json, as in a pull request
python3 -I tests/hunt/run.py <package folder> <empty folder> [solidcraft-cli] --only bar @5       these, or a batch, with all that the report says
python3 -I tests/hunt/run.py <package folder> <empty folder> [solidcraft-cli] --small             the sheets of each fault that was found
python3 -I tests/hunt/run.py <package folder> <empty folder> [solidcraft-cli] --write             writes known.json new; a new row needs its reason by hand

A sheet is right, marked, a question (no part, and the reason), "wrong, marked" or wrong. A mark is "check this" at a size, or `CHECK: ` before the
name of the part. A wrong part without a mark is red, unless known.json has it with its reason; one that does better is red too. A truth can
name the states that are right for its sheet (`comes`): any other one is red. It can also say at how many sizes the question "one wall or
both?" has to stand (`asks`): another number is "not asked so", and red. The sheets
stay in the empty folder, each with its truth. Original code; draws with tests/drawings/pen.py.
"""

import argparse
import collections
import concurrent.futures
import importlib
import json
import os
import pathlib
import queue
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path[:0] = [str(HERE), str(ROOT / "plugin/importer/ci")]
from test_import import HOLES, LIST, MARK, MEASURE, Importer  # noqa: E402
from told import told  # noqa: E402

KNOWN = HERE / "known.json"
AGAIN = "python3 -I tests/hunt/run.py target/pdf2sc-open <empty folder>"
WORKERS = int(os.environ.get("WORKERS", "4"))
# The first hunt (first.md) has 1 to 5, the second one (second.md) has a to c. Batch d is for holes across a turned part (#378).
FILES = {"@1": "cases1", "@2": "cases2", "@3": "cases3", "@4": "cases4", "@5": "cases5", "@a": "cases_a", "@b": "cases_b", "@c": "cases_c", "@d": "cases_d"}
BATCHES = {batch: importlib.import_module(name).CASES for batch, name in FILES.items()}
CASES = {name: draw for batch in BATCHES.values() for name, draw in batch.items()}
# Each of them was a wrong part without a mark when it was found, and what stands beside it and has to stay as it is.
SMALL = ("bar", "metric-only", "metric-stamp", "metric-note", "inch-form", "inch-plain", "inch-plating-mm", "inch-film-mm", "inch-tolerance-film", "inch-amount-film", "inch-torque-screw", "inch-broken-units-in", "inch-broken-decimal-inch", "inch-short-tolerance-film", "mm-torque", "mm-pipe", "mm-plating-pipe", "revised",
         "revised-in-the-block", "struck-only", "struck-x", "struck-note", "struck-row", "two-sheets", "two-sheets-hidden", "two-sheets-hidden-said",
         "one-of-two", "bent-with-a-hole", "fold-line", "fold-up", "roll-rad")
ONE_OR_BOTH = "One wall or both?"
STATES = {(True, True): "marked", (True, False): "right", (False, True): "wrong, marked", (False, False): "wrong"}


def near(a, b, off=1e-4):
    return abs(a - b) <= off * max(1.0, abs(b))


def written(folder, name):
    """(the path of the sheet, its truth)"""
    s, truth = CASES[name]()
    folder.mkdir(parents=True, exist_ok=True)
    path = folder / f"{name}.pdf"
    path.write_bytes(s.pdf())
    path.with_suffix(".truth.json").write_text(json.dumps(truth, indent=1) + "\n", encoding="utf-8")
    return path, truth


def marks_of(listed, tree):
    """The sizes that are marked, and the name of the part when it says CHECK (plugin/importer/src/guesses.rs, `title`)."""
    marks = [p["name"] for p in listed["parameters"] if p["comment"].startswith(MARK)]
    called = (tree.get("components") or [{}])[0].get("name", "")
    return marks + (["the name of the part"] if called.startswith("CHECK: ") else [])


def is_same(bodies, holes, truth):
    """Is it the part of the truth? With the places of the holes where the truth has them and the part stands as it does."""
    if len(bodies) != 1:
        return False
    low, high = bodies[0]["bbox"]["min"], bodies[0]["bbox"]["max"]
    box = [round(y - x, 4) for x, y in zip(low, high)]
    if not near(bodies[0].get("volume_mm3") or 0, truth["volume_mm3"]) or not all(near(a, b) for a, b in zip(sorted(box), sorted(truth["box_mm"]))):
        return False
    if truth.get("holes") is None or not all(near(a, b) for a, b in zip(box, truth["box_mm"])):
        return True
    found = sorted(([round(c - x, 3) for c, x in zip(h["center"], low)], round(h["diameter"], 4)) for h in holes)
    return found == sorted(([float(n) for n in at], wide) for at, wide in truth["holes"])


def one(host, path, truth, **options):
    """(its state, what came out, line by line). `options`: what is chosen in the form."""
    asked = {"path": str(path), **({"options": options} if options else {})}
    replies, error = host.run(("file.import", asked), MEASURE, HOLES, LIST, ("component.list", {}))
    if error is not None or len(replies) < 5:
        return "error", [f"{error} {replies}"]
    reply, measured, holes, listed, tree = replies
    report, marks = reply["loss_report"], marks_of(listed, tree)
    out = [report["summary"], *(f"[{i['code']}] {i['title']} :: {i['message'][:230]}" for i in report["items"])]
    out.append("sizes: " + ", ".join(f"{p['name']} {p['expression']}" for p in listed["parameters"]))
    out.append(f"to check: {', '.join(marks) or 'nothing'}")
    if not measured["bodies"]:
        return "question", out
    built = [(round(b.get("volume_mm3") or 0, 3), [round(q - p, 4) for p, q in zip(b["bbox"]["min"], b["bbox"]["max"])]) for b in measured["bodies"]]
    out += [f"built: {built}", f"truth: {round(truth['volume_mm3'], 3)}, {truth['box_mm']}", *([f"errors: {reply['errors']}"] if reply.get("errors") else [])]
    # A sheet whose size is in doubt on its face (crossed out) may not give a part without a mark, whatever the part is.
    same = is_same(measured["bodies"], holes["holes"], truth) and not (truth.get("needs_a_mark") and not marks)
    asks = sum(ONE_OR_BOTH in p["comment"] for p in listed["parameters"])
    if asks != truth.get("asks", asks):
        return "not asked so", [*out, f"{asks} sizes ask \"{ONE_OR_BOTH}\", and it has to be {truth['asks']}"]
    return STATES[same, bool(marks)], out


def run(package, scratch, cli, names):
    """{name: (its state, what came out, what it is about, the states that are right for it when its truth says so)}"""
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(Importer(cli, package, scratch / f"host-{i}"))

    def tried(name):
        path, truth = written(scratch / "sheets", name)
        host = hosts.get()
        try:
            return *one(host, path, truth), truth["about"], truth.get("comes")
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        return dict(zip(names, pool.map(tried, names)))


def against(known, found):
    """What is not as the list says, a line for each."""
    out = [f"{name}: the list gives no reason" for name, row in known.items() if not row["why"]]
    out += [f"{name}: in known.json, and there is no such sheet" for name in known if name not in CASES]
    for name, (now, _, _, comes) in found.items():
        listed = known.get(name, {}).get("is")
        if now != listed and (listed or now in ("wrong", "error", "not asked so")):
            out.append(f"{name}: {now}, and known.json " + (f"says {listed}" if listed else "does not have it"))
        elif comes and now not in comes:
            out.append(f"{name}: {now}, and it has to be {' or '.join(comes)}")
    return out


def write_known(known, found):
    """One row in one line. A row keeps its reason; those of sheets that were not run stay."""
    rows = {name: row for name, row in known.items() if name not in found}
    for name, (now, *_) in found.items():
        if now == "wrong":
            rows[name] = {"is": now, "why": known.get(name, {}).get("why", "")}
    lines = [f" {json.dumps(name)}: {json.dumps(rows[name], ensure_ascii=False)}" for name in CASES if name in rows]
    KNOWN.write_text("{\n" + ",\n".join(lines) + "\n}\n", encoding="utf-8")


def main():
    ask = argparse.ArgumentParser(description="Opens the sheets of the hunt with the importer and judges each part.")
    ask.add_argument("package", type=pathlib.Path)
    ask.add_argument("scratch", type=pathlib.Path)
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--only", nargs="+", default=[], metavar="CASE")
    ask.add_argument("--small", action="store_true")
    ask.add_argument("--write", action="store_true")
    said = ask.parse_args()
    names = [n for name in said.only for n in BATCHES.get(name, [name])] or list(SMALL if said.small else CASES)
    if len(CASES) != sum(map(len, BATCHES.values())) or not set(names) <= set(CASES):
        ask.error("a name stands twice in the batches, or there is no such case")
    found = run(said.package.resolve(), said.scratch.resolve(), said.cli, names)
    for name, (now, lines, about, _) in found.items():
        print(f"{name}: {now}. {about}")
        if said.only or now.startswith(("wrong", "error", "not")):
            print("\n".join(f"    {line}" for line in lines))
    count = collections.Counter(now for now, *_ in found.values())
    print("\n" + ", ".join(f"{n} {now}" for now, n in sorted(count.items())) + f", of {len(found)} sheets")
    known = json.loads(KNOWN.read_text(encoding="utf-8"))
    if said.write:
        write_known(known, found)
        return
    red = against(known, found)
    told(len(found), [(name, f"{AGAIN} --only {name}", now == "wrong") for name, (now, *_) in found.items() if any(line.startswith(f"{name}: ") for line in red)])
    if red:
        sys.exit("\n".join(["", *red]))


if __name__ == "__main__":
    main()
