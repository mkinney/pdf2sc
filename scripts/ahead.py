"""A slice does not use a later slice (#328, docs/decisions/301-slices.md): which files do it today, and is it more than the list says?

    python3 scripts/ahead.py            compares the code with slices/ahead.txt; ends with 1 when a use is new, or one went
    python3 scripts/ahead.py HEAD^1     the same, and each line that is new or larger than in that commit needs its reason
    python3 scripts/ahead.py --write    takes out of the list what went; it never adds a line and never raises a number
    python3 scripts/ahead.py --all      prints each use of a later slice, with its line

What a use is, and which are not seen: scripts/rust_uses.py. Which file is in which slice: slices/today.tsv, by one_slice.py.
A use of or by a file of the shared road is counted apart. Tests are free. Original code."""
import pathlib, re, subprocess, sys

import one_slice, rust_uses

LIST = "slices/ahead.txt"
LINE = re.compile(r"(\S+\.rs) (\S+\.rs) ([1-9]\d*)(?: +# *(\S.*))?")
HEAD = """\
# The uses of a later slice by an earlier one that are still there (#328). The list only gets shorter: the goal is that it is empty.
# A line: the file that uses, the file that it uses, how many items of it (functions, types, constants, methods).
# scripts/ahead.py compares it with the code in CI. When a use went: python3 scripts/ahead.py --write
# A new line or a larger number is written by hand, with its reason behind a #. Look for a way without it first.
"""
WAYS = """\
The usual ways out, best first:
  - hand the fact on: the earlier slice writes what it knows into its own type, and the later slice reads it there
  - move the function or the type to the slice that owns it, or to the earliest slice that needs it
  - only when neither goes: write the line into slices/ahead.txt by hand, `from to number  # the reason`"""


class Count:
    """`pairs`: {(from, to): {item: line}} of the uses of a later slice."""

    def __init__(self, folder):
        self.slices = one_slice.listed(folder)[0]
        self.gone = [path for path in self.slices if not (folder / path).is_file()]
        rust = rust_uses.Rust(folder)
        self.files, self.pairs = set(rust.files), {}
        self.between = self.of_road = self.by_road = self.unclear = 0
        folders = tuple(f"{folder}/" for folder in one_slice.FOLDERS)
        self.nowhere = [p for p in rust.files if p.startswith(folders) and not self.slice_of(p)]
        for path, module in rust.files.items():
            for (other, item), line in sorted(rust.uses_of(module).items()):
                a, b = self.slice_of(path), self.slice_of(other)
                if a is None or b is None or a == b or "seam" in (a, b):
                    continue
                self.by_road += a == "road"
                self.of_road += b == "road"
                self.between += "road" not in (a, b)
                if self.is_ahead(path, other):
                    self.pairs.setdefault((path, other), {})[item] = line
            for files in rust.unclear(module).values():
                self.unclear += any(self.is_ahead(path, other) for other in files)

    def slice_of(self, path):
        return one_slice.slice_of(path, self.slices)

    def is_ahead(self, path, other):
        a, b, order = self.slice_of(path), self.slice_of(other), one_slice.ORDER
        return None not in (a, b) and not {a, b} & {"road", "seam"} and order.index(b) > order.index(a)

    def told(self):
        uses = sum(map(len, self.pairs.values()))
        said = [f"{uses} uses of a later slice, in {len(self.pairs)} pairs of files; {self.between} uses between slices in all.",
                f"Counted apart: {self.of_road} uses of the shared road by a slice, {self.by_road} of a slice by the road.",
                f"Not counted: {self.unclear} calls of a method that several files have, one of them in a later slice."]
        if self.nowhere:
            said.append(f"Not counted, in no slice yet. These lines are missing in {one_slice.LIST}:")
            said += [f"    {path} <slice>" for path in sorted(self.nowhere)]
        return "\n".join(said)


def read(text):
    """{(from, to): (how many, the reason or None)}"""
    rows = {}
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        found = LINE.fullmatch(line.strip())
        if not found:
            raise ValueError(f"{LIST}:{number}: not `from to number` or `from to number  # reason`: {line}")
        if found.group(1, 2) in rows:
            raise ValueError(f"{LIST}:{number}: this pair stands there twice")
        rows[found.group(1, 2)] = (int(found[3]), found[4])
    return rows


