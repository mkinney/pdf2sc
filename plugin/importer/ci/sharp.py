"""The sheets that stay on each merge when the whole group runs once a day (#458): sharp.json, the test by its name without "test_".

Each sheet that came out wrong before a repair is there, one or more of each form, and one in first angle where a form has that (test_sharp.py). Each has what it gives today, "part", "question" or
"wrong, marked", and the small run is red when it gives something else, also something better: the whole group counts how many sheets of a form
give their part, and a few sheets cannot. Original code."""

import json
import pathlib

LIST = pathlib.Path(__file__).resolve().with_name("sharp.json")


def sharp(test):
    """{sheet: what it gives today}"""
    return {sheet: gives for some in json.loads(LIST.read_text(encoding="utf-8"))[test].values() for gives, sheets in some.items() for sheet in sheets}


def chosen(test, jobs):
    """`jobs`: {the name of a sheet: anything}. Those of them that are on the list; each sheet of the list has to be there."""
    listed = sharp(test)
    if lost := set(listed) - set(jobs):
        raise ValueError(f"in {LIST.name}, and no sheet of test_{test}.py: {', '.join(sorted(lost))}")
    return {name: what for name, what in jobs.items() if name in listed}


def otherwise(test, states):
    """A line for each sheet that gives something else than the list says. `states`: {the name of a sheet: its state}"""
    listed, out = sharp(test), []
    for name, now in states.items():
        gives = "part" if now in ("right", "marked") or now.startswith("the block") else "question" if now in ("question", "asked") else now
        if gives != listed[name]:
            out.append(f"{name}: {now}, and {LIST.name} says {listed[name]}. Is that better? Then change its row, in this pull request")
    return out
