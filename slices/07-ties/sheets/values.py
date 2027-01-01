"""What does one value measure (#525, kind B)? The tool of slices 6 to 8 is asked about one value with only the lines that hang on it.

    python3 -I slices/07-ties/sheets/values.py PICKED LINES ANSWERS --a A.tsv ... --b B.tsv ...

judges cases of real drawings and prints counts only. PICKED and LINES: see `values_eye.py`. A and B are two readings, each by somebody
who did not see the other (`number answer letters`, see `values_cut.py`); where they differ there is no test. ANSWERS gets each case
with its verdict: for private drawings it is as private as they are. The made-up cases are in `values_made.py`, their test in
`test_values.py`.

The verdicts are those of `judge.py`. One size alone cannot prove the scale of its view, so each case is told the true one, as the title
block of a sheet does. Original code, no packages.
"""

import argparse
import collections
import concurrent.futures
import pathlib
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
import judge  # noqa: E402
import values_cut  # noqa: E402

TOOL = HERE.parent / "target" / "release" / "examples" / "ties"
VERDICTS = ("right", "right, marked", "asked", "wrong, marked", "WRONG")
MEASURED = ("line", "round", "edge", "angle", "zero")  # the answers that are a test


def asked(texts):
    """What the tool says to each case."""
    def one(job):
        path, text = job
        path.write_text(text, encoding="utf-8")
        done = subprocess.run([str(TOOL), str(path)], capture_output=True, text=True, encoding="utf-8", check=False)
        if done.returncode:
            raise RuntimeError(f"{path.name}: {done.stderr.strip()}")
        return judge.read(done.stdout)

    with tempfile.TemporaryDirectory() as folder, concurrent.futures.ThreadPoolExecutor(4) as pool:
        return list(pool.map(one, [(pathlib.Path(folder) / f"{n}.txt", text) for n, text in enumerate(texts)]))


def verdict(tie, places, is_right):
    """One of VERDICTS for one number."""
    marked = tie["doubts"]
    if tie["place"] is None:
        return "asked" if marked else "WRONG"  # no place, and no word about it
    if is_right(places[tie["place"]]):
        return "right, marked" if marked else "right"
    return "wrong, marked" if marked else "WRONG"


def worst(verdicts):
    return max(verdicts, key=VERDICTS.index)


def table(rows, names, head):
    """Markdown: a line for each name, from (name, verdict)."""
    yield f"| {head} | " + " | ".join(VERDICTS) + " | of |"
    yield "|---|" + "---|" * (len(VERDICTS) + 1)
    for name in (*names, "all"):
        made = collections.Counter(v for n, v in rows if name in (n, "all"))
        yield f"| {name} | " + " | ".join(f"{made[v]:,}" for v in VERDICTS) + f" | {sum(made.values()):,} |"


def readings(paths):
    import values_eye  # noqa: PLC0415  it has the table, and needs Pillow
    return {int(r["number"]): (r["answer"].strip(), r["letters"].strip(" -")) for path in paths for r in values_eye.table_of(path)}


def same(a, b):
    """Do two readings say the same? The order of two arrows says nothing."""
    return a[0] == b[0] and (a[0] == "zero" or sorted(a[1]) == sorted(b[1]))


def main():
    import values_eye  # noqa: PLC0415
    arg = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    for name in ("picked", "lines", "answers"):
        arg.add_argument(name, type=pathlib.Path)
    arg.add_argument("--a", nargs="+", required=True, type=pathlib.Path)
    arg.add_argument("--b", nargs="+", required=True, type=pathlib.Path)
    given = arg.parse_args()
    a, b = readings(given.a), readings(given.b)
    ink = {r["sheet"]: r["ink"] for r in values_eye.table_of(given.lines)}
    left, cases, texts = collections.Counter(), [], []
    for n, row in enumerate(values_eye.table_of(given.picked)):
        if n not in a or n not in b or not same(a[n], b[n]):
            left["read in two ways"] += 1
            continue
        answer, letters = a[n]
        box = [float(x) for x in row["place"].split(",")]
        page = values_cut.Page(ink[row["sheet"]])
        heads = values_eye.heads_of(page, box, float(row["cap"]) / 100)
        need = {"line": (2,), "angle": (2,), "round": (1, 2), "edge": (1,), "zero": (0, 1)}.get(answer)
        if need is None or len(letters) not in need or any(c not in heads for c in letters):
            left[answer if need is None else "letters that are not there"] += 1
            continue
        tips = [heads[c] for c in letters]
        cases.append((n, row, answer, letters, [h[0] for h in tips]))
        texts.append(values_cut.case(page, answer, tips, box, float(row["turned"]), row["says"]))
    rows = []
    with open(given.answers, "w", encoding="utf-8") as file:
        file.write("number\tkind\tanswer\ttips\tverdict\tdoubts\n")
        for (n, row, answer, letters, tips), got in zip(cases, asked(texts)):
            tie = got["ties"][0]
            said = verdict(tie, got["places"], lambda place: values_cut.is_right(answer, tips, place, values_cut.sort_of(row["says"])[0]))
            rows.append((answer, said))
            file.write(f"{n}\t{row['kind']}\t{answer}\t{letters}\t{said}\t{','.join(tie['doubts'])}\n")
    print("\n".join(table(rows, MEASURED, "measured at")))
    print("\nno test: " + ", ".join(f"{why} {n}" for why, n in left.most_common()))


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
