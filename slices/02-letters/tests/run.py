"""Asks the reader of this slice about the packs that the other tools here made, and hands the answers to their judges (#309).

    cargo build --release -p pdf2sc-letters --examples                  builds the example `ask`
    python3 -I slices/02-letters/tests/run.py doors  [--way net] [--numbers DIR] [--signs DIR]
    python3 -I slices/02-letters/tests/run.py sheets [--damaged 1] [--worn grain]

`doors`: the single signs of tests/signs, packed by doors.py into target/letters/doors. `sheets`: the made-up sheets, packed by
sheets.py into target/letters/sheets; `--damaged n`: those that damage.py damaged with the seed n; `--worn kind`: the pictures of
the styles `scan` and `screenshot`, worn by the example `wear` (grain, light, faint, broken, thick, blueprint, fax, jpeg, dpi100,
dpi300, dpi600), judged by the same truth. `--way` and `--numbers` go
to `ask`: one witness alone, or the numbers of another teaching. The answers stand beside the packs, with the way in their name.
Original code, no packages.
"""

import argparse
import pathlib
import shutil
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
ASK = ROOT / "target/release/examples/ask"
WEAR = ROOT / "target/release/examples/wear"


def asked(pack, way, numbers):
    """The file with the answers to one pack."""
    out = pack.with_suffix(f".{way}.jsonl")
    more = ["--numbers", numbers] if numbers else []
    with open(out, "w", encoding="utf-8") as file:
        done = subprocess.run([ASK, pack, "--way", way, *more], stdout=file, stderr=subprocess.PIPE, text=True)
    if done.returncode:
        sys.exit(f"{pack.name}: {done.stderr.strip()}")
    return out


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("what", choices=("doors", "sheets"))
    ask.add_argument("--way", default="both", choices=("both", "net", "map", "zones"))
    ask.add_argument("--numbers")
    ask.add_argument("--signs", default=str(ROOT / "tests/signs"))
    ask.add_argument("--damaged")
    ask.add_argument("--worn")
    ask.add_argument("--only", help="doors or styles, with commas between them")
    given, more = ask.parse_known_args()
    if not ASK.exists():
        sys.exit("build the example first: cargo build --release -p pdf2sc-letters --examples")
    folder = ROOT / "target/letters" / given.what
    if given.damaged:
        folder = folder / f"damaged-{given.damaged}"
    if given.worn:
        worn = folder / f"worn-{given.worn}"
        worn.mkdir(exist_ok=True)
        for style in ("scan", "screenshot"):
            done = subprocess.run([WEAR, folder / f"{style}.pack", worn / f"{style}.pack", given.worn], stderr=subprocess.PIPE, text=True)
            if done.returncode:
                sys.exit(f"{style}: {done.stderr.strip()}")
        shutil.copy(folder / "truth.json", worn / "truth.json")
        folder = worn
    only = given.only.split(",") if given.only else None
    packs = sorted(p for p in folder.glob("*.pack") if only is None or p.stem in only)
    if not packs:
        sys.exit(f"no packs in {folder.relative_to(ROOT)}: make them first")
    answers = [asked(p, given.way, given.numbers) for p in packs]
    python = [sys.executable, "-I"]
    if given.what == "doors":
        pairs = [f"{p.stem}={a}" for p, a in zip(packs, answers)]
        call = [*python, HERE / "doors.py", "score", folder, *pairs, "--signs", given.signs, *more]
    else:
        call = [*python, HERE / "score.py", folder / "truth.json", *answers, *(["--damaged"] if given.damaged else []), *more]
    sys.exit(subprocess.run(call).returncode)


if __name__ == "__main__":
    main()
