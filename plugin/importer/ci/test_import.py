"""Drawings that SolidCraft opens with the importer, as a drop on its window does (#168), without a window:
python3 test_import.py <package folder> <empty folder> [solidcraft-cli]

Each part has to have the volume of school arithmetic (sheets.py, seats.py, tests/drawings/shop.py), the box, one body and no error, and to
stand as its front view does: wide along X, high along Z (#153). The first parameter names the unit (only_end.py). Each row of a report is short enough to be read whole (#188). Each
parameter has to be a size that was drawn, and to change the part; those that are marked "check this" are the ones that the report names. With one
wrong number on the sheet there is no part. What no size has is said in the report. A sheet that does not name its unit gives the
right part or none, and the choice of a unit goes before what the sheet says (tests/unit). Each other drawing of
tests/ has to show its views and sizes, no part, and the reason in tests/samples.json (no_part.py). Original code."""

import collections
import json
import math
import pathlib
import subprocess
import sys
import zipfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
sys.path[:0] = [str(ROOT / "plugin/ci"), str(ROOT / "tests/drawings"), str(ROOT / "tools/roundtrip"), str(HERE)]
import flat  # noqa: E402
import shop  # noqa: E402
from asked import STOP, asks, names_what_it_lacks, no_plate_with_a_step  # noqa: E402
from assumed import assumes  # noqa: E402
from beside_strokes import no_floor_goes_on  # noqa: E402
from bevel import has_its_bevel  # noqa: E402
from both_units import both_units  # noqa: E402
from by_edges import BY_EDGES, says_its_projection  # noqa: E402
from clicks import LIST, Host  # noqa: E402
from drawn_letters import drawn_letters  # noqa: E402
from draftforge import from_draftforge  # noqa: E402
from in_strokes import IN_STROKES, no_hole_through_its_floor, sees_what_is_hidden  # noqa: E402
from no_part import a_little_off, is_refused  # noqa: E402
from only_end import goes_through, without_unit  # noqa: E402
from pictures import from_pictures  # noqa: E402
from seats import SEATS  # noqa: E402
from several import as_drawn, full_sheet, in_three_languages, one_part  # noqa: E402
from side_by_side import AT_ONCE, side_by_side  # noqa: E402
from sheets import SHEETS, example, module, one_view, overfull, with_a_wrong_number, with_an_unclear_size, with_more, with_nothing_more  # noqa: E402
from test_sheet import has_its_holes  # noqa: E402
from units import INCH, MARK, MEASURE, SHOP, near, the_unit_is_chosen, unit_sheet, volume_and_box  # noqa: E402

HOLES = ("inspect.holes", {})
# What stands in notes, in the unit of the sheet; the drill of the shop sheet is on no drawing and is the usual one.
DRILL = 0.089
IN_NOTES = {"block": [12], "tapped_block": [12], SHOP: [0.25, DRILL]} | {name: more for name, (*_, more) in BY_EDGES.items()}
SHOP_BOX = [n * INCH for n in (shop.WIDE, shop.DEEP, shop.TOP + shop.ROUND)]
PIN = "drawings/03-shaft.pdf"
ORIGINAL = "Original drawing (does not change)"  # plugin/src/mark.rs
ROW = 68  # letters that SolidCraft's report shows for sure (src/report.rs)


class Importer(Host):
    """An installed copy of the importer, in a folder of its own."""

    def __init__(self, cli, package, scratch):
        self.cli, self.scratch, self.n = cli, scratch, 0
        self.plugins = scratch / "plugins"
        self.plugins.mkdir(parents=True)
        plugin = scratch / "package" / package.name
        plugin.mkdir(parents=True)
        for name in ("pdf2sc-open.wasm", "plugin.json"):
            (plugin / name).write_bytes((package / name).read_bytes())
        zipped = scratch / "pdf2sc-open.zip"
        subprocess.run([sys.executable, "-m", "zipfile", "-c", str(zipped), str(plugin)], check=True)
        seen = self.exec("plugin.install", {"path": str(zipped), "dry_run": True})
        done = self.exec("plugin.install", {"path": str(zipped), "approval": seen["approval"], "archive": seen["archive"], "approve": {}})
        assert done["installed"] is True, done

    def open(self, path, *steps, **options):
        """(the reply of the import, those of the steps after it)"""
        ask = {"path": str(path)}
        if options:
            ask["options"] = options
        r, error = self.run(("file.import", ask), *steps)
        assert error is None, (path.name, error)
        rows = r[0]["loss_report"]["items"]
        assert all(0 < len(i["title"]) <= ROW and i["severity"] in ("dropped", "info") for i in rows), (path.name, rows)
        return r[0], r[1:]


