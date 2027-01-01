"""What is left of the drawing beside the letters (#309), for compare.py: a reader of letters that takes the ink of a hole or a line for
a sign loses it, and no count of texts shows that.

`--drawn`: each round and each line without dashes that the pen of tests/sheets drew is looked for in the answer. A hole is FOUND when
a whole round lies there with this middle and radius; a line, when nine tenths of it are covered. NO HOLE: a round where none was
drawn, such as a 0 that was left in the drawing. MARKED, NO TEXT: a number with a doubt where no text stands.
`--parts`: the same pictures through the importer in SolidCraft, judged by tests/sheets/judge.py as the made-up sheets are. The
states are explained in tests/sheets/README.md.
It shares no code with a reader. Original code, no packages.
"""

import concurrent.futures
import json
import math
import os
import pathlib
import queue
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parents[3]
COLUMNS = ("pictures", "refused", "holes", "found", "no hole", "lines", "lines found", "marked, no text")
STATES = ("right", "asked", "marked", "question", "wrong, marked", "wrong")
WORKERS = int(os.environ.get("WORKERS", "4"))


def looks_like_signs(s, words):
    """Two numbers more on the sheet, larger than its others, as the picture reader is not made for that and leaves them to the second
    one: a small hole stands beside the one, like a 0, and an edge beside the other, like a 1. False when there is no room."""
    from asides import free
    from paper import CAP
    from styles import Luck
    luck, size, high = Luck(f"{words}/beside"), 2.3 * s.size, 2.3 * s.size * CAP
    up = lambda b: (b[0], s.height - b[3], b[2], s.height - b[1])
    taken = [up(o["box"]) for kind in ("views", "sizes", "others") for o in s.labels[kind] if o.get("kind") != "frame"]
    room = (40, 40, s.width - 40, s.height - 40)
    for number, is_hole in (("15", True), ("70", False)):
        long = s.wide(number, size)
        at = free((0, 0, long + 1.5 * high, high), taken, room, luck)
        if not at:
            return False
        x, y = at
        s.is_other("note", s.put(x, y, number, size), number)
        if is_hole:
            s.ring(x + long + 0.65 * high, y + high / 2, 0.35 * high, 1.0)
        else:
            s.line(x + long + 0.3 * high, y + 0.1 * high, x + long + 0.3 * high, y + 0.9 * high, 1.0)
        taken.append((x, y, x + long + 1.5 * high, y + high))
    return True


def write(make, folder, part, style, seed, beside=False):
    """The sheet as make.write has it, and beside it `.drawn.json`: its rounds and its lines, in the points of the labels. `beside`:
    with a hole and an edge that look like signs. None when the sheet has no room for them."""
    from paper import Paper
    ring, line = Paper.ring, Paper.line

    def kept(s, what, *numbers):
        s.__dict__.setdefault("drawn", {"rounds": [], "lines": []})[what].append(numbers)

    def ring_too(s, x, y, r, width, dash="", start=0, end=360):
        if not dash and end - start >= 360:
            kept(s, "rounds", *s.shown(x, y), r)
        ring(s, x, y, r, width, dash, start, end)

    def line_too(s, x1, y1, x2, y2, width=0.35, dash=""):
        if not dash:
            kept(s, "lines", *s.shown(x1, y1), *s.shown(x2, y2))
        line(s, x1, y1, x2, y2, width, dash)

    Paper.ring, Paper.line = ring_too, line_too
    try:
        s, truth = make.sheet(part, style, seed)
        if beside and not looks_like_signs(s, f"{part}/{style}/{seed}"):
            return None
    finally:
        Paper.ring, Paper.line = ring, line
    path = make.save(folder, f"{part}-{style}-{seed}", s, truth, f"{part}/{style}/{seed}/picture")
    path.with_suffix(".drawn.json").write_text(json.dumps(s.__dict__.get("drawn", {"rounds": [], "lines": []})), encoding="utf-8")
    return path


