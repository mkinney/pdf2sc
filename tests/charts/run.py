"""Reads the charts with the importer's own reader and says what came out (#266):

cargo build --release --package pdf2sc-reader --example read --example sizes
python3 -I tests/charts/run.py             the small set of each pull request, against known-small.json
python3 -I tests/charts/run.py --all       each chart in each kind of letters, height, direction and form, against known-all.json: once a day
python3 -I tests/charts/run.py --write     changes that list to what comes out now; each new row needs its reason by hand

`--table file.md` writes the tables, `--json file` all results. It ends with 1 when a chart does worse than its list says, or better:
then the list has to change in the same pull request. Original code, no packages.
"""

import argparse
import collections
import concurrent.futures
import json
import pathlib
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True
HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from alphabet import FONTS as STROKES  # noqa: E402
from faces import REAL  # noqa: E402
from families import FAMILIES, family, load  # noqa: E402
from ink import FORMS, book, said  # noqa: E402
from compare import compare, grown, in_row, letters  # noqa: E402
from tables import tables  # noqa: E402
from texts import HEIGHTS, TURNS, chart, chart_name  # noqa: E402

KNOWN = {part: HERE / f"known-{part}.json" for part in ("small", "all")}
WORKERS = 4  # as many as a runner of the CI has cores
FONTS = [*REAL, *STROKES]
SCORED = {"shapes", "strokes"}  # drawn letters are read, and far from all of them (#492)
Row = collections.namedtuple("Row", "chart font form high turn family box name words state why marked tied lost")


def charts(everything):
    """What is read: ("A", font, form, height, direction) or ("B", family, font)."""
    if everything:
        return [("A", font, form, high, turn) for font in FONTS for form in FORMS for high in HEIGHTS for turn in TURNS if not (font in REAL and form == "strokes")] + [("B", n, font) for n in sorted(FAMILIES) for font in FONTS]
    some = [("A", font, "text", 2.5, "level") for font in FONTS] + [("A", "strokes, sans", "text", high, turn) for high in HEIGHTS for turn in TURNS]
    some += [("A", "strokes, sans", form, 2.0, "level") for form in FORMS] + [("A", "Arimo", "no table", 2.5, "level")] + [("B", n, "strokes, sans") for n in sorted(FAMILIES)]
    return list(dict.fromkeys(some))


def asked(program, path):
    """What a program of the reader prints for a file, or why it does not."""
    done = subprocess.run([str(program), str(path)], capture_output=True, text=True, encoding="utf-8", timeout=120)
    if done.returncode:
        return {"refused": done.stderr.strip()}
    return json.loads(done.stdout)


def read_one(what, folder, reader):
    """All rows of one chart."""
    kind, *of = what
    if kind == "A":
        s = chart(*of)
        name = chart_name(*of)
    else:
        s = family(of[0], of[1])
        name = f"B{of[0]}-{of[1]}".replace(" ", "-")
    path = pathlib.Path(folder) / f"{name}.pdf"
    path.write_bytes(book([s.page(name)]))
    sizes = asked(reader / "sizes", path)
    texts = asked(reader / "read", path).get("texts", []) if kind == "A" else []
    path.unlink()
    found = sizes.get("sizes", []) + sizes.get("notes", [])
    why_left = {}
    for words, why in sizes.get("left", []):
        why_left.setdefault(words.replace(" ", ""), why)
    refused = f"the file is refused: {sizes['refused']}" if "refused" in sizes else ""
    return rows_of_text(s, of, found, texts, why_left, refused) if kind == "A" else rows_of_boxes(s, of, found, why_left, refused)


def because(want, why, why_left, refused):
    return why or refused or (f"left out: {why_left[key]}" if (key := said(want).replace(" ", "")) in why_left else "not found")