def edges(host, path, body, *change):
    """Where each edge is, and how long: a hole that moves changes neither the volume nor the box."""
    _, replies = host.open(path, *change, ("model.edges", {"body": body}))
    assert not any(r.get("errors") for r in replies), (path.name, change, replies[0])
    return sorted([*e["mid"], e["length"]] for e in replies[-1]["edges"])


def are_drawn(name, sizes, drawn, unit):
    """Each parameter is one of the sizes that the script drew, and none stands there more often."""
    left = collections.Counter(round(n * unit, 6) for n in drawn + IN_NOTES.get(name, []))
    left.subtract(round(p["value"], 6) for p in sizes)
    assert min(left.values()) >= 0, (name, +left, -left)


def asked(report):
    """The parameters that the report has a question about."""
    return {i["message"].split(".")[0].removeprefix("In Parameters it is ") for i in report["items"] if i["code"] == "check"}


def is_built(host, name, path, volume, box, drawn, unit=1):
    reply, (measured, holes, listed) = host.open(path, MEASURE, HOLES, LIST)
    report = reply["loss_report"]
    assert not reply.get("errors"), (name, reply)
    # What was guessed is the first line, and nothing else is called a guess. A name with CHECK has its reason there (#358).
    unsure = "check it" if reply["name"].startswith("CHECK") and " doubtful: look for" not in report["summary"] else "nobody has checked it yet."
    begins = "Built, but " if any(i["code"] == "guess" for i in report["items"]) else f"The part is built, but {unsure}"
    assert report["summary"].startswith(begins), (name, report)
    got, its = volume_and_box(name, measured)
    assert near(got, volume), (name, got, volume)
    assert all(near(a, b) for a, b in zip(its, box)), (name, its, box)
    sizes = without_unit(name, listed, "mm" if unit == 1 else "inches", True)
    are_drawn(name, sizes, drawn, unit)
    (body,) = measured["bodies"]
    if name == SHOP:
        has_its_holes(holes, body, DRILL)
    if name in BY_EDGES:
        says_its_projection(name, report)
    if name in IN_STROKES:
        sees_what_is_hidden(name, report)
    if name == "plate":
        low = body["bbox"]["min"]
        places = sorted([*(round(h["center"][k] - low[k], 6) for k in (0, 2)), round(h["diameter"], 6)] for h in holes["holes"])
        assert places == sorted([x, y, example.HOLE] for x, y in example.HOLES), places
    before = edges(host, path, body["name"])
    marked = {p["name"] for p in sizes if p["comment"].startswith(MARK)}
    assert marked == asked(report), (name, report, marked)
    for p in sizes:
        change = ("parameters.change", {"name": p["name"], "expression": f"({p['expression']}) * 1.004"})
        after = edges(host, path, body["name"], change)
        moved = len(after) != len(before) or any(abs(a - b) > 1e-4 for x, y in zip(after, before) for a, b in zip(x, y))
        # One that is more than the part needs, such as the last one of a full row, is named in the report.
        told = any(i["title"].startswith(f"A change of {p['expression']}: that follows from the other sizes") for i in report["items"])
        assert moved != told, f"{name}: {p['name']} changes nothing, or the report is wrong about it"
    print(f"{name}: built, {got:.3f} mm3 as by school arithmetic, {len(sizes)} sizes that change it or are named as not needed, {len(marked)} to check", flush=True)
    return len(sizes)


