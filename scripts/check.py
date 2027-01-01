#!/usr/bin/env python3
"""Repository rules that a machine can hold (AGENTS.md): each drawing has a row in tests/README.md, also one
written as Base64, files stay under 400 lines (tables of data in .tsv do not count), no private paths. An SVG in tests/ is a drawing too: a program writes
it, with its font as Base64, so it needs a row and may be long. A file with a zero byte is numbers and has no lines.
Original code."""
import pathlib, re, subprocess, sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
DRAWINGS = {".pdf", ".png", ".jpg", ".jpeg", ".webp", ".tif", ".tiff", ".sc", ".step", ".stl", ".dxf"}


def problems(files, rows, read):
    out = []
    for name in files:
        path = pathlib.PurePosixPath(name)
        if path.suffix.lower() in (".ttf", ".otf"):  # a font: no lines, and its licence stands beside it
            if str(path.with_suffix(".OFL.txt")) not in files:
                out.append(f"{name}: a font without its licence beside it")
            continue
        drawn = path.parts[0] == "tests" and path.suffix.lower() == ".svg"
        if drawn or path.suffix.lower() in DRAWINGS:
            if path.parts[0] == "tests" and name.removeprefix("tests/") not in rows:
                out.append(f"{name}: no row in tests/README.md")
            if not drawn:
                continue
        text = read(name)
        table = path.suffix.lower() == ".tsv"  # rows of data: one table stays one file
        if not drawn and not table and path.name not in ("LICENSE", "Cargo.lock", "package-lock.json") and "\0" not in text and text.count("\n") > 400:
            out.append(f"{name}: more than 400 lines")
        if not name.startswith("scripts/") and re.search(r"/Users/|/home/[a-z]", text):
            out.append(f"{name}: a private path")
        if not drawn and re.search(r"[A-Za-z0-9+/]{200}", text) and f"../{name}" not in rows:
            out.append(f"{name}: a picture in Base64, and no row in tests/README.md")
    return out


def main():
    files = subprocess.run(["git", "ls-files"], cwd=ROOT, capture_output=True, text=True, check=True).stdout.split("\n")
    rows = (ROOT / "tests/README.md").read_text(encoding="utf-8")
    found = problems([f for f in files if f], rows, lambda f: (ROOT / f).read_text(encoding="utf-8", errors="replace"))
    print("\n".join(found) or "repository rules: ok")
    return 1 if found else 0


if __name__ == "__main__":
    sys.exit(main())
