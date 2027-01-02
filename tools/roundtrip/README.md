# The round trip

STEP file → drawing (PDF) → reader → part → compared with the STEP file (#8). What came out: [docs/results.md](../../docs/results.md), the earlier rounds in [docs/results-details.md](../../docs/results-details.md), and the first trial with 100 parts in [docs/round-trip.md](../../docs/round-trip.md).

It needs Python 3 (no packages), Node, solidcraft-cli, git, and the built page, whose reader it takes: that needs Rust too ([web/build.sh](../../web/build.sh)). SolidCraft itself is never started.

```sh
sh web/build.sh target/web-page
python3 tools/roundtrip/library.py fetch target/library      # the FreeCAD library at one commit, 4.2 GB with git's own copy
python3 tools/roundtrip/sort.py target/library --out target/sorted
python3 tools/roundtrip/roundtrip.py --sorted target/sorted --root target/library --part work --out target/run \
  --page target/web-page
```

`--part aside` does the same with the parts that are set aside, and prints only totals. Both programs work with five at once (`--workers`), write each finished part into a journal and go on there when they are started again. A part gets three minutes for each step. A round trip that runs out of time fails and names the part numbers; it never reports a smaller successful table. A run over all parts of the library takes about an hour.

Other sources: `roundtrip.py <STEP files or folders>` takes any file, and `own_parts.py <folder>` makes 21 made-up parts, each in two sizes. Results, also those of `sort.py` and `--sorted`, are refused inside of the repository, except below `target/`. **Never commit those of private parts:** the journals name the files. The program that chose the private parts and made their tables is not here.

A journal knows by which programs, reader and SolidCraft it was made. After a change of any of them it is refused: take a new `--out`, or for another reader or builder on the same sheets a new `--as NAME`.

Tests: `test_roundtrip.py`, `test_whole.py`, `test_smooth.py`, `test_same.py`, `test_another.py`, `test_evidence.py`, `test_small_views.py`, `test_example.py`: the example of the web page, from the first press to the measured part, and `test_precision.py`: from the text on a made-up sheet to the measured part and its tolerances. `test_follows.py` and `test_parts.py` give made-up files of the page to the plugin, and compare volume and box with school arithmetic.

## The way of a part

| Step | File | What it does |
|---|---|---|
| sort | `sort.py`, `family.py` | simple or not, with the reason; the family of each part; which parts are set aside |
| look | `shape.py` | one closed body of flat faces, cylinders and cones; how it lies on the sheet; the lines of each view |
| find | `needs.py` | the places along x, y and z and the radii that need a size |
| plan | `plan.py` | which size goes into which view, each once |
| draw | `sheet.py` | scale, paper, title block, rows of sizes, PDF |
| check | `fixed.py` | do the texts on the sheet alone fix the part? If not, it is left out |
| read | `read.mjs` | the reader of the page on the PDF, and the lines by their kind: width, and whole, dashed or a chain |
| score | `score.py` | sizes read against sizes set |
| build | `linework.py`, `places.py`, `corners.py`, `windows.py`, `left_over.py`, `closed.py`, `rebuild.py`, `explain.py` | plates, stepped blocks with holes and windows, and turned parts from the reading, or "not built" with the reason |
| look again | `looks.py` | draws the built part in the views of the sheet: a line that is left over or missing, or a size that is not there, ends with "not built" and is named |
| compare | `bodies.py` | volume, box, the place of each hole, and both bodies laid on each other |
| count | `tables.py` | for parts and for families, and the causes of what went wrong |

If the part is not the same, it is built once more from the sizes as they were set. What fails then too is the builder's fault, not the reader's.

`random_parts.py <folder> 2000` makes parts by chance, as many as wanted, each from its number alone: with equal and nearly equal sizes, symmetric and not quite, with thin walls and with holes that end in other holes. `aligned_parts.py <folder> 600` makes blocks whose steps, windows, pockets and holes all lie on one coarse grid, so that their lines fall on each other. Both are for finding another part that comes out without a word. `small_parts.py <folder>` makes 40 bars whose end view is small on the sheet, down to 1 mm on the part.

"Not compared" means that SolidCraft could not measure what only one of the two bodies has. Such a part is neither the same nor another one, and stands in a column of its own.

## SolidCraft's drawings in all their looks

`look_trip.py` draws parts of our own with SolidCraft's commands, in the usual look and in each choice that its drawings have ([#554](https://github.com/mkinney/pdf2sc/issues/554)): rules of the numbers, first angle, units, ends of the lines, kinds of sizes, tolerances, fonts, line widths, paper, title block, colour. Each PDF goes through the importer with "Build it, and mark each guess", and the part is compared with the one it was drawn from.

```sh
python3 tools/roundtrip/look_trip.py <package folder pdf2sc-open> target/looks                                      # 30 parts in 38 looks
python3 tools/roundtrip/look_trip.py <package folder pdf2sc-open> target/looks --parts plain --looks usual,dot      # a plate with one hole
```

| Step | File | What it does |
|---|---|---|
| part | `look_parts.py` | a plate, a block or a turned part from its number alone, in mm or inch sizes |
| look | `sheet_look.py`, `look_sets.py` | what each look changes in SolidCraft's commands, and what a printed text then says; chains, base lines and distances from a zero |
| draw, check | `sheet.py`, `fixed.py` | as above; a sheet whose texts do not fix the part is left out and counted |
| judge | `look_trip.py`, `step_judge.py` | right, marked, wrong with a mark, WRONG without one, asked, no part, left out |
| test | `test_looks.py`, `look-known.json` | 21 sheets on each merge against the list of what is not right yet; about 300 sheets a day with looks by chance, where only a wrong part without a mark is red |

Two ends that SolidCraft does not draw, a thick slash and an open arrow of 90 degrees, are tried with `wide_ends.py <package folder> target/wide-ends`: it draws only the ends of SolidCraft's sheets anew, as CADCraft draws them, and counts the same 30 parts ([#577](https://github.com/mkinney/pdf2sc/issues/577), [#578](https://github.com/mkinney/pdf2sc/issues/578)). It is no part of CI.

With limits at each size the importer takes the larger one and says so. That part counts as wrong with a mark, although each size lies inside its limits. Hole notes, threads, sections and details by SolidCraft's own commands are not drawn yet.

## The same parts, drawn by CADCraft

A second program shows what SolidCraft's drawings cannot ([#566](https://github.com/mkinney/pdf2sc/issues/566)). `cadcraft_trip.py` has CADCraft v0.22.1 ([github.com/storytold/cadcraft](https://github.com/storytold/cadcraft), Apache-2.0) draw ten plates and five turned parts of `look_parts.py`, and judges the importer as `look_trip.py` does. CADCraft is an outside program: nothing of it is in this repository, the tests do not need it, and it runs in a closed box without a network, which `--box` starts.

```sh
python3 -I tools/roundtrip/cadcraft_trip.py <package folder pdf2sc-open> target/cadcraft --in <folder of the scripts> --out <folder of the sheets> --box "<command that starts cadcraft-cli in its box>" --looks pairs    # 44 looks, 15 parts each
```

| Step | File | What it does |
|---|---|---|
| look | `cadcraft_look.py` | ten ends of the lines, four fonts, decimals, fractions, feet, tolerances, level texts, widths, place of the text, a scale or none, leaders, a second unit. `pairs` has each two choices together at least once; `singles` has each choice alone, which names the cause of a loss |
| draw | `cadcraft_sheet.py` | the plan of `sheet.py` as a script of CADCraft's commands; PDF and DXF |
| check | `cadcraft_dxf.py` | reads the sizes and their places out of the DXF, so that a sheet whose texts are wrong or lie on each other is left out and counted |
| truth | `cadcraft_places.py` | writes the sizes of two kept sheets out of their DXF into `tests/cadcraft/sizes.json`, for the comparison of the two readers |
| judge | `cadcraft_trip.py` | a row for each look, and one for each choice |
| test | `test_cadcraft.py`, [tests/cadcraft](../../tests/cadcraft) | eight kept sheets against the list of what each gives today, `known.json` |

What CADCraft v0.22.1 does not do, found here: two different tolerances, or two limits, in fractions or in feet are printed wrongly in the PDF (not in the DXF), so these pairs are left out; two limits lose their Ø and R, so the script types them; the lower of two limits lies on its dimension line; the end `_SMALL` comes out as a filled arrow.

## A second look, from any STEP file

`sheet.py` lets SolidCraft draw, for simple parts. `step_sheets.py` draws by itself ([#415](https://github.com/mkinney/pdf2sc/issues/415)), from any STEP file of one body, also with slopes, fillets, counterbores and holes on a circle:

```sh
python3 -m venv target/step-venv && target/step-venv/bin/pip install build123d==0.15.0 nanocct==8.0.2.2
target/step-venv/bin/python tools/roundtrip/step_sheets.py part.step --out target/step-sheets --style plain --style first
python3 tools/roundtrip/step_judge.py <package folder pdf2sc-open> target/step-sheets part.step
```

build123d is Apache-2.0; the geometry kernel that comes with it, Open CASCADE, is LGPL-2.1 with an exception. Both are only tools of this test program: nothing of them is in this repository or in what people install. Our programs import the kernel into their own process; that is [decided](../../docs/decisions/415-kernel-for-tests.md), for tests only.

The first program prints a line for each part: the views, how many sizes, the scale, or why the part gets no drawing. The second one opens each sheet with the importer, as SolidCraft does, and compares what comes with the STEP file.

| Style | What is different |
|---|---|
| `plain` | the tidy style of the [made-up sheets](../../tests/sheets/README.md), third angle |
| `first` | first angle |
| `dual` | the other unit in [ ] behind each length and diameter |
| `colour` | coloured sizes |
| `lean` | the extension lines of the outer sizes lean by 20 degrees |
| `picture` | a shaded picture of the part beside the views |
| `middle` | lines of symmetry: what lies on one side of them has no size on the other |

The unit is the one in which most places of the part are round numbers, or `--unit`. `--seed` gives another look of the same style: other arrows, title block, rows, notes.

| Step | File | What it does |
|---|---|---|
| look | `step_part.py`, `step_rounds.py`, `step_free.py` | the faces with their unknowns (a place, a radius, a slope), and what touches smoothly; the holes as a shop names them; the radius of a rounding that the file has as a spline, when its neighbours hold it |
| views | `step_views.py` | seen and hidden lines by the kernel of build123d; each line once |
| plan | `step_plan.py`, `step_slopes.py`, `step_space.py` | the outside, the notes, the places, the slopes; a size only when it says something new, until nothing is free |
| draw | `step_sheet.py`, `step_draw.py`, `step_notes.py` | scale, paper, views, rows of sizes, notes at leaders, title block; no two numbers on each other |
| check | `step_check.py`, `step_hold.py` | where each face lies, from the numbers on the finished sheet alone, and what the volume is then. If one face or radius stays free, a count is wrong or the volume is more than 0.1 % off, there is no sheet; nor when THRU or ALL is not true of the part, when the part has a free form, or when a rounding that is a spline can slide |
| judge | `step_judge.py` | right, right with marks, asked, no part, wrong with marks, wrong without a mark |

**No drawing** gets a part with free forms, with a rounding whose radius changes along its way, with a rounding that is a spline and that its neighbours do not hold, with a view that the kernel draws wrongly (lines far outside of the part), with a hole or a rounding that runs aslant, with roundings of several sizes that no view shows as an arc, or with more than 60 sizes; so does a shaft with a chamfer at its end today. Sections, threads and tolerances of single sizes are never drawn.

**THRU and ALL.** `THRU` stands only at a hole whose way is free, as wide as the hole is, from one side of the part to the other: no thin wall, no smaller hole in the next wall and no step is in it. A hole in the first of two ears has no `THRU` when the second ear is in its way; that wall has its thickness as a size. Beside `ALL FILLETS` or `ALL ROUNDS` each rounding of another size has its own number, also a round end whose radius follows from the width, and the note says `UNLESS NOTED`. The check asks both again in another way, and refuses a sheet on which one of them is false.

**Roundings that are splines.** Between a round boss and a round bar a STEP file has a spline and no radius. When such a face bends alike everywhere (within 1.5 % of the radius, for a kernel makes them only nearly round), and its neighbours hold it, its radius is read, and has to stand on the sheet as every other one. Any other free face means no sheet.

**Held** means: at each place that is asked along the way of the rounding, a face of known form touches it smoothly on both sides, and the normals of the two are at least 11.5 degrees from lying on one line. Then a ball of that radius has only one place between them. Two parallel walls do not hold it: the depth of a groove with a round floor is free. Neighbours at the ends alone do not either: the bend of a bent bar is free. Nor does one round around a ball: so is the depth of a bore with a ball-shaped floor. A place where that cannot be told counts as not held. So some parts get no sheet although a careful one is possible: a plate with a round end, or a fillet that one side leaves with a sharp edge. The maker asks the edges of the face where the ball would have to be; the check walks from inside of the face to both sides and looks what is there. Both ask at places close to each other, not at every point.

**Flaws.** Only a strip that is narrower than 0.1 mm is taken as a flaw of the file: it is not named, and `ALL ...` does not speak of it.

**What the check does not see:** it knows which faces the part has, and asks only whether the numbers fix them. It reckons the volume as the true one plus what the numbers change, so a face that no number moves changes nothing there: for a spline rounding the radius is compared with the note, and the volume says nothing about it. A view with lines outside of the part is refused, but a wrong line that stays inside the outline of the part would not be noticed. Whether a person understands each line of the views, it cannot say.

`test_step_sheets.py` makes 28 sheets of four parts of our own, and takes away each size of each sheet, one at a time: every time the sheet is refused. `test_step_true.py` does the same with eleven parts on which `THRU`, `ALL` or a count is easily said and wrong, and writes the wrong note onto the sheet: it is refused too. Seven more parts have to get no sheet: a rounding that grows from 2 to 6; five whose spline has a true radius and can slide, which are a plate with a round end, a ring groove with a round floor, a bar with a bend of R30 and one of R20, and a bore with a ball for its floor; and a view that the kernel draws wrongly. The check has to refuse the five by itself too. A strip and a sliver of a cylinder are tried just below and just above 0.1 mm. `test_step_judge.py` hands a made-up plate to the judge, right, turned, mirrored and with one thing wrong; it needs no packages.

**A mark** is a row of the report that asks or names a doubt. "This drawing mixes inch and mm: 1 size was taken in inch" is none: a wrong part with that row alone is wrong without a mark.

## The same way with the plugin

`pagefile.mjs` writes for each sheet the file that the page saves when a person has confirmed all that fits. `by_plugin.py` lets the [plugin](../../docs/plugin.md) build from it, compares the part with its STEP file as `bodies.py` does, and changes one size to see whether the part follows. `test_drawings.py` does it with the 14 [test drawings](../../tests/README.md). `test_models.py` goes the whole way with the [models of other people](../../tests/README.md#models-that-are-not-ours): each has its outcome of today and an issue in the test, and any other outcome makes it fail.

```sh
node tools/roundtrip/pagefile.mjs target/web-page target/files target/run/*.pdf
python3 tools/roundtrip/by_plugin.py <package folder> target/run target/files --out target/by-plugin.jsonl
```

## Rules of the builder

The plugin has the same rules, written again in Rust (`plugin/src/build`). A rule that changes here changes there.

- What was built has to look like the drawing in every view: each line at its place and in its length, seen on seen and hidden on hidden. A middle line counts only along its own round. A turned part with a bore is looked at as the section that its sheet shows.
- Each size that was read has to be there on the built part, and a count has to fit the rounds of the view.
- Two outlines that are no plain boxes need a view of the third direction.
- A side that no view shows is "not built", unless a line of the drawing would be another one for a slanted or round side: a step, or walls of a hole or a window that reach both faces.
- A small group of lines that lines up with a view is a view. A small closed shape that lines up with none is "not built", and so is one in other kinds of lines that lines up with a view, whatever edges are inside of it, and a dashed or a middle line that goes on beyond its view without a reason.
- A window goes through only when lines of its own say so. When they could belong to something else, it is "not built".
- Every size comes from a number that was read. The scale of the paper is never used for a size.
- Nothing is left away in silence. The plugin also names a closed shape in other kinds of lines that lines up with no view, and lines beside the views that close nothing. A line, a dashed line, a round, a diameter, a length or a depth that it cannot explain ends with "not built". [Which, and why](../../docs/decisions/78-nothing-left-out.md).
- It takes the projection from the sheet, and builds nothing if the sheet does not name it.

## Free drawings with their models

Twelve drawings that nobody made for this test, each with a 3D model of the same part, from four sources that let everybody copy them (#115). [free-sheets.json](free-sheets.json) has the source, the licence with the words that say so, the sums, and the volume and the box of the model.

```sh
sh plugin/importer/package.sh target/pdf2sc-open
python3 tools/roundtrip/free_sheets.py target/pdf2sc-open target/free-sheets
```

It fetches the files once, checks them by their sums, measures each model, opens each drawing as SolidCraft does, without an answer, and prints for each: right, refused with the reason, wrong with sizes to check, or wrong without a mark. Only the last one ends with an error. Right means the volume within 0.1 %, the box within 0.05 mm, and the same holes: each as wide, as deep, at the same place and from the same side within 0.05 mm, with its counterbore or countersink, in one of the 24 ways in which the box can lie.

**What it does not see:** a difference of less than 0.1 % of the volume in what SolidCraft does not count as a round hole: a slot, a window, a pocket, a tapered hole, a rounded edge, or one of these at another place, also when the volume is the same; so also a mirrored part whose holes lie the same way in the mirror. "Wrong with sizes to check" says only that some size is marked, not that the marked one is the wrong one.

**On 2026-12-29: 0 of 12 come out right, 12 are refused, none is wrong.** Five have their numbers drawn as lines, and some do not give each size: a strip whose holes have no place, a sheet that begins with a page of pictures. So 12 of 12 is not the goal. [Why these, and which ones were not taken](../../docs/decisions/115-free-sheets.md).

## Limits

- `drawing.check` of solidcraft-cli runs on each sheet, and its findings are kept in the journal. For a STEP file it cannot say which feature has no size, because there are no features; `fixed.py` does that.
- The title block gives a weight for 2.7 g/cm³. That is only there so that the cell is filled as on a real drawing.
- Scales, papers and the distances of the rows are choices of ours, not taken from a standard.
