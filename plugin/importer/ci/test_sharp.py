"""The sheets that stay on each merge (#458), without SolidCraft: python3 plugin/importer/ci/test_sharp.py

Each sheet of sharp.json is there once, and is one that the whole group has. Each sheet that the decision file names as wrong once runs on each
merge. And no form that the whole group has in first angle is without a sheet in first angle there: a mirrored part comes from those.
Original code."""

import importlib
import json
import pathlib
import re
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parents[2]
WRONG_ONCE = ROOT / "docs/decisions/458-merge-and-daily.md"


def load(name):
    """tests/sheets has files of the same names, and some of the tests put that folder first."""
    sys.path.insert(0, str(HERE))
    return importlib.import_module(name)


def said_by(file, what):
    """The names that a run.py has, from a program of its own: tests/bars has files of the same names as tests/sheets."""
    code = f"import json, runpy; its = runpy.run_path({str(ROOT / file)!r}); print(json.dumps(list({what})))"
    return set(json.loads(subprocess.run([sys.executable, "-c", code], check=True, stdout=subprocess.PIPE, text=True).stdout))


levels, plates, crowded, laid, sharp, styles = map(load, ("test_levels", "test_plates", "test_crowded", "test_laid", "sharp", "test_styles"))


def whole():
    """{group: {the name of a sheet: how to write it into a folder}}, as the tests have them without --small."""
    made = {file: importlib.import_module(file) for file in laid.COUNT}
    return {
        "levels": {levels.name_of(key): make for key, make in levels.jobs_of(6).items()},
        "plates": {f"{form} {seed}": lambda folder, f=form, s=seed: plates.write(folder, f, s) for form in plates.FORMS for seed in range(4)},
        "crowded": {crowded.name_of(job): lambda folder, j=job: crowded.write(folder, *j) for job in crowded.jobs_of()},
        "laid": {f"{file} {name} {seed}": lambda folder, f=file, n=name, s=seed: made[f].write(folder, n, s) for file in made for name in made[file].SHEETS for seed in range(laid.SEEDS)},
    }


def on_a_merge(group, every):
    """Its sheets that run on each merge: those of the list, or all when it has no list."""
    return set(sharp.sharp(group)) if group in json.loads(sharp.LIST.read_text(encoding="utf-8")) else set(every)


def form_of(name):
    """Without the seed, the size that is left out and the hole."""
    return re.sub(r" \d+(?: without size \d+| large| small)?$", "", name)


def bound(what, there, group):
    """The number in the list is a lower bound (#600): more sheets do not change it, and the run counts them. One that is more than there are makes each run red."""
    assert 0 < what["sheets"] <= there, f"tests/groups.json asks for {what['sheets']} sheets of {group}, and there are {there}"


def test_list(every):
    listed = json.loads(sharp.LIST.read_text(encoding="utf-8"))
    runs = {g["name"]: g for g in json.loads((ROOT / "tests/groups.json").read_text(encoding="utf-8"))["groups"]}
    for group, rows in listed.items():
        names = [name for some in rows.values() for sheets in some.values() for name in sheets]
        assert len(names) == len(set(names)), f"{group}: a sheet is there more than once"
        assert set(names) <= set(every[group]), (group, set(names) - set(every[group]))
        assert "--small" in runs[group]["merge"]["run"], group
        bound(runs[group]["merge"], len(names), group)
    for group in set(every) - set(listed):
        assert "--small" not in runs[group]["merge"]["run"], group
        bound(runs[group]["merge"], len(every[group]), group)


def test_wrong_once(every):
    """The table of the decision file, `levels: unseen-floor 0, unseen-floor 3` in each row: one without names would be guarded by nothing."""
    text = WRONG_ONCE.read_text(encoding="utf-8").split("\n## Wrong once\n")[1].split("\n## ")[0]
    runs = {g["name"]: g["merge"]["run"] for g in json.loads((ROOT / "tests/groups.json").read_text(encoding="utf-8"))["groups"] if "merge" in g}
    floors = re.search(r"--floors (\d+)", runs["floors"])[1]
    stay = {group: on_a_merge(group, sheets) for group, sheets in every.items()} | {
        "bars": said_by("tests/bars/run.py", "its['small']()" if "--small" in runs["bars"] else "its['make'].names()"),
        "floors": said_by("tests/bars/floors.py", f"its['names']({floors})"), "hunt": said_by("tests/hunt/run.py", "its['CASES']")}
    table = [line for line in text.splitlines() if line.startswith("|")][2:]
    rows = [row for line in table for row in re.findall(r"`(\w+): ([^`]+)`", line)]
    bare = [line for line in table if not re.search(r"`\w+: [^`]+`", line)]
    assert table and not bare, f"wrong once, and no sheet has its name there: {bare}"
    assert {group for group, _ in rows} == set(stay), "each of these groups had a repair"
    for group, names in rows:
        lacks = set(names.split(", ")) - stay[group]
        assert not lacks, f"{group}: wrong once, and not on each merge: {sorted(lacks)}"


def test_first_angle(every):
    for group, sheets in every.items():
        stay, forms = on_a_merge(group, sheets), {}
        if stay == set(sheets):
            continue
        with tempfile.TemporaryDirectory() as folder:
            for name, make in sheets.items():
                labels = json.loads(make(pathlib.Path(folder)).with_suffix(".labels.json").read_text(encoding="utf-8"))
                if labels["projection"] == "first":
                    forms.setdefault(form_of(name), set()).add(name)
        lacks = {form: sorted(names)[0] for form, names in forms.items() if not names & stay}
        assert not lacks, f"{group}: in first angle only once a day: {', '.join(lacks.values())}"
        print(f"{group}: {len(forms)} forms in first angle, {len(stay)} of {len(sheets)} sheets on each merge")


def test_styles(_):
    """The same of the untidy sheets: each pair of a part and a style is a form there."""
    stay = styles.small(json.loads(styles.KNOWN.read_text(encoding="utf-8")))
    every = [(part, style) for style in styles.STYLES for part in styles.PARTS if styles.fits(part, style)]
    first = {(part, style) for part, style in every if styles.looks(style, styles.Luck(styles.sheet_name(part, style, styles.seed_of(part, style))))["angle"] == "first"}
    assert first and first <= set(stay), first - set(stay)
    runs = next(g for g in json.loads((ROOT / "tests/groups.json").read_text(encoding="utf-8"))["groups"] if g["name"] == "styles")
    assert len(stay) == len(set(stay))
    bound(runs["merge"], len(stay), "styles")
    bound(runs["daily"], len(every), "styles, once a day")


if __name__ == "__main__":
    sheets = whole()
    for name, test in [(n, t) for n, t in globals().items() if n.startswith("test_")]:
        test(sheets)
        print(f"{name}: ok")
