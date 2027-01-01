#!/usr/bin/env python3
"""Lines and branches that ran, by slice and by file, from the .lcov files of cover.sh (#328).
python3 tools/measure/cover_report.py [--json out.json] [--unreached out.md] <name>=<file.lcov> ...

The slices are those of slices/today.tsv; a file in none of its lines is "outside". Tests are left out: a file that is
`#[cfg(test)] mod x;` in its parent, and what follows `#[cfg(test)]` and `mod tests {` in a file. The list of what no
stage reached is made from the last .lcov, in lines: whole functions (those whose name stands nowhere else in the code, and
those that only unreached code calls) and pieces of functions that ran. A piece is called a guard when its first line
gives up (return, continue, break, None, Err), else a rule: that is a first sorting by a machine, not a judgement.
Original code."""

import argparse
import collections
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import one_slice  # noqa: E402
CODE = ("reader/src/", "reader/page/src/", "plugin/src/", "plugin/importer/src/", "plugin/page/src/", "plugin/save/src/")
ORDER = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "10b", "11", "12", "road", "outside"]
GIVES_UP = re.compile(r"^\s*(return\b|continue\b|break\b|None\b|Err\(|_ => (None|return|continue|\{\}|\(\)|false|Err)|\}\s*else\s*\{\s*$)")


def slices():
    """{file: slice}"""
    return one_slice.listed(ROOT)[0]


def slice_of(path, of):
    """`x_tests.rs` and a folder `x/` go with `x.rs`."""
    if path in of:
        return of[path]
    p = pathlib.PurePosixPath(path)
    for parent in [p.parent, *p.parent.parents]:
        if f"{parent}.rs" in of:
            return of[f"{parent}.rs"]
    return "outside"


def tests():
    """Files that only the tests have, and for the others the line where their own tests begin."""
    only, begins = set(), {}
    for top in CODE:
        for f in (ROOT / top).rglob("*.rs"):
            text = f.read_text(encoding="utf-8")
            for name in re.findall(r"#\[cfg\(test\)\]\s*(?:pub(?:\([a-z]+\))? )?mod (\w+);", text):
                home = f.parent if f.name in ("lib.rs", "mod.rs", "main.rs") else f.with_suffix("")
                only.add(str((home / f"{name}.rs").relative_to(ROOT)))
                only.add(str((home / name).relative_to(ROOT)) + "/")
            inside = re.search(r"#\[cfg\(test\)\]\s*mod \w+ \{", text)
            if inside:
                begins[str(f.relative_to(ROOT))] = text[:inside.start()].count("\n") + 1
    return only, begins


def read(lcov, only, begins):
    """{file: {"lines": {n: count}, "branches": {(n, block, branch): count}, "functions": {n: count}}}"""
    files, here, named = {}, None, {}
    for line in pathlib.Path(lcov).read_text(encoding="utf-8").splitlines():
        kind, _, rest = line.partition(":")
        if kind == "SF":
            path = rest.removeprefix(str(ROOT) + "/")
            keep = path.startswith(CODE) and path not in only and not any(path.startswith(o) for o in only if o.endswith("/"))
            here = files.setdefault(path, {"lines": {}, "branches": {}, "functions": {}}) if keep else None
            last, named = begins.get(path, 10 ** 9), {}
        elif here is None:
            continue
        elif kind == "FN":
            n, name = rest.split(",", 1)
            named[name] = int(n.split(",")[0])
        elif kind == "FNDA":
            count, name = rest.split(",", 1)
            n = named.get(name)
            if n and n < last:
                here["functions"][n] = max(here["functions"].get(n, 0), int(count))
        elif kind == "DA":
            n, count = rest.split(",")[:2]
            if int(n) < last:
                here["lines"][int(n)] = max(here["lines"].get(int(n), 0), int(count))
        elif kind == "BRDA":
            n, block, branch, count = rest.split(",")
            if int(n) < last:
                key = (int(n), block, branch)
                here["branches"][key] = max(here["branches"].get(key, 0), 0 if count == "-" else int(count))
    return files


def share(hit, of):
    return f"{100 * hit / of:.1f}" if of else "-"


def counts(one):
    lines, branches = one["lines"].values(), one["branches"].values()
    return [sum(1 for c in lines if c), len(lines), sum(1 for c in branches if c), len(branches)]


FN = re.compile(r"^\s*(?:pub(?:\([a-z]+\))? )?(?:const )?(?:async )?fn (\w+)")


def functions(text, last):
    """[(name, first line, lines)] of a file, up to the line where its tests begin."""
    out, lines = [], text.split("\n")
    for i, line in enumerate(lines[:last]):
        m = FN.match(line)
        if not m:
            continue
        depth, opened = 0, False
        for j in range(i, len(lines)):
            code = re.sub(r'"(?:[^"\\]|\\.)*"|\'(?:[^\'\\]|\\.)\'|//.*', "", lines[j])
            depth += code.count("{") - code.count("}")
            opened = opened or "{" in code
            if (opened and depth <= 0) or (not opened and code.rstrip().endswith(";")):
                out.append((m[1], i + 1, j - i + 1))
                break
    return out


