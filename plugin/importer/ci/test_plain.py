"""Home drawings (#301) through the importer: the simplest parts that a person at home draws have to become a part.
python3 test_plain.py <package folder> <empty folder> [solidcraft-cli]

The sheets of tests/plain/seven are one plate, 1 x 1 x 1/4 inch with a hole of 6 mm, drawn in seven ways, and two more whose hole is
not in the middle. Each gives the right part: its volume, its box and its hole, as tests/sheets/judge.py compares them. None of them
says where the hole is, so the part has to say "check this", and the name of the design begins with "CHECK: ". A hole that is not
drawn in the middle is never put there: it is measured from the lines, whose scale is certain, and marked. Original code."""

import json
import pathlib
import sys

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(HERE), str(ROOT / "tests/sheets")]
from test_styles import ready  # noqa: E402  (first: it takes make.py of tests/sheets)
from judge import is_the_part  # noqa: E402
from test_import import HOLES, LIST, MARK, MEASURE  # noqa: E402
from told import told  # noqa: E402

SEVEN = ROOT / "tests/plain/seven"
CHECK = "CHECK: "  # plugin/src/sketches.rs


def one(host, path, truth):
    """(its state, what the report says first). "wrong": another part, or the right one by a guess that nothing says."""
    reply, (measured, holes, listed) = host.open(path, MEASURE, HOLES, LIST)
    rows = [i["title"] for i in reply["loss_report"]["items"]]
    if not measured["bodies"]:
        reasons = [r for r in rows if r.startswith("No part: ")]
        assert reasons, (path.name, "no part and no reason", rows)
        return "asked", " | ".join(rows[:3])
    marks = [p["name"] for p in listed["parameters"] if p["comment"].startswith(MARK)]
    named = reply["name"].startswith(CHECK)
    assert named or not marks, (path.name, "a size says \"check this\", and the name of the design does not", reply["name"])
    said = f"{reply['loss_report']['summary']} To check: {', '.join(marks) or 'nothing'}"
    if not reply.get("errors") and is_the_part(measured, holes, truth):
        return ("marked" if named else "right"), said
    bodies = [(round(b.get("volume_mm3") or 0, 3), b["bbox"]) for b in measured["bodies"]]
    return ("wrong, marked" if named else "wrong"), f"{said}. Built: {bodies}, right: {truth['volume_mm3']:.3f}, {truth['box_mm']}"


def seven(host):
    """What is not as it should be, a sentence for each."""
    out = []
    for name, truth in json.loads((SEVEN / "truth.json").read_text(encoding="utf-8")).items():
        now, why = one(host, SEVEN / f"{name}.pdf", truth)
        # No sheet says where its hole is: the right part without a mark would be a guess in silence.
        allowed = ("marked",)
        print(f"{name}: {now}. {why}", flush=True)
        if now not in allowed:
            out.append(f"{name}: {now}, and it has to be {' or '.join(allowed)}. {why}")
    return out


def main():
    package, scratch = sys.argv[1], pathlib.Path(sys.argv[2]).resolve()
    cli = sys.argv[3] if len(sys.argv) > 3 else "solidcraft-cli"
    wrong = seven(ready(cli, package, scratch / "host"))
    told(len(json.loads((SEVEN / "truth.json").read_text(encoding="utf-8"))),
         [(line.split(": ")[0], f"python3 {HERE.relative_to(ROOT)}/test_plain.py target/pdf2sc-open <empty folder>", ": wrong, and" in line) for line in wrong])
    if wrong:
        sys.exit("Not as it should be:\n" + "\n".join(f"- {line}" for line in wrong))


if __name__ == "__main__":
    main()
