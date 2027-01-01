"""For test_import.py and web/tests/asked.mjs (#201, #188): sheets that make a part only with a guess: it is one flat plate, the
missing sizes are taken from the lines, it is built although one line does not fit. SolidCraft gets the part from the first opening,
marked, and with "Stop and tell me" a question. By itself it writes the sheets, and truth.json with the volume of each:
python3 -I asked.py <folder>. Original code."""

import json
import math
import pathlib
import sys

sys.dont_write_bytecode = True
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from sheets import DIA, FRONT, SIDE, TOP, alone, box, dashed, example, rod, sheet  # noqa: E402

STOP = {"if_missing": "Stop and tell me"}  # plugin.json; the other choice is the one at first
THICK = 10
LONG, HIGH = 100, 60
WINDOW = (50, 22, 30, 16)  # its lower left corner, how wide, how high
HOLES = [(10 + 18 * i + 1.5 * k, 8 + 10 * k + 1.2 * i) for i in range(5) for k in range(5)]  # none in line with another


def outline(s):
    s.view(*FRONT)
    box(s, LONG, HIGH)
    s.across((0, 0), (LONG, 0), -60, str(LONG), LONG)
    s.across((0, 0), (0, HIGH), 60, str(HIGH), HIGH)


def edge(s, *hidden):
    s.view(*SIDE)
    box(s, THICK, HIGH)
    dashed(s, *(((0, y), (THICK, y)) for y in hidden))
    s.across((0, 0), (THICK, 0), -34, str(THICK), THICK)


def plate(step=0.35):
    """Its third view has a line that the others do not have. It is thinner than an edge; as thick as one it shows a step (#382)."""
    s = sheet("PLATE")
    outline(s)
    x, y, wide, high = WINDOW
    s.edge([(x, y), (x + wide, y), (x + wide, y + high), (x, y + high)], close=True)
    s.hole(25, 30, 8)
    s.leader(25, 30, 4, 120, -40, f"{DIA}8", 8, drop=110)
    s.across((0, 0), (25, 0), -20, "25", 25)
    s.across((0, 0), (0, 30), 30, "30", 30)
    s.across((0, 0), (x, 0), -40, str(x), x)
    s.across((x, y + high), (x + wide, y + high), 20, str(wide), wide)
    s.across((LONG, 0), (LONG, y), -30, str(y), y)
    s.across((LONG, y), (LONG, y + high), -30, str(high), high)
    edge(s, y, 26, 34, y + high)
    s.view(700, FRONT[1])
    box(s, THICK, HIGH)
    s.edge([(4, 0), (4, HIGH)], width=step)
    s.across((0, 0), (4, 0), -34, "4", 4)
    return s


def many():
    """25 holes, and no text says where one of them is: 50 sizes."""
    s = sheet("PLATE")
    outline(s)
    for x, y in HOLES:
        s.hole(x, y, 4, centre=False)
    s.leader(*HOLES[-1], 2, 60, 24, f"{len(HOLES)}X {DIA}4 THRU", 4, drop=60)
    edge(s, *(y + r for _, y in HOLES for r in (-2, 2)))
    return s


def line():
    """An angle bar of 80 x 40 x 20, 10 thick, its leg down. The view from above has the line of the leg, which is hidden there."""
    s = sheet("ANGLE BAR").view(*FRONT)
    s.edge([(0, 0), (10, 0), (10, 30), (80, 30), (80, 40), (0, 40)], close=True)
    s.across((0, 0), (0, 40), 40, "40", 40)
    s.across((80, 30), (80, 40), -34, "10", 10)
    s.across((0, 0), (10, 0), -34, "10", 10)
    s.view(*SIDE)
    box(s, 20, 40)
    s.edge([(0, 30), (20, 30)])
    s.across((0, 0), (20, 0), -34, "20", 20)
    s.view(*TOP)
    box(s, 80, 20)
    s.edge([(10, 0), (10, 20)])
    s.across((0, 20), (80, 20), 34, "80", 80)
    return s


# How the first line begins, the question with STOP, the volume, and a row of the report.
SHEETS = {
    "plate": (plate, "Built as one flat plate, 10 mm thick.", "it could be a flat plate", THICK * (LONG * HIGH - WINDOW[2] * WINDOW[3]) - rod(8, THICK), "Compare view 3 at the right, about 10 mm wide"),
    "many": (many, "Built, but 50 sizes were missing: they are measured from the lines.", "but its lines show them", THICK * LONG * HIGH - len(HOLES) * rod(4, THICK), " sizes: measured from the "),
    "line": (line, "Built although one line does not fit: View ", "one line does not fit the others", (80 * 10 + 30 * 10) * 20, "one line does not fit it. Is it right?"),
}


