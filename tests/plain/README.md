# Home drawings: the simplest parts that a person at home draws

A person at home draws a plate with a hole, in a drawing program or a script, and writes the sizes as people do: `1"`, `1/4`, `6mm HOLE`, no unit, no scale, no place for a hole that sits in the middle. Such a sheet has to become a part ([#301](https://github.com/mkinney/pdf2sc/issues/301)). What was decided, and why: [301-plain-parts.md](../../docs/decisions/301-plain-parts.md).

**All of it is made up:** parts, sizes and layouts. Nothing is traced or copied from a drawing.

## The seven sheets

[seven/](seven) holds one plate, 1 x 1 x 1/4 inch with a hole of 6 mm in its middle, drawn in seven ways, and two more whose hole is not in the middle. They are an example of a home drawing. A small script with a PDF library drew them; the library is not ours, so the script is not here.

| Sheet | What it says | What has to come |
|---|---|---|
| `a` | `1"`, `1"`, `1/4"`, `Ø6mm THRU`, SCALE 2:1 | the plate, marked: no size says where the hole is |
| `b` | `1.00`, `1.00`, `.25`, `Ø6 mm THRU`, DIMENSIONS IN INCHES EXCEPT AS NOTED | the same |
| `c` | `6mm HOLE` without Ø and without a scale | the same; no word says how deep the hole is |
| `d` | `1`, `1`, `1/4`, `Ø6 THRU`, SCALE 2:1 and no unit | the same; the lines say that 1 is an inch and 6 is mm |
| `e` | `1 in`, `DRILL 6MM THRU` | the same |
| `f` | `25.4`, `25.4`, `1/4"`, `Ø6 THRU`, DIMENSIONS IN MM | the same |
| `g` | `1`, `1`, `1/4`, `6mm`, no unit and no scale | the same; the hole of 6 mm gives the scale, and then 1 is an inch |
| `h`, `i` | as `a` and `b`, the hole beside the middle, and no size says where | the plate with the hole where it is drawn: its place is measured from the lines, whose scale two witnesses give, and marked. **Never the hole in the middle** |

[seven/truth.json](seven/truth.json) has the part of each: volume (3917.224 mm3), box, middle of mass and the hole, by school arithmetic. [test_plain.py](../../plugin/importer/ci/test_plain.py) opens the sheets with SolidCraft and compares the part with it, by [the judge of the made-up sheets](../sheets/judge.py). [plain_tests.rs](../../plugin/importer/src/plain_tests.rs) does the same without SolidCraft, by volume and box.

To see why a sheet stops:

```sh
PLAIN_SHEETS=tests/plain/seven cargo test -p pdf2sc-importer what_a_folder -- --ignored --nocapture
```

## The family

[make.py](make.py) draws 208 sheets of 13 simple parts, 16 looks of each, by a seed: a plate with one hole, with two and with four holes, a spacer, a washer, a disc, a bar with holes along its middle, an L bracket, a block with a tapped hole, a pin with a step, a plate with rounded corners, a plate with a slot and a plate with a counterbored hole ([parts.py](parts.py), [more_parts.py](more_parts.py)). [draw.py](draw.py) writes the PDF itself, with no package. The same part and seed give the same bytes, so no sheet is stored.

The seed chooses what people choose: one, two or three views; inch, mm, both, mixed or no unit; `1/4`, `.25`, `0.25`, `1/4"`, `6mm`, `6 mm`, `M6`, `1/4-20`; with or without Ø, a scale, a title and centre lines; HOLE, DRILL, THRU, THICK, `1/4 PLATE`, `1/4 THK` on a sheet of one view; a hole in the middle with or without a size for its place. Some sheets of one view say nothing about the thickness: they must be asked about, and a part from one of them counts as wrong.

```sh
python3 -I tests/plain/make.py --list
python3 -I tests/plain/make.py <folder>            # all sheets, each with its .truth.json
python3 -I tests/plain/make.py <folder> plate 7    # one sheet
python3 plugin/importer/ci/test_family.py <package folder> <empty folder>
```

[test_family.py](../../plugin/importer/ci/test_family.py) opens each sheet with SolidCraft and judges the part by [the judge of the made-up sheets](../sheets/judge.py), which shares no code with the reader. Each sheet is right, right and marked ("check this"), asked (no part, and the reason), wrong and marked, or WRONG WITHOUT A MARK. The last one always fails. [known.json](known.json) lists the sheets that give no part today, with what the report says first. The test fails when a sheet does worse than the list says, and also when it does better: then its row goes, in the same pull request.

| Part | a part in `main` | a part after | right | marked | asked | wrong, marked | WRONG WITHOUT A MARK |
|---|---|---|---|---|---|---|---|
| plate | 3 | 12 | 0 | 12 | 4 | 0 | 0 |
| two-holes | 4 | 15 | 1 | 14 | 1 | 0 | 0 |
| four-holes | 2 | 12 | 0 | 12 | 4 | 0 | 0 |
| spacer | 7 | 14 | 5 | 9 | 2 | 0 | 0 |
| washer | 7 | 14 | 2 | 12 | 2 | 0 | 0 |
| disc | 4 | 14 | 0 | 14 | 2 | 0 | 0 |
| bar | 3 | 11 | 0 | 11 | 5 | 0 | 0 |
| bracket | 6 | 14 | 0 | 14 | 2 | 0 | 0 |
| tapped | 4 | 10 | 0 | 10 | 6 | 0 | 0 |
| pin | 15 | 16 | 0 | 16 | 0 | 0 | 0 |
| rounded | 4 | 14 | 0 | 14 | 2 | 0 | 0 |
| slot | 10 | 14 | 0 | 14 | 2 | 0 | 0 |
| cbore | 0 | 12 | 0 | 12 | 4 | 0 | 0 |
| **all** | **69** | **172** | **8** | **164** | **36** | **0** | **0** |

"In `main`" is the importer of `main` after [#262](https://github.com/mkinney/pdf2sc/pull/262), "after" is with the rules of [the decision](../../docs/decisions/301-plain-parts.md), both with SolidCraft 0.76.0 on the same sheets. In `main`, 1 is right, 68 are right and marked, 136 ask, and 3 give a wrong part with a mark. Each of the 8 sheets of one view that say nothing about their thickness asks. What still asks most: the thickness of a part of one view (10, of which 8 do not say it), a size that was not found (5), a side that no view shows (4), the projection (4), sizes that make another shape than the drawing (3), signs for mm and for inches that do not agree (3). Three counterbores with mm and inches in their note give their part since [#418](https://github.com/mkinney/pdf2sc/issues/418).