def calls(name, code):
    """How often the name of a function stands in the code outside of tests, its own `fn` line left out."""
    return sum(len(re.findall(rf"(?<!fn )\b{re.escape(name)}\b", text)) for text in code.values())


def unreached(files, of, begins):
    """[(slice, file, first line, lines, kind, the text of the first line)]. The kinds: 'function, never called' (its name stands
    nowhere else in the code), 'function' (called only from code that did not run), 'guard' and 'rule' (pieces)."""
    out = []
    code = {p: "\n".join((ROOT / p).read_text(encoding="utf-8").split("\n")[:begins.get(p, 10 ** 9)]) for p in files}
    for path, one in sorted(files.items()):
        source = code[path].split("\n")
        spans = functions(code[path], len(source))
        inside = {}
        for name, first, n in spans:
            for line in range(first, first + n):
                inside.setdefault(line, (name, first))  # the outer function wins
        by_fn = collections.defaultdict(list)
        for line in sorted(one["lines"]):
            by_fn[inside.get(line)].append(line)
        for fn, lines in by_fn.items():
            missed = [n for n in lines if not one["lines"][n]]
            if fn and len(missed) == len(lines):
                kind = "function" if calls(fn[0], code) else "function, never called"
                out.append((slice_of(path, of), path, fn[1], len(lines), kind, source[fn[1] - 1].strip()))
                continue
            run = []
            for n in [*missed, 10 ** 9]:
                if run and n - run[-1] > 3:
                    text = source[run[0] - 1].strip()
                    out.append((slice_of(path, of), path, run[0], len(run), "guard" if GIVES_UP.search(text) else "rule", text))
                    run = []
                run.append(n)
    return out


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("--json")
    ask.add_argument("--unreached", help="a file for the list of what the stage --of did not reach")
    ask.add_argument("--of", help="the stage of the list; the last one when not given")
    ask.add_argument("--new", help="a file for what the last stage reached and the stage --of did not")
    ask.add_argument("--least", type=int, default=1, help="pieces of fewer lines are counted but not listed")
    ask.add_argument("stages", nargs="+")
    said = ask.parse_args()
    of, (only, begins) = slices(), tests()
    stages = [(s.split("=")[0], read(s.split("=")[1], only, begins)) for s in said.stages]
    by_slice = {name: collections.defaultdict(lambda: [0, 0, 0, 0]) for name, _ in stages}
    for name, files in stages:
        for path, one in files.items():
            for where in (slice_of(path, of), "all"):
                by_slice[name][where] = [a + b for a, b in zip(by_slice[name][where], counts(one))]
    first = stages[0][0]
    print("| slice | files | lines | " + " | ".join(f"{n}: lines % | branches %" for n, _ in stages) + " |")
    print("|---|---|---|" + "---|---|" * len(stages))
    for where in [*ORDER, "all"]:
        if where not in by_slice[first]:
            continue
        n = sum(1 for p in stages[0][1] if where == "all" or slice_of(p, of) == where)
        cells = [f"{share(*by_slice[name][where][:2])} | {share(*by_slice[name][where][2:])}" for name, _ in stages]
        print(f"| {where} | {n} | {by_slice[first][where][1]} | " + " | ".join(cells) + " |")
    if said.json:
        rows = {p: {"slice": slice_of(p, of), **{name: counts(files.get(p, {"lines": {}, "branches": {}})) for name, files in stages}}
                for p in stages[0][1]}
        pathlib.Path(said.json).write_text(json.dumps(rows, indent=1), encoding="utf-8")
    listed = dict(stages).get(said.of, stages[-1][1])
    for to, files, title in ((said.unreached, listed, None), (said.new, listed, stages[-1][0])):
        if not to:
            continue
        if title:  # what only the last stage reached: taken out of its counts, the rest of the stage --of is "reached"
            last = stages[-1][1]
            files = {p: {**one, "lines": {n: (1 if not c and not last.get(p, one)["lines"].get(n) else c) for n, c in one["lines"].items()}}
                     for p, one in files.items()}
            files = {p: {**one, "lines": {n: (0 if not listed[p]["lines"][n] and c == 0 else 1) for n, c in one["lines"].items()}} for p, one in files.items()}
        rows = unreached(files, of, begins)
        kinds = collections.Counter()
        for where, _, _, lines, kind, _ in rows:
            kinds[(where, kind)] += lines
        kinds_of = ("function, never called", "function", "guard", "rule")
        text = ["| slice | functions that nobody calls | functions that only unreached code calls | pieces that give up (guards) | other pieces (rules) |",
                "|---|---|---|---|---|"]
        text += [f"| {w} | " + " | ".join(str(kinds[(w, k)]) for k in kinds_of) + " |" for w in ORDER]
        text += ["", "| slice | file:line | lines | kind | first line |", "|---|---|---|---|---|"]
        rows.sort(key=lambda r: (ORDER.index(r[0]), -r[3]))
        text += [f"| {w} | {p}:{n} | {lines} | {kind} | `{t[:90].replace('|', '¦')}` |" for w, p, n, lines, kind, t in rows if lines >= said.least and w != "outside"]
        pathlib.Path(to).write_text("\n".join(text) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