def the_step_pin(host):
    """No text gives its largest diameter, 1.75 inch: measured and marked with the choice at first, a question with STOP."""
    path = ROOT / "tests" / PIN
    right = math.pi / 4 * (1**2 * 2.5 + 1.75**2 * 1.75 + 0.75**2 * 1.75) * INCH**3
    reply, (measured, listed) = host.open(path, MEASURE, LIST)
    got, box = volume_and_box(PIN, measured)
    assert near(got, right) and all(near(a, b) for a, b in zip(sorted(box), (1.75 * INCH, 1.75 * INCH, 6 * INCH))), (got, right, box)
    marked = [p["value"] for p in without_unit(PIN, listed) if p["comment"].startswith(MARK)]
    assert len(marked) == 1 and near(marked[0], 1.75 * INCH), marked
    assert reply["loss_report"]["summary"].startswith("Built, but 1 size was missing: it is measured from the lines."), reply
    reply, (measured,) = host.open(path, MEASURE, **STOP)
    assert not measured["bodies"] and "its lines show them" in reply["loss_report"]["items"][0]["title"], reply
    print(f"{PIN}: {got:.3f} mm3 with one diameter measured and marked, and a question with Stop", flush=True)


def review_first(host, name, path, needed):
    """All sizes, and no part."""
    reply, (measured, listed) = host.open(path, MEASURE, LIST, then="Review first")
    sizes, said = without_unit(name, listed), reply["loss_report"]["summary"]
    assert not measured["bodies"] and len(sizes) >= needed, (name, sizes)
    assert f"with {len(sizes)} sizes in Parameters and no part." in said and " Next: check " in said, (name, said)
    print(f"{name}, review first: {len(sizes)} sizes and no part", flush=True)


def wrong_numbers(host, name, draw, scratch):
    """One number of the sheet is wrong, each in its turn: never a part."""
    count = 0
    for right, wrong, data in with_a_wrong_number(draw):
        path = scratch / f"{name}-{count}-{wrong}-for-{right}.pdf"
        path.write_bytes(data)
        for options in ({}, STOP):
            reply, (measured,) = host.open(path, MEASURE, **options)
            assert not measured["bodies"] and reply["loss_report"]["items"][0]["title"].startswith("No part: "), (path.name, options, reply)
        count += 1
    assert count > 4, (name, count)
    print(f"{name}: no part with a wrong number at any of {count} places, whatever is chosen", flush=True)


def says_what_is_not_used(host, scratch):
    """What stands on the sheet and is in no size: the report says it, with the part and without."""
    ways = (("Create the model", 1, "compare it with the drawing, which is hidden: press its eye under Canvases, choose the view Top and zoom out."), ("Review first", 0, "check each size against the sheet."))
    path = scratch / "nothing-more.pdf"
    path.write_bytes(with_nothing_more())
    for then, bodies, next_step in ways:
        reply, (measured,) = host.open(path, MEASURE, then=then)
        report = reply["loss_report"]
        assert len(measured["bodies"]) == bodies and not report["items"], (then, report)
        assert report["summary"].endswith(f"Next: {next_step}"), (then, report)
    for i, (code, words, in_review, data) in enumerate(with_more()):
        path = scratch / f"more-{i}.pdf"
        path.write_bytes(data)
        for then, bodies, next_step in ways if in_review else ways[:1]:
            reply, (measured,) = host.open(path, MEASURE, then=then)
            report = reply["loss_report"]
            assert len(measured["bodies"]) == bodies, (path.name, then, report)
            assert any(i["code"] == code and words in i["title"] + i["message"] for i in report["items"]), (path.name, then, report)
            # With notes only and no doubt, the line says where the drawing is, and no row has to (#358).
            quiet = then == ways[0][0] and not any(i["severity"] == "dropped" or i["code"] == "drawing" for i in report["items"])
            assert f"Next: {next_step if quiet else 'check the points below '}" in report["summary"], (path.name, then, report)
        print(f"the plate with more on it, {code}: said", flush=True)


