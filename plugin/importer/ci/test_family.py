"""The family of home drawings (#301) through the importer: simple parts as people at home draw them, tests/plain/make.py.
python3 test_family.py <package folder> <empty folder> [solidcraft-cli] [--write <file>] [--only <part>] [--known]

Each sheet gives the right part, the right one with "check this", a question (no part, and the reason), a wrong part with a mark,
or a WRONG PART WITHOUT A MARK. The last one always fails, and so does the right part without a mark from a sheet that leaves
something out: it was guessed in silence. What gives no part today, or a wrong one with a mark, stands in tests/plain/known.json.
The test fails when a sheet does worse than that list says, and also when it does better, so that the list stays true.
--write: the state of each sheet as JSON, for a count before and after a change. --known: writes known.json new, from what came out;
a WRONG PART WITHOUT A MARK is never written, and the test stays red for it. Original code."""

import argparse
import collections
import concurrent.futures
import json
import os
import pathlib
import queue
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE)]
from test_plain import one, ready  # noqa: E402  (first: it takes make.py of tests/sheets)
from test_styles import show  # noqa: E402
from told import told  # noqa: E402



def maker():
    """make.py of tests/plain. The makers of tests/sheets have files of the same names, and keep theirs."""
    theirs = {name: sys.modules.pop(name, None) for name in ("make", "draw", "parts", "more_parts")}
    sys.path.insert(0, str(ROOT / "tests/plain"))
    import make

    sys.path.pop(0)
    sys.modules.update({name: module for name, module in theirs.items() if module})
    return make


family = maker()

WORKERS = int(os.environ.get("WORKERS", "3"))
KNOWN = ROOT / "tests/plain/known.json"
SILENT = "WRONG WITHOUT A MARK"
DIFFERS = "Built although the drawing differs"  # guesses.rs, by the check of slice 11: "Stop and tell me" gives no part then
STATES = ("right", "marked", "asked", "wrong, marked", SILENT)  # from good to bad


def judged(host, path):
    """(its state, what the report says first)"""
    truth = json.loads(path.with_suffix(".truth.json").read_text(encoding="utf-8"))
    now, why = one(host, path, truth)
    if now == "wrong":
        return SILENT, why
    if now in ("right", "marked") and "thickness" in truth["leaves_out"]:
        # No text and no view says how thick it is: a part that has the right thickness has it by chance.
        return ("wrong, marked" if now == "marked" else SILENT), f"Nothing says how thick it is. {why}"
    if now == "right" and truth["leaves_out"]:
        return SILENT, f"The right part, but the sheet leaves out {', '.join(truth['leaves_out'])}, and nothing says what was taken. {why}"
    return now, why


def run(package, scratch, cli, jobs):
    """{the name of a sheet: (its state, what the report says)}"""
    hosts = queue.SimpleQueue()
    for i in range(WORKERS):
        hosts.put(ready(cli, package, scratch / f"host-{i}"))

    def tried(job):
        path, host = family.write(scratch / "sheets", *job), hosts.get()
        try:
            return judged(host, path)
        finally:
            hosts.put(host)

    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        return {family.name_of(*job): what for job, what in zip(jobs, pool.map(tried, jobs))}


def against(known, found, whole):
    """What does not agree with the list, a sentence for each."""
    out = [f"{name}: in the list, and no sheet of this test" for name in known if whole and name not in found]
    for name, (now, why) in found.items():
        listed = known.get(name, {}).get("is")
        if now == SILENT:
            out.append(f"{name}: {SILENT}. {why}")
        elif now in ("right", "marked") and DIFFERS in why:
            out.append(f"{name}: the part is right, and the report says that the drawing differs. {why}")
        elif listed not in (None, "asked", "wrong, marked"):
            out.append(f"{name}: \"{listed}\" can not be a known failure")
        elif listed is None and now not in ("right", "marked"):
            out.append(f"{name}: worse than the list says: {now}. {why}")
        elif listed is not None and now != listed:
            better = STATES.index(now) < STATES.index(listed)
            out.append(f"{name}: {'better' if better else 'worse'} than the list says: {now}, not {listed}. {why}"
                       + (" Take or change its row in tests/plain/known.json, in this pull request." if better else ""))
    return out


def write_known(found):
    """One row for each sheet that gives no part, or a wrong one with a mark: its state, and what the report says first."""
    rows = {name: {"is": now, "says": why.split(" | ")[0].split(" To check: ")[0]} for name, (now, why) in found.items() if now in ("asked", "wrong, marked")}
    lines = [f"  {json.dumps(name)}: {json.dumps(row, ensure_ascii=False)}" for name, row in rows.items()]
    KNOWN.write_text("{\n" + ",\n".join(lines) + "\n}\n", encoding="utf-8")


def table(found):
    """Part by state, as Markdown, and the counts in one line."""
    parts = collections.defaultdict(collections.Counter)
    for name, (now, _) in found.items():
        parts[name.rsplit("-", 1)[0]][now] += 1
    rows = [f"| Part | {' | '.join(STATES)} |", "|---" * (len(STATES) + 1) + "|"]
    rows += [f"| {part} | " + " | ".join(str(count[s]) for s in STATES) + " |" for part, count in parts.items()]
    total = collections.Counter(now for now, _ in found.values())
    rows.append("| **all** | " + " | ".join(f"**{total[s]}**" for s in STATES) + " |")
    return "\n".join(rows), ", ".join(f"{total[s]} {s}" for s in STATES) + f", of {len(found)} sheets"


def main():
    ask = argparse.ArgumentParser(description="Opens the family of home drawings with the importer and judges each part.")
    ask.add_argument("package")
    ask.add_argument("scratch")
    ask.add_argument("cli", nargs="?", default="solidcraft-cli")
    ask.add_argument("--write", help="a file for the state of each sheet")
    ask.add_argument("--only", help="the sheets of this part only")
    ask.add_argument("--known", action="store_true", help="write tests/plain/known.json new; all sheets")
    said = ask.parse_args()
    start, known = time.monotonic(), json.loads(KNOWN.read_text(encoding="utf-8")) if KNOWN.exists() else {}
    jobs = [(part, seed) for part, seed in family.names() if said.only in (None, part)]
    found = run(said.package, pathlib.Path(said.scratch).resolve(), said.cli, jobs)
    for name, (now, why) in found.items():
        print(f"{name}: {now}. {why}", flush=True)
    if said.write:
        pathlib.Path(said.write).write_text(json.dumps({n: list(w) for n, w in found.items()}, indent=1, ensure_ascii=False) + "\n", encoding="utf-8")
    if said.known and not said.only:
        write_known(found)
        known = json.loads(KNOWN.read_text(encoding="utf-8"))
    rows, count = table(found)
    show(f"### Home drawings: the family\n\n{rows}\n\n{count}, in {time.monotonic() - start:.0f} s")
    wrong = [] if said.write else against(known, found, whole=not said.only)
    red = [(name, now) for name, (now, _) in found.items() if any(line.startswith(f"{name}: ") for line in wrong)]
    told(len(found), [(name, f"python3 -I tests/plain/make.py target/sheets {' '.join(name.rsplit('-', 1))}", now == SILENT) for name, now in red])
    if wrong:
        show("**Not as it should be:**\n\n" + "\n".join(f"- {line}" for line in wrong))
        sys.exit("To make a sheet again: python3 -I tests/plain/make.py <folder> <part> <seed>")


if __name__ == "__main__":
    main()
