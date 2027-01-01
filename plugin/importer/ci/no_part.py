"""A drawing that gives no part, for test_import.py (#201): its file has no body, says in its name and in the first line of the
report that it is no finished part, and has as many views and sizes as that line promises. Original code."""

import json
import math
import zipfile

from asked import STOP
from only_end import in_the_file, without_unit
from sheets import with_another_thickness


def is_sound(sketch):
    """Both ends of an arc are as far from its middle, and no line is a point: SolidCraft marks a sketch as broken when it is not so (#360)."""
    at = [p["pos"] for p in sketch["points"]]
    for c in sketch["curves"]:
        if c["type"] == "arc" and abs(math.dist(at[c["c"]], at[c["a"]]) - math.dist(at[c["c"]], at[c["b"]])) > 1e-5:
            return False
        if c["type"] == "line" and math.dist(at[c["a"]], at[c["b"]]) < 1e-6:
            return False
    return True


def is_refused(host, name, path, why, measure, sizes):
    saved = host.scratch / "refused.sc"
    steps = measure, sizes, ("component.list", {}), ("file.save", {"path": str(saved)})
    reply, (measured, listed, tree, _) = host.open(path, *steps)
    report, count = reply["loss_report"], len(without_unit(name, listed))
    said, line = report["items"][0]["title"], report["summary"]
    assert said == f"No part: {why}." and "There is no part yet" in line and " Next: " in line, (name, report)
    assert not measured["bodies"], name
    with zipfile.ZipFile(saved) as parts:
        design = json.loads(parts.read("document.json"))
    assert in_the_file(saved)[0] in ("mm", "inches"), name
    # Before the save: a saved design is called after its file. The sketches keep their names.
    assert tree["components"][0]["name"].startswith("NOT A FINISHED PART"), (name, tree)
    broken = [f["name"] for f in design["features"] if f["type"] == "sketch" and not is_sound(f["sketch"])]
    assert not broken, (name, broken)
    names = [f["name"] for f in design["features"] if f["type"] == "sketch" and "view " in f["name"].lower()]
    views = len(names)
    assert all("(no part)" in n for n in names), (name, names)
    for n, words in ((count, f"{count} size"), (views, f"sketches of {views} view")):
        assert (words in line) == (n > 0), (name, words, line)
    print(f"{name}: {said} {views} views and {count} sizes", flush=True)


def a_little_off(host, scratch, measure, sizes):
    """How far a number can be from its line until it is asked about, and until there is no part: as docs/decisions/168-pdf-to-part.md says."""
    for number, is_built, is_marked, data in with_another_thickness():
        path = scratch / f"thickness-{number}.pdf"
        path.write_bytes(data)
        reply, (measured, listed) = host.open(path, measure, sizes)
        assert len(measured["bodies"]) == is_built, (number, reply)
        if is_built:
            marked = [p["expression"] for p in without_unit(path.name, listed) if p["comment"].startswith("?? check this: ")]
            assert len(marked) == is_marked and all(number.replace(",", ".") in m for m in marked), (number, marked)
            # What the check of slice 11 finds is named first (#319), and with "Stop and tell me" there is no part then.
            differs = "Built although the drawing differs" in reply["loss_report"]["summary"]
            stopped, (none,) = host.open(path, measure, **STOP)
            why = stopped["loss_report"]["items"][0]["title"] if stopped["loss_report"]["items"] else ""
            assert differs == (number in ("7.7", "8.4", "8,4")), (number, reply)
            assert not differs or not none["bodies"] and why.startswith("No part: "), (number, stopped)
        print(f"the plate of 8 with {number}: {'built' if is_built else 'no part'}{', and asked about' * is_marked}", flush=True)