def asks_on_a_full_sheet(host, scratch):
    """More notes than anybody reads: they are one row, each doubtful size is asked about all the same, and the first line has their number."""
    count, data = overfull()
    path = scratch / "overfull.pdf"
    path.write_bytes(data)
    for then, bodies in (("Create the model", 1), ("Review first", 0)):
        reply, (measured, listed) = host.open(path, MEASURE, LIST, then=then)
        report, sizes = reply["loss_report"], without_unit(path.name, listed)
        marked = {p["name"] for p in sizes if p["comment"].startswith(MARK)}
        assert len(measured["bodies"]) == bodies and len(marked) == 2, (then, report["summary"], marked)
        assert marked == asked(report), (then, marked, asked(report))
        assert f" 2 of its {len(sizes)} sizes are doubtful: " in report["summary"], (then, report["summary"])
        # All that was only left out as text is one row, behind all others.
        *others, last = report["items"]
        assert last["code"] == "notes" and not any("PAINT " in i["message"] for i in others), (then, report)
    print(f"the plate with {count} notes: both doubtful sizes are asked about", flush=True)


def names_what_it_cannot_read(host, scratch):
    """No part for want of a size that stands on the sheet: it is named, and not called missing."""
    for i, (words, data) in enumerate(with_an_unclear_size()):
        path = scratch / f"unclear-{i}.pdf"
        path.write_bytes(data)
        reply, (measured,) = host.open(path, MEASURE)
        rows = [i["title"] for i in reply["loss_report"]["items"]]
        assert not measured["bodies"] and rows[0] == "No part: one size was not found on the drawing.", (words, rows)
        assert f'The size "{words}": it cannot be read for sure. Compare it' in rows, (words, rows)
        print(f'the plate with "{words}": no part, and the size is named', flush=True)


def in_each_style(host, scratch):
    """The shop sheet as other programs would write it: the right part, or none."""
    (scratch / "styles").mkdir()
    subprocess.run([sys.executable, "-I", str(ROOT / "tests/drawings/make.py"), str(scratch / "styles"), "--styles"], check=True, stdout=subprocess.DEVNULL)
    sheets = sorted((scratch / "styles").rglob(pathlib.Path(SHOP).name))
    built = 0
    for path in sheets:
        style = path.parent.name
        _, (measured,) = host.open(path, MEASURE)
        if measured["bodies"]:
            got, box = volume_and_box(style, measured)
            assert near(got, shop.volume(DRILL) * INCH**3) and all(near(a, b) for a, b in zip(box, SHOP_BOX)), (style, got, box)
            built += 1
    assert built >= 17, (built, len(sheets))
    print(f"the shop sheet in {len(sheets)} styles: built {built} times, each time with its volume and box", flush=True)


def pictures(design):
    """Those of a saved design, each with the sum of its bytes (SolidCraft's docs/design-container.md, v0.75.0)."""
    with zipfile.ZipFile(design) as parts:
        found = json.loads(parts.read("document.json"))["canvases"]
        assert all(c["image_blob"] in parts.namelist() for c in found), design.name
    return found


def typed_answers(host, scratch):
    """A plate that is drawn from one side: what the person types into the form makes the part (#148, #188), and it follows."""
    path = ROOT / "tests/drawings/01-plate.pdf"
    face = 130 * 80 - math.pi / 4 * (32**2 + 4 * 9**2)
    for thick in (10, 9.525):
        typed = {"how_thick": thick}
        reply, (measured, listed) = host.open(path, MEASURE, LIST, **typed)
        report = reply["loss_report"]
        got, box = volume_and_box("typed", measured)
        assert near(got, thick * face), (got, thick * face)
        assert all(near(a, b) for a, b in zip(sorted(box), sorted((130, 80, thick)))), box
        assert report["summary"].startswith("Built, but ") and measured["bodies"], report
        # The sheet says ALL HOLES THROUGH, so nobody is asked.
        assert not any("go through?" in i["title"] or "ALL HOLES" in i["title"] for i in report["items"]), report
        assert any(i["title"] == f"Thickness {thick} mm: you typed it, no size says it" for i in report["items"]), report
        (size,) = [p for p in listed["parameters"] if p["name"] == "thickness"]
        assert near(size["value"], thick), size
        # The part follows a size that is changed. The original with its mark is the same picture as before, and still hidden.
        saved = [scratch / f"plate-{thick}-{when}.sc" for when in ("before", "after")]
        before, after = (("file.save", {"path": str(p)}) for p in saved)
        change = ("parameters.change", {"name": "thickness", "expression": "12 mm"})
        _, (*_, changed) = host.open(path, before, change, after, MEASURE, **typed)
        assert near(volume_and_box("changed", changed)[0], 12 * face), changed
        first, second = map(pictures, saved)
        assert first == second and [(c["name"], c["visible"]) for c in second] == [(ORIGINAL, False)], [c["name"] for c in second]
    for options in ({}, STOP):
        reply, (measured,) = host.open(path, MEASURE, **options)
        assert not measured["bodies"] and "type its thickness." in reply["loss_report"]["summary"], (options, reply)
    print(f"the plate from one side: {10 * face:.3f} mm3 with 10 typed, and asked about when it is not", flush=True)


