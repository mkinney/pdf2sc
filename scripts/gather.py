"""One file for each change, and one for each known sheet, gathered into the list that a program reads (#301,
docs/decisions/301-slices.md). Two pull requests that each add a file do not meet; two that each add a row to one list do.

    python3 -I scripts/gather.py changes <folder>          the rows for the changelog, in the order of the names of the files
    python3 -I scripts/gather.py known <folder>            the list of known sheets as one JSON, as tests/sheets/known.json is
    python3 -I scripts/gather.py split <known.json> <folder>   one file for each sheet: the way from the list of today

A change is `<folder>/<name>.md` with one or more rows that begin with "- ". A known sheet `block/tidy` is
`<folder>/block/tidy.json`; a `*`, as in `*/lines` for each part in that style, is the name `all`: `<folder>/all/lines.json`.
plugin/ci/release.py gathers plugin/changes/ with it (#600). Nothing reads `known` yet. Original code."""
import json, pathlib, re, sys

NAME = r"[a-z0-9][a-z0-9-]*"
ALL = "all"  # the name of `*` in a file or folder, which no file system should have to name


class Wrong(ValueError):
    pass


def changes(folder):
    """The rows of all changes, one after the other."""
    rows = []
    for file in sorted(pathlib.Path(folder).glob("*.md")):
        if not re.fullmatch(NAME, file.stem):
            raise Wrong(f"{file.name}: small letters, digits and - only, so that the order is the same everywhere")
        text = file.read_text(encoding="utf-8")
        mine = [line for line in text.splitlines() if line.strip()]
        if not mine or not all(line.startswith("- ") and line[2:].strip() for line in mine):
            raise Wrong(f"{file.name}: each row begins with '- ' and says something")
        rows += mine
    return "\n".join(rows) + "\n" if rows else ""


def known(folder):
    """{"part/style": {"is": ..., "why": ...}}, in the order of the names."""
    folder, out = pathlib.Path(folder), {}
    for file in sorted(folder.glob("*/*.json")):
        name = f"{file.parent.name}/{file.stem}"
        if not re.fullmatch(f"{NAME}/{NAME}", name):
            raise Wrong(f"{name}: small letters, digits and - only")
        name = "/".join("*" if piece == ALL else piece for piece in name.split("/"))
        try:
            one = json.loads(file.read_text(encoding="utf-8"))
        except ValueError as why:
            raise Wrong(f"{name}: no JSON, {why}") from None
        if not isinstance(one, dict) or not one.get("is") or not one.get("why"):
            raise Wrong(f"{name}: it needs what the sheet is today and why")
        out[name] = one
    return out


def split(old, folder):
    """Writes each sheet of a list into its own file. How many."""
    sheets, folder = json.loads(pathlib.Path(old).read_text(encoding="utf-8")), pathlib.Path(folder)
    for name, one in sheets.items():
        pieces = name.split("/")
        if ALL in pieces or len(pieces) != 2:
            raise Wrong(f"{name}: a part and a style, and none with the name {ALL}")
        part, style = (ALL if piece == "*" else piece for piece in pieces)
        if not re.fullmatch(f"{NAME}/{NAME}", f"{part}/{style}"):
            raise Wrong(f"{name}: small letters, digits and - only")
        file = folder / part / f"{style}.json"
        file.parent.mkdir(parents=True, exist_ok=True)
        file.write_text(json.dumps(one, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    return len(sheets)


def main(what="", *args):
    if what == "changes" and len(args) == 1:
        return changes(*args)
    if what == "known" and len(args) == 1:
        return json.dumps(known(*args), ensure_ascii=False, indent=1) + "\n"
    if what == "split" and len(args) == 2:
        return f"{split(*args)} sheets, each in its file\n"
    raise Wrong(__doc__.split("\n\n")[1])


if __name__ == "__main__":
    try:
        sys.stdout.write(main(*sys.argv[1:]))
    except (OSError, Wrong) as why:
        sys.exit(str(why))
