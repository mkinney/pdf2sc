#!/usr/bin/env python3
"""Do the tests notice a fault (#328)? Faults of cargo-mutants 27.1.0, a fixed number in each slice, each tried alone.

python3 tools/measure/mutants.py choose <out.json> [--each 24] [--seed 328]
    asks `cargo mutants --list --json` in both workspaces and takes, by chance with a fixed seed, so many faults in the files
    of each slice (slices/today.tsv): not in tests, at most two in one function and four in one file.
python3 tools/measure/mutants.py run <chosen.json> <results.jsonl> <work folder> [--workers 4] [--first 12]
    each worker has a copy of the tree (git archive of HEAD) in the work folder. For each fault: change the one place and
    run the tests that can see it, the quick ones first, as `cargo test` of the CI has them: for a file of the reader its
    own tests, those of the reader for the page and those of the importer; for a file of plugin/src the workspace of the
    plugin and the importer; for a file of the importer its own. Stop at the first red. A fault is noticed (a test is
    red), unnoticed (all green), no fault (it does not build) or too slow (a step of more than 15 minutes, which counts
    as noticed: CI has a limit). While the file PAUSE is in the work folder, no new fault is begun. A run that was
    stopped goes on where it was.
python3 tools/measure/mutants.py table <chosen.json> <results.jsonl> [--first 12]
    the count by slice, and the unnoticed ones. `--first N`: of each slice only the first N of the list, which is in an
    order of chance, so they are a smaller draw of the same kind.

Original code. cargo-mutants only names the faults; it does not run them here, because a fault in plugin/src has to be shown
to the tests of both workspaces."""

import argparse
import collections
import concurrent.futures
import json
import os
import pathlib
import queue
import random
import re
import subprocess
import sys
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.path.insert(0, str(HERE))
from cover_report import ORDER, slice_of, slices, tests  # noqa: E402

TOOLCHAIN = "+1.99.1"
LIMIT = 15 * 60
# The crates that we use (those that read and paint a PDF above all) are built with some optimization: the same tests then
# take a third of the time (docs/measured-2026-12.md, C). Our own crates are built as the Cargo.toml says.
# Without debug information a build folder takes a few GB instead of tens of them.
QUICK = ["--config", 'profile.test.package."*".opt-level=1', "--config", "profile.test.debug=0"]
NO_RULE = {"fmt", "new", "default", "from", "eq", "clone"}


def listed(folder):
    done = subprocess.run(["cargo", "mutants", "--list", "--json"], cwd=ROOT / folder, capture_output=True, text=True, check=True)
    prefix = f"{folder}/" if folder != "." else ""
    for m in json.loads(done.stdout):
        m["file"] = prefix + m["file"]
        yield m


def choose(out, each, seed):
    of, (only, _) = slices(), tests()
    by_slice = collections.defaultdict(list)
    for m in [*listed("."), *listed("plugin")]:
        path, function = m["file"], (m.get("function") or {}).get("function_name", "")
        test = path in only or any(path.startswith(o) for o in only if o.endswith("/")) or "/tests/" in path or path.endswith("_tests.rs")
        where = slice_of(path, of)
        if not test and where != "outside" and function not in NO_RULE:
            by_slice[where].append(m)
    luck, chosen = random.Random(seed), []
    for where in ORDER:
        all_of = sorted(by_slice.get(where, []), key=lambda m: (m["file"], m["span"]["start"]["line"], m["span"]["start"]["column"], m["name"]))
        luck.shuffle(all_of)
        per_function, per_file, took = collections.Counter(), collections.Counter(), 0
        for m in all_of:
            key = (m["file"], (m.get("function") or {}).get("function_name"))
            if took == each or per_function[key] >= 2 or per_file[m["file"]] >= 4:
                continue
            per_function[key] += 1
            per_file[m["file"]] += 1
            took += 1
            chosen.append({"slice": where, "file": m["file"], "name": m["name"], "span": m["span"], "replacement": m["replacement"],
                           "function": key[1], "genre": m["genre"], "of": len(all_of)})
    pathlib.Path(out).write_text(json.dumps(chosen, indent=1), encoding="utf-8")
    print(f"{len(chosen)} faults chosen of {sum(len(v) for v in by_slice.values())}")


def changed(text, span, replacement):
    """The text with the place of the span replaced. Lines and columns count from 1, in letters; the end is not included."""
    lines = text.split("\n")
    at = lambda p: sum(len(l) + 1 for l in lines[:p["line"] - 1]) + p["column"] - 1
    return text[:at(span["start"])] + replacement + " /* fault */" + text[at(span["end"]):]


def cargo(folder, more, limit):
    """(how it ended: 'green', 'red', 'no build' or 'slow', the red test program, seconds)"""
    start = time.monotonic()
    env = dict(os.environ, CARGO_TERM_COLOR="never")
    try:
        built = subprocess.run(["cargo", TOOLCHAIN, "test", "--locked", "--no-run", *QUICK, *more], cwd=folder, env=env, capture_output=True, text=True, timeout=limit)
        if built.returncode:
            return "no build", None, time.monotonic() - start
        done = subprocess.run(["cargo", TOOLCHAIN, "test", "--locked", *QUICK, *more], cwd=folder, env=env, capture_output=True, text=True, timeout=limit)
    except subprocess.TimeoutExpired:
        return "slow", None, time.monotonic() - start
    red = re.findall(r"^test (\S+) \.\.\. FAILED", done.stdout, re.M)
    program = re.findall(r"error: test failed, to rerun pass `([^`]*)`", done.stderr)
    return ("red" if done.returncode else "green"), (program[:1] + red[:3] if done.returncode else None), time.monotonic() - start