def rows_of_text(s, of, found, texts, why_left, refused):
    font, form, high, turn = of
    out = []
    for t in s.labels["texts"]:
        words, box = said(t["parts"]), grown(t["box"], 0.4 * s.size)
        own = lambda some: in_row(some, box, t["turn"], 1.3 * s.size)  # noqa: B023
        whole, lost = letters(words, own(texts), box)
        start = "A", font, form, high, turn, t["family"], t["number"], words, words
        if t["means"]["kind"] == "letters":  # only its letters count
            state = "right" if whole else "missed" if len(lost) == len(set(words) - {" "}) else "wrong"
            out.append(Row(*start, state, "" if whole else refused or f"letters lost: {' '.join(lost) or 'too many'}", False, None, lost))
            continue
        for state, want, why, marked, _ in compare([{**t["means"], "box": t["box"]}], own(found), box, loose=("NotJoined",)):
            if form != "text" and not whole and want is None and state == "right":
                state, why = "missed", refused or "its letters are not read"  # nothing was read, so nothing was understood
            out.append(Row(*start, state, because(t["parts"], why, why_left, refused) if state == "missed" else why, marked, None, lost))
    return out


def rows_of_boxes(s, of, found, why_left, refused):
    number, font = of
    out = []
    for i, view in enumerate(s.labels["views"]):
        wants = [size for size in s.labels["sizes"] if size["view"] == i]
        for state, want, why, marked, tied in compare(wants, found, view["box"]):
            words = want["text"] if want else why if state == "invented" else "no size"
            why = because(words, why, why_left, refused) if state == "missed" else why
            out.append(Row(f"B{number}", font, "text", s.labels["made"]["high_mm"], "level", FAMILIES[number].name, view["number"], view["name"], words, state, why, marked, tied, []))
    return out


def names(rows):
    """The state of each box or row by its name in the list. What is alike in all kinds of letters, heights and directions has one name."""
    by = collections.defaultdict(list)
    for r in rows:
        where = "" if r.form == "text" else f"/{r.form}"
        by[f"{r.chart}{where}/{r.box} {r.name}"].append((f"{r.font}, {r.high:g} mm, {r.turn}", r.state + (" with a mark" if r.state in ("wrong", "invented") and r.marked else "") + (", not tied" if r.tied is False else "")))
    out = {}
    for name, some in by.items():
        whole = collections.defaultdict(list)
        for look, state in some:
            whole[look].append(state)
        states = {look: "right" if set(all_) == {"right"} else ", ".join(f"{n} {s}" if n > 1 else s for s, n in sorted(collections.Counter(all_).items())) for look, all_ in whole.items()}
        usual = collections.Counter(states.values()).most_common(1)[0][0]
        out[name] = usual
        fonts = collections.defaultdict(collections.Counter)
        for look, state in states.items():
            fonts[look.rsplit(", ", 2)[0]][state] += 1
        for font, some in fonts.items():  # one row for a font, also when it comes out otherwise at another height or in another direction
            if set(some) != {usual}:
                out[f"{name} ({font})"] = next(iter(some)) if len(some) == 1 else "; ".join(f"{state} ({n} of {some.total()})" for state, n in sorted(some.items(), key=lambda s: (-s[1], s[0])))
    return out


def scores(rows):
    """One row for each form that is read in part (SCORED): how many of its texts come out how, in all letters, heights and directions. A
    row for each text would be a list of thousands. A text that is no size counts as `letters`, when not all of it is read."""
    out = {}
    for form in sorted({r.form for r in rows if r.chart == "A"} & SCORED):
        own = [r for r in rows if r.chart == "A" and r.form == form]
        is_size = lambda r: not r.why.startswith("letters lost")  # noqa: E731
        n = collections.Counter(r.state if is_size(r) else "letters" for r in own)
        silent = sum(r.state in ("wrong", "invented") and not r.marked and is_size(r) for r in own)
        states = ", ".join(f"{n[s]} {s}" for s in ("right", "marked", "missed", "letters", "wrong", "invented"))
        out[f"A/{form}/*"] = f"{states}; {silent} wrong or invented without a mark"
    return out


