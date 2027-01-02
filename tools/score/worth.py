"""What is each slice worth (#301)? Whole sheets go through the program of today, as they are and with the true answer of one slice, or of
two, put in its place (src/truth.rs). Counted is how many more PARTS come out right. A part is right when it has the box, the volume, the
middle of mass and the holes of the truth; it may stand another way, but not be the mirror image. The ways to stand, and what makes
two holes the same, are those of slices/10-features/sheets/judge.py. Original code, no packages.
"""

import concurrent.futures
import importlib.util
import itertools
import json
import pathlib
import subprocess
import tempfile

import mix

spec = importlib.util.spec_from_file_location("holes_judge", mix.ROOT / "slices" / "10-features" / "sheets" / "judge.py")
holes_judge = importlib.util.module_from_spec(spec)
spec.loader.exec_module(holes_judge)

# Slice 12 is not here: no report makes another part.
SLICES = ("1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "10b", "11")
BEST = 5  # so many of the best are tried in pairs
BOX, MASS, VOLUME = 0.1, 0.05, 1e-3  # mm, mm, share: the volume of the program is counted along many lines


def holes_of(made):
    """The round cuts of the program, as (diameter, one end, the other end)."""
    rounds = [(h["axis"], h["at"], h["wide"], *h["reach"]) for h in made["holes"]]
    return [(d, holes_judge.point(axis, at, a), holes_judge.point(axis, at, b)) for axis, at, d, a, b in holes_judge.stacks(rounds)]


def is_the_part(made, truth):
    if abs(made["volume"] / truth["volume_mm3"] - 1) > VOLUME:
        return False
    found, long = holes_of(made), truth["box_mm"]
    for order, signs in holes_judge.turns():
        turn = lambda p: [s * p[k] + (0 if s > 0 else long[k]) for k, s in zip(order, signs)]
        if not holes_judge.close([long[k] for k in order], made["long"], BOX) or not holes_judge.close(turn(truth["center_of_mass_mm"]), made["middle"], MASS):
            continue
        right = [(h["diameter"], turn(h["from"]), turn(h["to"])) for h in truth["holes_mm"]]
        # A bore of a turned part belongs to its outline, and the program has it in no list: the volume speaks for it.
        in_outline = lambda h: made["kind"] == "turned" and all(abs(p - n / 2) < BOX for a, b, p, n in zip(h[1], h[2], h[1], made["long"]) if abs(a - b) < BOX)
        if all(in_outline(r) or any(holes_judge.same_hole(r, f, True) for f in found) for r in right) and all(
                any(holes_judge.same_hole(r, f, True) for r in right) for f in found):
            return True
    return False


def state(end, truth):
    """How a sheet ended: one of the five columns."""
    if "rule" in end:
        return "asked"
    is_right, marked = is_the_part(end, truth), end["check"] or bool(end["asked"])
    return ("right, marked" if marked else "right") if is_right else ("wrong, marked" if marked else "WRONG WITHOUT A MARK")


def sheets(folder, only=""):
    """{name: its PDF, its truth and its plain twins} of the mix."""
    jobs = [(row, folder) for row in mix.names() if only in row[0]]
    with concurrent.futures.ProcessPoolExecutor() as many:
        return dict(many.map(mix.one, jobs, chunksize=8))


def run(tool, all_sheets, choices):
    """{name: [ends of each choice]}"""
    lines = [json.dumps({"name": n, "with": choices, **sheet}) for n, sheet in all_sheets.items()]
    done = subprocess.run([tool, "sheets"], input="\n".join(lines), stdout=subprocess.PIPE, text=True, check=True)
    rows = [json.loads(line) for line in done.stdout.splitlines()]
    if bad := [r for r in rows if "fault" in r]:
        raise SystemExit(f"{len(bad)} sheets broke: {bad[0]}")
    return {r["name"]: r["ends"] for r in rows}


class Worth:
    """The sheets of today, and with the true answers. `right[choice]`: the names of the sheets with the right part."""

    def __init__(self, tool, all_sheets):
        self.tool, self.sheets, self.right, self.ends = tool, all_sheets, {}, {}
        self.add([()])
        self.today = {n: state(ends[0], all_sheets[n]["truth"]) for n, ends in self.ends[()].items()}

    def add(self, choices):
        ends = run(self.tool, self.sheets, [list(c) for c in choices])
        for i, choice in enumerate(choices):
            self.ends[choice] = {n: e[i] for n, e in ends.items()}
            good = lambda n: any("rule" not in end and is_the_part(end, self.sheets[n]["truth"]) for end in self.ends[choice][n])
            self.right[choice] = {n for n in self.sheets if good(n)}

    def gained(self, choice):
        """More parts than today. What is right today stays right: the truth of a slice can not take a part away."""
        known = set().union(*(self.right[c] for r in range(len(choice) + 1) for c in itertools.combinations(choice, r) if c in self.right))
        return len(known - self.right[()])

    def lost(self, choice):
        return len(self.right[()] - self.right[choice])


def measure(tool, only=""):
    """(Worth, {slice: gained}, {pair: gained})"""
    with tempfile.TemporaryDirectory() as folder:
        found = Worth(tool, sheets(folder, only))
        found.add([(s,) for s in SLICES])
        alone = {s: found.gained((s,)) for s in SLICES}
        best = sorted(SLICES, key=lambda s: -alone[s])[:BEST]
        pairs = list(itertools.combinations(sorted(best, key=SLICES.index), 2))
        found.add(pairs)
        return found, alone, {p: found.gained(p) for p in pairs}
