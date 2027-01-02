"""Tests of ahead.py and rust_uses.py with a made-up crate, and of the list of this repository."""
import pathlib, subprocess, tempfile

import ahead, one_slice, rust_uses

BASE = {
    "reader/Cargo.toml": '[package]\nname = "a-reader"\n',
    "reader/src/lib.rs": "pub mod sizes;\n",
    "reader/src/sizes/mod.rs": "mod early;\nmod late;\nmod later;\npub use late::Shown;\n",
    "reader/src/sizes/early.rs": "use super::late::{Tie, tie};\npub fn first(t: &Tie) { tie(t); tie(t) }\n",
    "reader/src/sizes/late.rs": "use super::early::first;\npub struct Tie;\npub struct Shown;\npub fn tie(_: &Tie) {}\n"
    "impl Tie {\n    pub fn knot(&self) {}\n    pub fn len(&self) {}\n}\n",
    "reader/src/sizes/later.rs": "pub const FAR: f64 = 1.0;\npub fn far() {}\n",
    # The list as before #393; test_the_new_list has it as it is now.
    "slices/today.txt": "1 reader/src: lib.rs\n3 reader/src/sizes: early.rs\n7 reader/src/sizes: late.rs\n"
    "8 reader/src/sizes: later.rs\nroad reader/src/sizes: mod.rs\n",
    "slices/ahead.txt": "reader/src/sizes/early.rs reader/src/sizes/late.rs 2\n",
}
EARLY, LATE, LATER = (f"reader/src/sizes/{name}.rs" for name in ("early", "late", "later"))


def made(folder, changes=()):
    folder = pathlib.Path(folder)
    for name, text in {**BASE, **dict(changes)}.items():
        path = folder / name
        path.parent.mkdir(parents=True, exist_ok=True)
        if text is None:
            path.unlink(missing_ok=True)
        else:
            path.write_text(text, encoding="utf-8")
    return folder


def checked(changes=(), **options):
    with tempfile.TemporaryDirectory() as folder:
        return ahead.check(made(folder, changes), **options)


def items(more_code):
    """The items of later slices that early.rs uses, when it has this code too."""
    with tempfile.TemporaryDirectory() as folder:
        count = ahead.Count(made(folder, {EARLY: BASE[EARLY] + more_code}))
        return {item for found in count.pairs.values() for item in found} - {"Tie", "tie"}


def test_as_listed():
    fine, said = checked()
    assert fine and said.startswith("2 uses of a later slice, in 1 pairs of files; 3 uses between slices in all."), said


def test_a_new_use():
    fine, said = checked({EARLY: BASE[EARLY] + "fn more() {\n    super::later::far()\n}\n"})
    assert not fine and f"{EARLY} (slice 3) uses {LATER} (slice 8), a later one: a new pair" in said, said
    assert f"{EARLY}:4: far" in said and "hand the fact on" in said and "move the function" in said
    # The same pair with one item more.
    fine, said = checked({EARLY: BASE[EARLY] + "fn more(_: super::late::Shown) {}\n"})
    assert not fine and "the list has 2, the code 3" in said, said


def test_what_is_a_use():
    for code, item in {
        "use super::later::FAR;": "FAR",
        "use super::{later::{self, far as f}, late};": "far",
        "use super::later;\nfn g() { later::far() }": "far",
        "fn g() { crate::sizes::later::far() }": "far",
        "fn g() { let x = crate::sizes::later::FAR; }": "FAR",
        "use super::Shown;": "Shown",  # handed on by mod.rs, and it stands in late.rs
        "pub use super::later::far;": "far",
        "use super::later::*;": "*",
        "fn g(t: &super::late::Tie) { t.knot() }": ".knot()",
        "#[cfg(feature = \"x\")]\nfn g() { super::later::far() }": "far",
    }.items():
        assert items(code + "\n") == {item}, code


def test_what_is_no_use():
    for code in (
        "// super::later::far()\n/* use super::later::far; */\n/// See super::later::FAR.",
        'const A: &str = "super::later::far()";\nconst B: &str = r#"a " use super::later::far;"#;',
        "fn g(x: &[u8]) { x.len(); }",  # the standard library has it too
        "#[cfg(test)]\nmod tests {\n    use super::super::later::far;\n    #[test]\n    fn t() { far() }\n}",
        "#[cfg(test)]\nuse super::later::far;",
        "use std::later::far;\nfn later() {}",
    ):
        assert items(code + "\n") == set(), code
    # What follows a test, a letter or a lifetime is still read.
    for before in ("#[cfg(test)]\nmod tests { fn t() { let a = [1; 2]; } }", "const A: char = '\"';", "fn a<'a>(x: &'a str) {}"):
        assert items(before + "\nuse super::later::far;\n") == {"far"}, before


def test_a_test_file_is_free():
    with_tests = {
        LATE: BASE[LATE],
        EARLY: BASE[EARLY] + "#[cfg(test)]\nmod early_tests;\n",
        "reader/src/sizes/early/early_tests.rs": "use crate::sizes::later::far;\n",
        "reader/tests/whole.rs": "use a_reader::sizes::later::far;\n",
    }
    assert checked(with_tests)[0]


def test_the_road_is_apart():
    road = "use later::far;\npub struct Size;\nfn all() { far(); early::first(todo!()) }\n"
    fine, said = checked({"reader/src/sizes/mod.rs": BASE["reader/src/sizes/mod.rs"] + road, EARLY: BASE[EARLY] + "use super::Size;\n"})
    assert fine and "1 uses of the shared road by a slice, 3 of a slice by the road" in said, said