def depth_and_thickness(host, scratch):
    """A plate from one side whose hole has a depth: with one that is too large for the typed thickness there is no part."""
    for deep in (9, 10, 12):
        path = scratch / f"deep-{deep}.json"
        path.write_text(json.dumps(one_view(deep)), encoding="utf-8")
        reply, (measured,) = host.open(path, MEASURE, how_thick=10)
        rows = [i["title"] for i in reply["loss_report"]["items"]]
        if deep > 10:
            assert not measured["bodies"] and rows[0] == "No part: one hole is deeper than the part is thick.", rows
            assert any("12 mm deep" in r and "10 mm thick" in r for r in rows), rows
            continue
        got, right = volume_and_box(path.name, measured)[0], 100 * 60 * 10 - math.pi / 4 * 10**2 * deep
        assert near(got, right), (deep, got, right)
        assert any("does it go through?" in r for r in rows) == (deep == 10), (deep, rows)
    print("the plate from one side with 10 typed: a hole 9 deep has a floor, 10 deep is asked about, 12 deep gives no part", flush=True)


def saved_sizes(host):
    """The old way: a file that the web page saved. Its volume as in src/tests.rs."""
    right = 64 * 48 * 14 - math.pi / 4 * (5.5**2 * 14 + 22**2 * 9)
    reply, (measured,) = host.open(ROOT / "format/examples/plate-with-lines.pdf2sc.json", MEASURE)
    got, box = volume_and_box("saved", measured)
    assert near(got, right) and all(near(a, b) for a, b in zip(box, (64, 14, 48))), (got, right, box)
    assert reply["loss_report"]["summary"].startswith("The part is built from the saved sizes."), reply
    print(f"the sizes that the web page saved: built, {got:.3f} mm3 as by school arithmetic", flush=True)


def saved_flat_plate(host, scratch):
    """A flat plate whose saved file has no thickness: it is asked, and the typed one makes the part."""
    path = scratch / "flat-without-thickness.json"
    path.write_text(json.dumps(flat.without("10")), encoding="utf-8")
    right, box = flat.by_hand(thickness=7)
    reply, (measured,) = host.open(path, MEASURE, how_thick=7)
    got, its = volume_and_box(path.name, measured)
    assert near(got, right) and all(near(a, b) for a, b in zip(sorted(its), sorted(box))), (got, right, its, box)
    assert any(i["title"] == "Thickness 7 mm: you typed it, no size says it" for i in reply["loss_report"]["items"]), reply
    reply, (measured,) = host.open(path, MEASURE)
    assert not measured["bodies"] and "type its thickness" in reply["loss_report"]["summary"], reply
    print(f"a saved flat plate without its thickness: {got:.3f} mm3 with 7 typed, and asked about when it is not", flush=True)


def values(sizes):
    return [s["value"] for s in sizes if s.get("value")]


def drawn_here(host, scratch, name, draw):
    sheet, volume, box = draw()
    path = scratch / f"{name}.pdf"
    path.write_bytes(sheet.pdf())
    review_first(host, name, path, is_built(host, name, path, volume, box, values(sheet.sizes)))