def on_picture(path, source, wide):
    """(rounds, lines) of the sheet in the pixels of the answer, whose picture is `wide` pixels wide."""
    drawn = json.loads(source.with_suffix(".drawn.json").read_text(encoding="utf-8"))
    labels = json.loads(source.with_suffix(".labels.json").read_text(encoding="utf-8"))
    own = int.from_bytes(path.read_bytes()[16:20], "big")
    if "picture" in labels:
        a, b, c, d, e, f = labels["picture"]["matrix"]
    else:
        a, b, c, d, e, f = own / labels["page"]["width"], 0, 0, own / labels["page"]["width"], 0, 0
    k = wide / own
    to = lambda x, y: ((a * x + c * y + e) * k, (b * x + d * y + f) * k)
    times = k * math.sqrt(abs(a * d - b * c))
    return [(*to(x, y), r * times) for x, y, r in drawn["rounds"]], [(*to(*n[:2]), *to(*n[2:])) for n in drawn["lines"]]


def same_round(a, b):
    room = 2 + 0.1 * a[2]
    return math.hypot(a[0] - b[0], a[1] - b[1]) <= room and abs(a[2] - b[2]) <= room


def is_covered(line, found, room=2.5, share=0.9):
    x, y, x2, y2 = line
    long = math.hypot(x2 - x, y2 - y)
    if long < 1:
        return True
    a, b = (x2 - x) / long, (y2 - y) / long
    parts = []
    for p, q, r, s in found:
        if abs(b * (p - x) - a * (q - y)) <= room and abs(b * (r - x) - a * (s - y)) <= room:
            ends = sorted((a * (p - x) + b * (q - y), a * (r - x) + b * (s - y)))
            parts.append((max(0, ends[0] - room), min(long, ends[1] + room)))
    sofar = covered = 0
    for low, high in sorted(parts):
        if high > max(low, sofar):
            covered += high - max(low, sofar)
            sofar = high
    return covered >= share * long


def counted(sheets, answers, fitted, numbers, over):
    """{(set,): {what: how many}}. The last three are those of compare.py."""
    table = {}
    for path, truth, group, source in sheets:
        row, got = table.setdefault((group,), dict.fromkeys(COLUMNS, 0)), answers[str(path)]
        row["pictures"] += 1
        if "shut" in got or got["today"]["refused"]:
            row["refused"] += 1
            continue
        rounds, lines = on_picture(path, source, got["wide"])
        rounds = [r for k, r in enumerate(rounds) if not any(same_round(r, o) for o in rounds[:k])]
        row["holes"] += len(rounds)
        row["found"] += sum(any(same_round(r, f) for f in got["rounds"]) for r in rounds)
        row["no hole"] += sum(not any(same_round(r, f) for r in rounds) for f in got["rounds"])
        row["lines"] += len(lines)
        row["lines found"] += sum(is_covered(one, got["lines"]) for one in lines)
        there = [t["box"] for t in fitted(path, truth, got)]
        marked = (t for t in got["today"]["texts"] if numbers(t["text"]) and (t["doubts"] or "\ufffd" in t["text"]))
        row["marked, no text"] += sum(not any(over(box, t["box"]) > 0.1 for box in there) for t in marked)
    return table


def parts(sheets, package, out):
    """{(set,): {state: how many}}: each picture opened with SolidCraft, as test_styles.py opens a sheet."""
    sys.path[:0] = [str(ROOT / "plugin/importer/ci"), str(ROOT / "tests/sheets")]
    import test_styles
    from styles import Luck, looks
    scratch = pathlib.Path(out).resolve() / "solidcraft"
    shutil.rmtree(scratch, ignore_errors=True)
    hosts = queue.SimpleQueue()
    for k in range(WORKERS):
        hosts.put(test_styles.ready("solidcraft-cli", pathlib.Path(package).resolve(), scratch / f"host-{k}"))

    def tried(sheet):
        path, _, group, source = sheet
        truth = path.with_suffix(".truth.json")
        if path.stem != source.stem:
            shutil.copyfile(source.with_suffix(".truth.json"), truth)
        made = json.loads(source.with_suffix(".labels.json").read_text(encoding="utf-8"))["made"]
        host = hosts.get()
        try:
            named = looks(made["style"], Luck(f"{made['part']}/{made['style']}/{made['seed']}"))["names_unit"]
            return group, path.name, *test_styles.one(host, path.resolve(), named)
        finally:
            hosts.put(host)

    table = {}
    with concurrent.futures.ThreadPoolExecutor(WORKERS) as pool:
        for group, name, now, why in pool.map(tried, sheets):
            table.setdefault((group,), dict.fromkeys(STATES, 0))[now] += 1
            print(f"{name}: {now}. {why}", file=sys.stderr)
    return table
