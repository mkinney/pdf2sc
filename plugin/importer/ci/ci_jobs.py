"""All tests of the importer in SolidCraft, in parts that run side by side, and how long each of them takes (#328).
python3 ci_jobs.py <part> <package folder> <empty folder>     runs a part: 1, 2, 3 with each pull request, day-1, day-2 once a day
python3 ci_jobs.py --list                                     what each part runs

.github/workflows/open.yml runs each part as a job of its own. A new test gets a line in the part that is the shortest: the table of
the times at the end of each job says which. A part that takes longer than AIM is no fault, but the run shows a warning, long before
the job comes to its limit. All tests of a part run, also after one that is red. Original code."""

import os
import pathlib
import shlex
import subprocess
import sys
import time

ROOT = pathlib.Path(__file__).resolve().parents[3]
AIM = 10 * 60  # seconds; the same test takes up to twice as long on a slow runner as on a fast one

# What it is, and the command. {package}: the folder of the plugin; {scratch}: an empty folder for this test alone.
HERE, BARS = "python3 plugin/importer/ci", "python3 -I tests/bars/run.py {package} {scratch}"
PARTS = {
    "1": (
        ("SolidCraft opens drawings with it, and says why it does not open others", "solidcraft-cli plugin test {package} --require-cases"),
        ("The part of each drawing has the volume and the sizes that are known, or there is none and a reason", f"{HERE}/test_import.py {{package}} {{scratch}}"),
        ("Home drawings, the simplest parts that a person at home draws, give their part (#301)", f"{HERE}/test_plain.py {{package}} {{scratch}}"),
        ("Sheets without a thickness give sketches that follow their sizes (#359)", f"{HERE}/test_outlines.py {{package}} {{scratch}}"),
        ("The family of home drawings, 208 sheets of 13 simple parts, against the list of what gives no part yet (#301)", f"{HERE}/test_family.py {{package}} {{scratch}}"),
        ("Untidy made-up sheets, each part once and each style once, against the list of what is not right yet (#266)", f"{HERE}/test_styles.py {{package}} {{scratch}} --small"),
        ("Whole parts, each with one thing that a drawing standard allows, against the list of what is not right yet (#301)", "python3 -I tests/charts/whole/run.py {package}"),
        ("Sheets that were made to get a wrong part, 24 of 138, against the list of those that do (#301)", "python3 tests/hunt/run.py {package} {scratch} --small"),
        ("Bars with one side that is hardly aslant, also in pieces (#78)", f"{BARS} --slants"),
    ),
    "2": (
        ("Sheets on which not each shape is a view of the part (#301)", f"{HERE}/test_causes.py {{package}} {{scratch}}"),
        ("Blocks that look like a flat plate from above (#382)", f"{HERE}/test_plates.py {{package}} {{scratch}}"),
        ("Parts whose places have different heights (#362)", f"{HERE}/test_levels.py {{package}} {{scratch}}"),
        ("Small slanted sides (#78)", f"{BARS} --small"),
        ("Small slanted sides, with the choice to stop (#78)", f"{BARS} --small --stop"),
        ("Blocks with a hidden floor in strokes (#78)", f"{BARS} --floors 40"),
    ),
    "3": (
        ("Tapped holes from the side (#371)", f"{HERE}/test_tapped.py {{package}} {{scratch}}"),
        ("Their notes in other words (#372)", f"{HERE}/test_worded.py {{package}} {{scratch}}"),
        ("Notes that settle the depth (#371)", f"{HERE}/test_settled.py {{package}} {{scratch}}"),
        ("Bent lines from a zero edge whose slant begins at the part (#533)", f"{HERE}/test_slant_first.py {{package}} {{scratch}}"),
        ("Sheets with far more lines than the part has (#367)", f"{HERE}/test_crowded.py {{package}} {{scratch}}"),
        ("One kind of line drawn, simplified or left out (#373 to #375)", f"{HERE}/test_laid.py {{package}} {{scratch}}"),
    ),
    # Once a day (made-up-sheets.yml): more than a pull request has time for. {day}: the days since 1970, for looks that no day had before.
    "day-1": (
        ("Each part in each style, against the list of what is not right yet (#266)", f"{HERE}/test_styles.py {{package}} {{scratch}}"),
        ("The same in five new looks, where no part may be wrong without a mark", f"{HERE}/test_styles.py {{package}} {{scratch}} --more {{day*5}} 5"),
    ),
    "day-2": (
        ("Are the sheets what they say, in 20 looks each?", "env SEEDS=20 python3 tests/sheets/test_make.py"),
        ("500 parts by chance whose places have different heights, three of five with one slanted edge, other ones each day (#362)",
         f"{HERE}/test_levels.py {{package}} {{scratch}} --only luck --luck 50 --first {{day*50}}"),
        ("All sheets that were made to get a wrong part, against the list of those that do (#301)", "python3 tests/hunt/run.py {package} {scratch}"),
        ("All 704 thin bars with small slanted sides (#78)", BARS),
        ("The same with the choice to stop (#78)", f"{BARS} --stop"),
        ("200 blocks with a hidden floor in strokes (#78)", f"{BARS} --floors 100"),
    ),
}