def small(states):
    """Forms that the reader can not read at all have one row for each form, and not one for each text."""
    out, forms = {}, collections.defaultdict(set)
    for name, state in states.items():
        parts = name.split("/")
        if parts[0] == "A" and parts[1] in FORMS:
            forms[parts[1]].add(state)
    for name, state in states.items():
        form = name.split("/")[1]
        if name.startswith("A/") and form in forms and len(forms[form]) == 1:
            out[f"A/{form}/*"] = state
        elif state != "right":
            out[name] = state
    return out


def against(known, now):
    """What is not as the list says, in one line each."""
    out = [f"{name}: now {now.get(name, 'right')}, and the list says {is_['is']}" for name, is_ in known.items() if now.get(name, "right") != is_["is"]]
    out += [f"{name}: {state}, and it is not on the list" for name, state in now.items() if name not in known]
    return out + [f"{name}: the list gives no reason" for name, is_ in known.items() if not is_.get("why")]


def main():
    ask = argparse.ArgumentParser(description="Reads the charts with the importer's reader and compares.")
    ask.add_argument("--all", action="store_true")
    ask.add_argument("--write", action="store_true")
    ask.add_argument("--table")
    ask.add_argument("--json")
    ask.add_argument("--reader", default=str(HERE.parents[1] / "target/release/examples"), help="the folder with the programs read and sizes")
    ask.add_argument("--only", help="A or B, or forms of A as in 'A/text,A/no table', so that jobs of the CI share the work")
    options = ask.parse_args()
    load()
    reader, start = pathlib.Path(options.reader), time.monotonic()
    if not any((reader / f"sizes{end}").exists() for end in ("", ".exe")):
        ask.error(f"{reader} has no reader. Build it: cargo build --release --package pdf2sc-reader --example read --example sizes")
    only = set(options.only.split(",")) if options.only else None
    if only and (only - {"A", "B", *(f"A/{form}" for form in FORMS)} or options.write):
        ask.error("--only takes A, B or forms of A as in 'A/text,A/no table', and does not go with --write")
    wanted = lambda kind, form: only is None or kind in only or f"{kind}/{form}" in only  # noqa: E731
    whats = [w for w in charts(options.all) if wanted(w[0], w[2] if w[0] == "A" else "")]
    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ProcessPoolExecutor(WORKERS) as pool:
        rows = [r for some in pool.map(read_one, whats, [folder] * len(whats), [reader] * len(whats)) for r in some]
    words = tables(rows)
    if options.table:
        pathlib.Path(options.table).write_text(words, encoding="utf-8")
    if options.json:
        pathlib.Path(options.json).write_text(json.dumps([r._asdict() for r in rows], ensure_ascii=False), encoding="utf-8")
    print(words)
    print(f"{len(whats)} charts, {len(rows)} rows, in {time.monotonic() - start:.0f} s", flush=True)
    now, part = {**small(names([r for r in rows if r.form not in SCORED])), **scores(rows)}, "all" if options.all else "small"
    lists = {name: json.loads(path.read_text(encoding="utf-8")) if path.exists() else {} for name, path in KNOWN.items()}
    known = {name: said_ for name, said_ in lists[part].items() if wanted(name[0], form_of(name))}
    if options.write:
        reasons = {name: said_["why"] for some in lists.values() for name, said_ in some.items()}
        KNOWN[part].write_text(in_rows({name: {"is": state, "why": reasons.get(name, "")} for name, state in now.items()}), encoding="utf-8")
        return
    worse = against(known, now)
    sys.exit("\n".join(["", *worse, "", f"Repaired or worse? Then change tests/charts/{KNOWN[part].name}: python3 -I tests/charts/run.py{' --all' * options.all} --write"]) if worse else 0)


def form_of(name):
    """The form of the chart that a name of the list belongs to: names() leaves it out for plain text."""
    parts = name.split("/")
    return parts[1] if len(parts) > 2 and parts[1] in FORMS else "text"


def in_rows(some):
    """A list with one line for each name."""
    return "{\n" + ",\n".join(f" {json.dumps(n, ensure_ascii=False)}: {json.dumps(v, ensure_ascii=False)}" for n, v in some.items()) + "\n}\n"


if __name__ == "__main__":
    main()