def steps_for(tree, file):
    """The tests that can see a change of this file, the quick ones first: (name, folder, cargo arguments). The reader's tests
    cannot see a change of the plugin or of the importer, and the plugin's own tests cannot see one of the reader."""
    importer = ("importer", tree, ["--package", "pdf2sc-importer"])
    if file.startswith("plugin/importer/"):
        return [importer]
    if file.startswith("plugin/"):
        return [("plugin", tree / "plugin", ["--workspace"]), importer]
    return [("reader", tree, ["--package", "pdf2sc-reader", "--all-features"]), ("page", tree, ["--package", "pdf2sc-reader-page"]), importer]


def judge(tree, fault):
    """Tries one fault in the tree of a worker and puts the file back."""
    path = tree / fault["file"]
    whole = path.read_text(encoding="utf-8")
    path.write_text(changed(whole, fault["span"], fault["replacement"]), encoding="utf-8")
    try:
        took = 0.0
        for by, folder, more in steps_for(tree, fault["file"]):
            state, red, seconds = cargo(folder, more, LIMIT)
            took += seconds
            if state != "green":
                return {"state": {"red": "noticed", "slow": "too slow", "no build": "no fault"}[state], "by": by, "red": red, "seconds": took}
        return {"state": "unnoticed", "seconds": took}
    finally:
        path.write_text(whole, encoding="utf-8")


def worker(n, work, todo, out):
    tree = work / f"tree-{n}"
    if not tree.exists():
        tree.mkdir(parents=True)
        packed = subprocess.Popen(["git", "archive", "HEAD"], cwd=ROOT, stdout=subprocess.PIPE)
        subprocess.run(["tar", "-x", "-C", str(tree)], stdin=packed.stdout, check=True)
    for folder, more in ((tree / "plugin", ["--workspace"]), (tree, ["--workspace", "--all-features"])):
        state, red, _ = cargo(folder, more, 3600)
        if state != "green":
            raise SystemExit(f"the tests are {state} without a fault: {red}")
    while True:
        while (work / "PAUSE").exists():
            time.sleep(5)
        try:
            fault = todo.get_nowait()
        except queue.Empty:
            return
        result = judge(tree, fault)
        with open(out, "a", encoding="utf-8") as f:
            f.write(json.dumps({"name": fault["name"], "file": fault["file"], **result}) + "\n")


def results(path):
    rows = {}
    if pathlib.Path(path).exists():
        for line in pathlib.Path(path).read_text(encoding="utf-8").splitlines():
            row = json.loads(line)
            rows[(row["file"], row["name"])] = row
    return rows


def first_of(chosen, first):
    """The faults of the list, of each slice only the first so many; in turns, so that each slice gets its share early."""
    place, out = collections.Counter(), []
    for fault in json.loads(pathlib.Path(chosen).read_text(encoding="utf-8")):
        place[fault["slice"]] += 1
        if place[fault["slice"]] <= first:
            out.append((place[fault["slice"]], len(out), fault))
    return [fault for _, _, fault in sorted(out, key=lambda x: x[:2])]


def run(chosen, out, work, workers, first):
    done, todo = results(out), queue.Queue()
    for fault in first_of(chosen, first):
        if (fault["file"], fault["name"]) not in done:
            todo.put(fault)
    work.mkdir(parents=True, exist_ok=True)
    with concurrent.futures.ThreadPoolExecutor(workers) as pool:
        for f in [pool.submit(worker, n, work, todo, out) for n in range(workers)]:
            f.result()


def table(chosen, out, first):
    done = results(out)
    count, unnoticed = collections.defaultdict(collections.Counter), []
    for fault in first_of(chosen, first):
        row = done.get((fault["file"], fault["name"]))
        state = row["state"] if row else "not tried"
        count[fault["slice"]][state] += 1
        count["all"][state] += 1
        if state == "unnoticed":
            unnoticed.append(fault)
    print("| slice | faults | noticed | too slow | unnoticed | no fault (does not build) | noticed, of those that build |")
    print("|---|---|---|---|---|---|---|")
    for where in [*ORDER, "all"]:
        c = count.get(where)
        if c:
            real = c["noticed"] + c["too slow"] + c["unnoticed"]
            share = f"{100 * (c['noticed'] + c['too slow']) / real:.0f} %" if real else "-"
            print(f"| {where} | {sum(c.values())} | {c['noticed']} | {c['too slow']} | {c['unnoticed']} | {c['no fault']} | {share} |")
    print()
    for fault in unnoticed:
        print(f"- {fault['slice']}: `{fault['name']}`")


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("what", choices=["choose", "run", "table"])
    ask.add_argument("paths", nargs="+")
    ask.add_argument("--each", type=int, default=24)
    ask.add_argument("--seed", type=int, default=328)
    ask.add_argument("--workers", type=int, default=4)
    ask.add_argument("--first", type=int, default=10 ** 6, help="run, table: of each slice only the first so many of the list")
    said = ask.parse_args()
    if said.what == "choose":
        choose(said.paths[0], said.each, said.seed)
    elif said.what == "run":
        run(said.paths[0], said.paths[1], pathlib.Path(said.paths[2]).resolve(), said.workers, said.first)
    else:
        table(said.paths[0], said.paths[1], said.first)


if __name__ == "__main__":
    main()
