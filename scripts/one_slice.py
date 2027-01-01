"""One pull request, one slice (#301, docs/decisions/301-slices.md): which slices does a change touch?

    python3 -I scripts/one_slice.py <old commit> <new commit>   the slices of a pull request; ends with 1 when it has two
    python3 -I scripts/one_slice.py                             the files of today that stand in no slice, or in two
    python3 -I scripts/one_slice.py --write                     puts the list in order, and takes the old one in

The list is slices/today.tsv: each file in a line of its own with its slice, sorted, so that two pull requests that add files
seldom meet (#393). `road` is the one road through all slices, which belongs to none. A test file `x_tests.rs` and a folder `x/`
go with `x.rs`. What stands in no line belongs to no slice. A file that the plan in #301 does not name was sorted by its first line.
slices/today.txt is the list before #393, a long line for many files. Where a pull request still brings it, it is read too.
A change of the seam types in `sheet/` may touch every slice: it is a pull request of its own.
A line that only names a module (`mod x;`) does not count. No workflow runs this yet. Original code."""
import pathlib, re, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
FOLDERS = ("reader/src", "reader/src/scan", "reader/src/sizes", "plugin/src/build", "plugin/importer/src")
MOD = re.compile(r"[+-]\s*(#\[cfg\(test\)\]|(pub(\(crate\))? )?mod \w+;)?\s*")
LIST, OLD_LIST, TOP = "slices/today.tsv", "slices/today.txt", "file\tslice"
LATER = re.compile(r"slices/0?(\d+b?)-[a-z]+/")
ORDER = ("1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "10b", "11", "12", "road", "seam")


def read(text):
    """(the slice of each file, the files that stand there in two slices). A line: `file slice`, or of before `slice folder: names`"""
    slices, twice = {}, []
    for line in text.splitlines():
        if not line.strip() or line.startswith("#") or line == TOP:
            continue
        head, old, names = line.partition(":")
        words = head.split()
        if len(words) != 2 or words[0 if old else 1] not in ORDER:
            raise ValueError(f"{LIST}: not a file and its slice: {line[:80]}")
        which, paths = (words[0], [f"{words[1]}/{name}" for name in names.split()]) if old else (words[1], words[:1])
        for path in paths:
            if slices.setdefault(path, which) != which:
                twice.append(path)
    return slices, twice


def listed(folder):
    """What `read` says of the list in a folder, and of the old one where it is still there."""
    lists = [folder / name for name in (LIST, OLD_LIST) if (folder / name).is_file()]
    if not lists:
        raise ValueError(f"no {LIST}")
    return read("\n".join(file.read_text(encoding="utf-8") for file in lists))


def written(slices):
    return "".join(line + "\n" for line in [TOP, *(f"{path}\t{which}" for path, which in sorted(slices.items()))])


def slice_of(path, slices):
    """The slice of a file, `road`, `seam`, or None for a file of no slice."""
    if path.startswith("sheet/"):
        return "seam"
    later = LATER.match(path)
    if later:
        return later[1]
    if path in slices:
        return slices[path]
    folder, _, name = path.rpartition("/")
    if name.endswith("_tests.rs"):
        return slices.get(f"{folder}/{name[:-9]}.rs")
    # body/extent.rs goes with body.rs
    return slices.get(f"{folder}.rs")


def touched(files, slices, only_mods=()):
    """The files of a change by their slice. Not those of no slice, and not a list of modules that only got a line."""
    found = {}
    for path in files:
        which = slice_of(path, slices)
        if which and path not in only_mods:
            found.setdefault(which, []).append(path)
    return found


def verdict(found):
    """(is it one slice, one sentence)"""
    names = sorted(found, key=lambda name: ORDER.index(name) if name in ORDER else len(ORDER))
    if "seam" in found:
        return True, "a change of the seam types, which may touch every slice: " + ", ".join(names)
    if len(names) > 1:
        parts = "; ".join(f"{name}: {', '.join(found[name][:3])}{' and more' if found[name][3:] else ''}" for name in names)
        return False, f"{len(names)} slices in one pull request, make one for each. {parts}"
    return True, f"one slice: {names[0]}" if names else "no file of a slice"


def git(*args):
    return subprocess.run(["git", *args], cwd=ROOT, check=True, capture_output=True).stdout.decode()


def is_only_mods(diff):
    """Does a diff without context change nothing but lines that name a module?"""
    lines = [l for l in diff.splitlines() if l[:1] in "+-" and not l.startswith(("+++", "---"))]
    return bool(lines) and all(MOD.fullmatch(l) for l in lines)


def of_change(old, new):
    for commit in (old, new):
        if not re.fullmatch(r"[0-9a-f]{40}", commit):
            raise ValueError(f"no commit to compare with: {commit!r}")
    files = git("diff", "--name-only", "--no-renames", "-z", f"{old}...{new}", "--").split("\0")[:-1]
    lists = [f for f in files if f.endswith(("/mod.rs", "/lib.rs"))]
    only_mods = [f for f in lists if is_only_mods(git("diff", "-U0", "--no-renames", f"{old}...{new}", "--", f))]
    return verdict(touched(files, listed(ROOT)[0], only_mods))


def of_today():
    """(is each file of today in one slice, what is not)"""
    slices, twice = listed(ROOT)
    gone = [path for path in slices if not (ROOT / path).is_file()]
    here = [str(f.relative_to(ROOT)) for folder in FOLDERS for f in sorted((ROOT / folder).glob("*.rs"))]
    none = [path for path in here if not path.endswith(("/tests.rs", "_tests.rs")) and slice_of(path, slices) is None]
    said = [f"in two slices: {p}" for p in twice] + [f"gone, so take it off the list: {p}" for p in gone] + [f"this line is missing: {p} <slice>" for p in none]
    return not said, "\n".join(said) or f"{len(slices)} files, each in one slice"


def write():
    """Puts the list in order, without the files that are gone; then as of_today. Which of two slices is right, a person says."""
    slices, twice = listed(ROOT)
    if twice:
        raise ValueError("in two slices, take one of the lines out: " + ", ".join(twice))
    gone = [path for path in slices if not (ROOT / path).is_file()]
    (ROOT / LIST).write_text(written({path: which for path, which in slices.items() if path not in gone}), encoding="utf-8")
    (ROOT / OLD_LIST).unlink(missing_ok=True)
    fine, why = of_today()
    return fine, "\n".join([*(f"gone, taken off the list: {path}" for path in gone), why])


if __name__ == "__main__":
    try:
        fine, why = write() if sys.argv[1:] == ["--write"] else of_change(*sys.argv[1:]) if sys.argv[1:] else of_today()
    except (OSError, TypeError, ValueError, subprocess.CalledProcessError) as wrong:
        fine, why = False, f"not looked at: {wrong}"
    print(why)
    sys.exit(0 if fine else 1)