def written(rows):
    lines = (f"{a} {b} {many}" + (f"  # {why}" if why else "") for (a, b), (many, why) in sorted(rows.items()))
    return HEAD + "".join(line + "\n" for line in lines)


def more(count, rows):
    """What the code has and the list does not."""
    said = []
    for (path, other), items in sorted(count.pairs.items()):
        listed = rows.get((path, other), (0,))[0]
        if len(items) <= listed:
            continue
        a, b = count.slice_of(path), count.slice_of(other)
        what = f"the list has {listed}, the code {len(items)}" if listed else "a new pair"
        said.append(f"{path} (slice {a}) uses {other} (slice {b}), a later one: {what}")
        said += [f"    {path}:{line}: {item}" for item, line in sorted(items.items(), key=lambda i: i[1])]
        old = [p for pair in rows for p in pair if p not in count.files and {path, other} & set(pair)]
        if old and not listed:
            said.append(f"    {old[0]} is gone. Renamed? Then write the new name into its lines here and in slices/today.tsv")
    return said


def fewer(count, rows):
    """What the list has and the code does not."""
    said = []
    for pair, (listed, _) in sorted(rows.items()):
        now = len(count.pairs.get(pair, ()))
        if now < listed:
            said.append(f"{pair[0]} uses {pair[1]}: the list has {listed}, the code {now}")
    return said


def lowered(count, rows):
    """The list without what went. No line is added and no number raised."""
    now = {pair: min(many, len(count.pairs.get(pair, ()))) for pair, (many, _) in rows.items()}
    return {pair: (now[pair], why) for pair, (_, why) in rows.items() if now[pair]}


def without_reason(rows, old):
    """The lines that are new or larger than in the old list, and that say no new reason."""
    said = []
    for pair, (many, why) in sorted(rows.items()):
        before, old_why = old.get(pair, (0, None))
        if many > before and (why is None or why == old_why):
            said.append(f"{' '.join(pair)} {many}: it was {before}. Write behind it why, `# the reason`")
    return said


def old_list(folder, commit):
    """The list in another commit; None when that has none yet."""
    def git(*args):
        return subprocess.run(["git", *args], cwd=folder, check=True, capture_output=True).stdout.decode()

    commit = git("rev-parse", "--verify", "--end-of-options", f"{commit}^{{commit}}").strip()
    return read(git("show", f"{commit}:{LIST}")) if git("ls-tree", "--name-only", commit, "--", LIST) else None


def check(folder, commit=None, write=False):
    """(is it fine, what to say)"""
    count, file = Count(folder), folder / LIST
    rows = read(file.read_text(encoding="utf-8"))
    if write:
        rows = lowered(count, rows)
        file.write_text(written(rows), encoding="utf-8")
    old = old_list(folder, commit) if commit else None
    parts = [
        ("A slice uses a later slice, and that is new:", more(count, rows), WAYS),
        ("Good, uses of a later slice went. Bring the list up to date:", fewer(count, rows), "    python3 scripts/ahead.py --write"),
        ("A line of slices/ahead.txt is new or larger, and does not say why:", without_reason(rows, old or rows), WAYS),
        ("Files that slices/today.tsv names and that are gone. Renamed or taken out? Say so there:", count.gone, ""),
    ]
    said = ["\n".join([title, *("  " + line for line in lines), *([end] if end else [])]) for title, lines, end in parts if lines]
    return not said, "\n\n".join([*said, count.told()])


def main(args):
    if args == ["--all"]:
        count = Count(one_slice.ROOT)
        for (path, other), items in sorted(count.pairs.items()):
            for item, line in sorted(items.items(), key=lambda i: i[1]):
                print(f"{count.slice_of(path)} > {count.slice_of(other)}  {path}:{line}  {other}  {item}")
        print(count.told())
        return True
    if len(args) > 1 or args and args[0].startswith("-") and args != ["--write"]:
        raise ValueError("one commit, --write, --all or nothing")
    write = args == ["--write"]
    fine, said = check(one_slice.ROOT, None if write else (args or [None])[0], write)
    print(said)
    return fine


if __name__ == "__main__":
    try:
        ok = main(sys.argv[1:])
    except (OSError, ValueError, subprocess.CalledProcessError) as wrong:
        print(f"not looked at: {wrong}")
        ok = False
    sys.exit(0 if ok else 1)