def test_a_use_went():
    less = {EARLY: "use super::late::Tie;\npub fn first(_: &Tie) {}\n"}
    fine, said = checked(less)
    assert not fine and "the list has 2, the code 1" in said and "--write" in said, said
    with tempfile.TemporaryDirectory() as folder:
        folder = made(folder, less)
        assert ahead.check(folder, write=True)[0] and ahead.check(folder)[0]
        assert ahead.read((folder / ahead.LIST).read_text(encoding="utf-8")) == {(EARLY, LATE): (1, None)}


def test_write_never_adds():
    code = {EARLY: BASE[EARLY] + "use super::later::far;\nuse super::late::Shown;\n"}
    with tempfile.TemporaryDirectory() as folder:
        folder = made(folder, code)
        fine, said = ahead.check(folder, write=True)
        assert not fine and "a new pair" in said and "the list has 2, the code 3" in said, said
        assert ahead.read((folder / ahead.LIST).read_text(encoding="utf-8")) == {(EARLY, LATE): (2, None)}


def test_a_renamed_file():
    new = "reader/src/sizes/first.rs"
    lists = "mod first;\nmod late;\nmod later;\n"
    moved = {EARLY: None, new: BASE[EARLY], "reader/src/sizes/mod.rs": lists, LATE: BASE[LATE].replace("early", "first")}
    # The lists do not know it: red, and it says what to do. Else its uses would get lost.
    fine, said = checked(moved)
    assert not fine and "slices/today.tsv names and that are gone" in said and EARLY in said, said
    moved["slices/today.txt"] = BASE["slices/today.txt"].replace("early.rs", "first.rs")
    fine, said = checked(moved)
    assert not fine and f"{EARLY} is gone. Renamed?" in said, said
    moved[ahead.LIST] = BASE[ahead.LIST].replace("early.rs", "first.rs")
    assert checked(moved)[0]


def test_a_file_of_no_slice():
    """It is named, also in a folder of its own: else nobody knows that its uses are not counted."""
    new = "reader/src/sizes/new"
    lists = {"reader/src/sizes/mod.rs": BASE["reader/src/sizes/mod.rs"] + "mod new;\n", f"{new}/mod.rs": "mod part;\n", f"{new}/part.rs": ""}
    fine, said = checked(lists)
    assert fine and f"missing in slices/today.tsv:\n    {new}/mod.rs <slice>\n    {new}/part.rs <slice>" in said, said


def test_the_new_list():
    old = BASE["slices/today.txt"]
    new = one_slice.written(one_slice.read(old)[0])
    assert checked({"slices/today.txt": None, "slices/today.tsv": new}) == checked()
    # A merge that kept the list of a branch beside the new one: what only the branch names counts too.
    assert checked({"slices/today.tsv": new.replace(f"{EARLY}\t3\n", "")}) == checked()


def test_reasons():
    old = {(EARLY, LATE): (2, None), (EARLY, LATER): (1, "why")}
    assert not ahead.without_reason({(EARLY, LATE): (1, None), (EARLY, LATER): (1, "why")}, old)
    assert ahead.without_reason({(EARLY, LATE): (3, None)}, old) and not ahead.without_reason({(EARLY, LATE): (3, "x")}, old)
    # An old reason is none for one more use.
    assert ahead.without_reason({(EARLY, LATER): (2, "why")}, old)
    assert ahead.without_reason({(LATE, LATER): (1, None)}, old)


def test_against_a_commit():
    with tempfile.TemporaryDirectory() as folder:
        folder = made(folder)

        def git(*args):
            who = ["-c", "user.name=t", "-c", "user.email=t@example.org", "-c", "commit.gpgsign=false"]
            subprocess.run(["git", *who, *args], cwd=folder, check=True, capture_output=True)

        git("init", "-q")
        git("add", "reader", "slices/today.txt")
        git("commit", "-qm", "no list yet")
        assert ahead.check(folder, "HEAD")[0]
        git("add", ".")
        git("commit", "-qm", "the list")
        (folder / EARLY).write_text(BASE[EARLY] + "use super::later::far;\n", encoding="utf-8")
        by_hand = BASE[ahead.LIST] + f"{EARLY} {LATER} 1"
        (folder / ahead.LIST).write_text(by_hand + "\n", encoding="utf-8")
        fine, said = ahead.check(folder, "HEAD")
        assert not fine and "does not say why" in said, said
        (folder / ahead.LIST).write_text(by_hand + "  # far moves with #1\n", encoding="utf-8")
        assert ahead.check(folder, "HEAD")[0]


def test_read():
    rows = {(EARLY, LATE): (2, None), (EARLY, LATER): (1, "a reason # with a sign")}
    assert ahead.read(ahead.written(rows)) == rows
    for bad in (f"{EARLY} {LATE}", f"{EARLY} {LATE} 0", f"{EARLY} {LATE} 2 no sign", BASE[ahead.LIST] * 2):
        try:
            ahead.read(bad)
        except ValueError:
            continue
        raise AssertionError(bad)


def test_leaves():
    found = rust_uses.leaves("a::{self, b::{c as d, self}, e}")
    assert found == [(["a"], "a"), (["a", "b", "c"], "d"), (["a", "b"], "b"), (["a", "e"], "e")], found


def test_today():
    """Each file of a slice is reached from its crate, but for those that only tests have. Else its uses would not be seen."""
    count = ahead.Count(one_slice.ROOT)
    lost = [p for p in count.slices if p.endswith(".rs") and "/tests/" not in p and p not in count.files]
    assert lost == ["plugin/importer/src/all_outputs.rs", "reader/src/scan/looks.rs", "reader/src/scan/tips.rs"], lost


if __name__ == "__main__":
    for name, test in list(globals().items()):
        if name.startswith("test_"):
            test()
    print("test_ahead: ok")