def command(words, package, scratch, day):
    """The words of a command, each {name} in it filled in."""
    names = {"{package}": str(package), "{scratch}": str(scratch), "{day*5}": str(day * 5), "{day*50}": str(day * 50)}
    return [names.get(word, word) for word in shlex.split(words)]


def table(part, took):
    """The times as Markdown, the longest first, and the sum."""
    rows = [f"| {seconds:.0f} | {'ok' if code == 0 else 'RED'} | {what} |" for what, seconds, code in sorted(took, key=lambda t: -t[1])]
    whole = sum(seconds for _, seconds, _ in took)
    return "\n".join([f"### Part {part}: {whole / 60:.1f} minutes, the aim is at most {AIM / 60:.0f}", "", "| Seconds | | Test |", "|---|---|---|", *rows]), whole


def main(part, package, scratch):
    package, scratch, day, took = pathlib.Path(package).resolve(), pathlib.Path(scratch).resolve(), int(time.time() // 86400), []
    for i, (what, words) in enumerate(PARTS[part], 1):
        own = scratch / f"{part}-{i}"
        own.mkdir(parents=True)
        asked, start = command(words, package, own, day), time.monotonic()
        print(f"::group::{what}\n{shlex.join(asked)}", flush=True)
        code = subprocess.run(asked, cwd=ROOT).returncode
        took.append((what, time.monotonic() - start, code))
        print(f"::endgroup::\n{'ok' if code == 0 else 'RED'}, {took[-1][1]:.0f} s: {what}", flush=True)
        if code:
            print(f"::error::Red, its lines are in the group above: {shlex.join(asked)}", flush=True)
    said, whole = table(part, took)
    print(f"\n{said}", flush=True)
    if summary := os.environ.get("GITHUB_STEP_SUMMARY"):
        with open(summary, "a", encoding="utf-8") as out:
            out.write(f"{said}\n\n")
    if whole > AIM and not part.startswith("day-"):
        print(f"::warning::Part {part} takes {whole / 60:.1f} minutes, more than {AIM / 60:.0f}: move a test to a shorter part of plugin/importer/ci/ci_jobs.py, or add a part")
    sys.exit(any(code for *_, code in took))


if __name__ == "__main__":
    if sys.argv[1:] == ["--list"]:
        for name, tests in PARTS.items():
            print(f"{name}:", *(f"  {what}: {words}" for what, words in tests), sep="\n")
    elif len(sys.argv) == 4 and sys.argv[1] in PARTS:
        main(*sys.argv[1:])
    else:
        sys.exit(__doc__)