def asks(host, scratch, measure):
    for name, (draw, begins, question, volume, says) in SHEETS.items():
        path = scratch / f"asked-{name}.pdf"
        path.write_bytes(draw().pdf())
        reply, (measured,) = host.open(path, measure, **STOP)
        report = reply["loss_report"]
        first = report["items"][0]["title"]
        assert not measured["bodies"] and first.startswith("No part: ") and question in first, (name, reply)
        # Here the edge says how thick the plate is: the first lines and the rows say to leave it empty, and nothing says to type it.
        said = " ".join([report["summary"], *(i["title"] for i in report["items"])])
        assert ("leave the thickness empty" in said) == (name == "plate") and "type its thickness" not in said, (name, said)
        assert len(report["items"]) < 8, (name, said)
        # That all views are of one part is sure here: it stands behind a row, and is none (#360).
        assert "views were taken as those of one part" in report["items"][-1]["message"] and "taken as those" not in said, (name, report)
        saved = scratch / f"asked-{name}-saved.sc"
        reply, (measured, tree, _) = host.open(path, measure, ("component.list", {}), ("file.save", {"path": str(saved)}))
        report = reply["loss_report"]
        rows = [i["title"] for i in report["items"]]
        assert len(measured["bodies"]) == 1, (name, rows)
        assert math.isclose(measured["bodies"][0]["volume_mm3"], volume, rel_tol=1e-6), (name, measured, volume)
        assert report["summary"].startswith(begins) and any(says in r for r in rows), (name, report)
        # What was guessed comes before all else, also in the name of the design.
        assert rows[0].startswith("One line that does not fit" if name == "line" else "Guess: "), (name, rows)
        assert tree["components"][0]["name"].startswith("CHECK: "), (name, tree)
        assert measured["bodies"][0]["name"].startswith("CHECK: "), (name, measured)
        reopened_results, error = host.run(("doc.open", {"path": str(saved)}), measure, ("component.list", {}))
        assert error is None, (name, error)
        _, reopened, reopened_tree = reopened_results
        assert not reopened_tree["components"][0]["name"].startswith("CHECK: "), (name, reopened_tree)
        assert reopened["bodies"][0]["name"].startswith("CHECK: "), (name, reopened)
        assert not any("not used" in r or "\u2026" in r for r in rows), (name, rows)
        print(f"asked, {name}: {volume:.3f} mm3 from the first opening, marked, and a question with Stop", flush=True)
    # What was typed counts, and the report has both numbers.
    reply, (measured,) = host.open(scratch / "asked-plate.pdf", measure, how_thick=8)
    rows = [i["title"] for i in reply["loss_report"]["items"]]
    volume = SHEETS["plate"][3] * 8 / THICK
    assert math.isclose(measured["bodies"][0]["volume_mm3"], volume, rel_tol=1e-6), (measured, volume)
    assert any(f"you typed it, and the edge of the plate says {THICK} mm" in r for r in rows), rows
    print(f"asked, plate: {volume:.3f} mm3 with 8 mm typed, and both numbers named", flush=True)


def no_plate_with_a_step(host, scratch, measure):
    """The same sheet, but the line is an edge: it is no flat plate, at the first drop, with Stop and with a typed thickness (#382)."""
    path = scratch / "asked-step.pdf"
    path.write_bytes(plate(step=1.0).pdf())
    for options in ({}, STOP, {"how_thick": THICK}):
        reply, (measured,) = host.open(path, measure, **options)
        said = " ".join(f"{i['title']} {i['message']}" for i in reply["loss_report"]["items"])
        assert not measured["bodies"] and "could be a flat plate" not in said, (options, reply)
        # With Stop no plate is tried: it is no longer offered, and the reason names the same view.
        its = "the view from the right" if options == STOP else "It is no flat plate: view 3 at the right"
        assert its in said, (options, said)
    print("asked, step: no flat plate where a view shows a step, and the report names the view", flush=True)


# A text on a sheet that needs no guess, and whether the part can lack something without it.
NOTES = {None: False, "PAINT GRAY": False, "BREAK SHARP EDGES 0.5 MAX": False, "KEYWAY 5 WIDE": True, "GROOVE 2 X 1": True, "2 X 45\u00b0": True}


def names_what_it_lacks(host, scratch, measure):
    """The part is the same with each note. Its name begins with "CHECK: " when the note asks for a shape that is not in it."""
    for i, (note, lacks) in enumerate(NOTES.items()):
        s = example.draw()
        alone(lambda s, note=note: note and s.text(480, 520, note))(s)
        path = scratch / f"note-{i}.pdf"
        path.write_bytes(s.pdf())
        reply, (measured, tree) = host.open(path, measure, ("component.list", {}))
        name, rows = tree["components"][0]["name"], [i["title"] for i in reply["loss_report"]["items"]]
        assert math.isclose(measured["bodies"][0]["volume_mm3"], example.volume(), rel_tol=1e-6), (note, measured)
        assert name.startswith("CHECK: ") == lacks, (note, name, rows)
        assert note is None or any(note in r for r in rows), (note, rows)
    print("a note about a shape that the part lacks stands in its name, and a harmless one does not", flush=True)


if __name__ == "__main__":
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    for name, (draw, *_) in SHEETS.items():
        (out / f"{name}.pdf").write_bytes(draw().pdf())
    truth = {name: volume for name, (_, _, _, volume, _) in SHEETS.items()}
    (out / "truth.json").write_text(json.dumps(truth), encoding="utf-8")