def sample(host, name, why, plates):
    """One of the drawings in tests/: what is known of it, or why it gives no part."""
    if why is None and name.startswith("unit/"):
        unit_sheet(host, name, plates[pathlib.Path(name).stem])
    elif why is None and name.startswith("assembly/"):
        one_part(host, name)
    elif why is None and name.startswith("full/"):
        full_sheet(host, name)
    elif why is None and name.startswith("drawn-letters/"):
        drawn_letters(host, ROOT / "tests" / name, name, MEASURE, LIST)
    elif why is None and name.startswith("draftforge/"):
        from_draftforge(host, name, MEASURE)
    elif name == PIN:
        the_step_pin(host)
    elif name.startswith("plain/") or why is None and name.startswith(("bars/", "cadcraft/", "one-or-several/", "tongues/")):
        return  # test_plain.py, tests/bars/run.py, test_cadcraft.py and in_three_languages compare each with its part; one-or-several/README.md says what is not
    elif why is None:
        assert name == SHOP or name in BY_EDGES, f"{name}: its volume is not known here"
        path = ROOT / "tests" / name
        truth = json.loads((path.parent / "truth.json").read_text(encoding="utf-8"))[path.stem]
        volume, box, unit = BY_EDGES[name][:3] if name in BY_EDGES else (shop.volume(DRILL) * INCH**3, SHOP_BOX, INCH)
        built = is_built(host, name, path, volume, box, values(truth["sizes"]), unit)
        review_first(host, name, path, built - len(BY_EDGES[name][3]) if name in BY_EDGES else built)  # nothing is measured there
    else:
        is_refused(host, name, ROOT / "tests" / name, why, MEASURE, LIST)


def main(package, scratch, cli="solidcraft-cli"):
    scratch = pathlib.Path(scratch).resolve()
    scratch.mkdir(parents=True, exist_ok=True)
    samples = json.loads((HERE.parent / "tests/samples.json").read_text(encoding="utf-8"))
    there = {p.relative_to(ROOT / "tests").as_posix() for p in (ROOT / "tests").rglob("*.pdf")}
    assert there == set(samples), there ^ set(samples)
    subprocess.run([sys.executable, "-I", str(ROOT / "tests/unit/make.py"), str(scratch / "unit")], check=True)
    for path in (scratch / "unit").iterdir():
        assert path.read_bytes() == (ROOT / "tests/unit" / path.name).read_bytes(), f"{path.name} is not what make.py draws"
    as_drawn(scratch)
    plates = json.loads((ROOT / "tests/unit/truth.json").read_text(encoding="utf-8"))
    likely = module("tests/unit/make.py").SHEETS["mm-by-lines"][1]
    # The long ones first, so that none is left alone at the end.
    jobs = [in_each_style, in_three_languages, lambda host, folder: a_little_off(host, folder, MEASURE, LIST)]
    jobs += [lambda host, folder, one=one: drawn_here(host, folder, *one) for one in (SHEETS | SEATS | IN_STROKES).items()]
    jobs += [lambda host, folder, one=one: wrong_numbers(host, *one, folder) for one in (SHEETS | SEATS | IN_STROKES).items()]
    jobs += [lambda host, folder: wrong_numbers(host, "mm-by-lines", lambda: (likely(),), folder)]
    jobs += [lambda host, folder, one=one: sample(host, *one, plates) for one in samples.items()]
    jobs += [typed_answers, depth_and_thickness, saved_flat_plate, says_what_is_not_used, asks_on_a_full_sheet, names_what_it_cannot_read]
    jobs += [lambda host, folder: goes_through(host, folder, MEASURE, LIST)]
    more = (assumes, asks, no_plate_with_a_step, names_what_it_lacks, has_its_bevel, both_units)
    jobs += [lambda host, folder, test=test: test(host, folder, MEASURE) for test in more]
    jobs += [lambda host, folder: saved_sizes(host), lambda host, folder: the_unit_is_chosen(host, plates)]
    jobs += [lambda host, folder: from_pictures(host, plates)]
    ways = [(test, own, anywhere) for test in (no_hole_through_its_floor, no_floor_goes_on) for own in (False, True) for anywhere in (False, True)]
    jobs += [lambda host, folder, test=test, how=how: test(host, folder, MEASURE, LIST, *how) for test, *how in ways]
    package = pathlib.Path(package).resolve()
    side_by_side([Importer(cli, package, scratch / f"host-{i}") for i in range(AT_ONCE)], scratch, jobs)
    print(f"{len(jobs)} tests, all as they should be", flush=True)


if __name__ == "__main__":
    main(*sys.argv[1:])
