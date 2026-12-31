# 362: Parts whose places have different heights

**Status:** [decided by the owner](https://github.com/mkinney/pdf2sc/pull/396#issuecomment-8252239350), 2026-12-31. When two parts fit the sheet, the simplest one is built with a mark, and "Stop and tell me" asks.

A plate has one outline and one thickness. A part with a step on two sides, a raised pad, a rim or a pocket beside a step has neither, and there was no part. Now it is found from its lines, also when two or three views have to be read together.

**The rule** ([levels](../../plugin/src/build/levels/mod.rs), [levels.rs of the importer](../../plugin/importer/src/levels.rs)). First the sheet is read as before. Only when that gives no part, and the reason is about lines that a plate cannot explain, this way is tried. No plate and no turned part comes from it.

1. The lines of the views divide the part into boxes.
2. A box is full or empty. A full line between two places of a view says that the eye sees one deeper than the other. A dashed one says that they differ only behind that. No line says that they are alike. All ways to fill the boxes that say what every view says are found. In a view that has no hidden lines at all, no line only says that the eye sees both equally deep.
3. The simplest one is made, each area with its own sketch and named sizes. The finished part goes through the look at the sheet, as every part does: a line too many or too few is named.

**When it is built**

| What fits | "Build it, and mark each guess" | "Stop and tell me" |
|---|---|---|
| One part | It is built, without a mark for its shape | The same |
| Two or more | The simplest is built. The name begins with `CHECK:`, the sizes of the area ask to be checked, and the report says which area could have another height | A question that names the areas |
| None that can be made | No part, with the reason | The same |

**What counts as another part**

- One with other boxes full.
- In two views, one with a slanted face: without a view along the edge, a step and a slanted face can show the same lines. So all solids with one slanted plane are looked for ([slant.rs](../../plugin/src/build/levels/slant.rs)), at each edge and on each side, also a face that a pocket or a step interrupts and one that leans away from both views. When one shows the same lines, the part is marked.
- An area whose end no line shows: no view from the side has hidden lines, and none sees its floor or its top. A hollow could end inside, and a floor or a pad could have another height than the one that something else has.

**A hole without a word about its depth** follows [201](201-always-a-file.md) as on a plate: what speaks against a hole that goes through stays a question, a depth in a note of the sheet among them.

**What is taken for granted.** On a sheet without any hidden lines, a hollow that no view shows is not thought up, as [201-assumed](201-assumed.md) has it for holes. A view without any hidden line may have left some out: a slanted face counts there only when it leaves out no more than the part that is built. Two slanted planes that only together show the lines of the sheet are not looked for, and neither are round faces.

**Left out, each with its own reason in the report**

| What | Why |
|---|---|
| A slanted face | It is no box |
| A place that is wider below than above | No height for each place of a view |
| A hole or a pocket from the side that ends inside | The same |
| A round or slanted edge where two walls meet inside of the part | One view alone does not say how far it goes |
| A thread or a section beside such places | Its rules are those of the plate |
| More than 24 places along one axis, 2500 boxes or 24 parts that fit | A drawing is hostile input. When the search for slanted faces takes too long, the part is marked |

**Corners that are round or cut in one view only** are cut through everything that they pass there, and nothing else.

**What can go wrong.** A line that the reader drops or that is missing on the sheet can turn one part into another that fits as well. The sizes have to fit it too, and the look compares it with all lines that were read. The made-up sheets have no such case that came out wrong without a mark.

**Dropped.** To take the simplest part without a word: the sheets `either-pad`, `either-slant` and `flat-pad` show what then comes out wrong. To think up places between the lines, at which a hollow could end: the search took too long, and almost every sheet had a second part. To link the crates of [slices 10 and 10b](../../slices/10b-depth/README.md): they need the sheet of the seam as input, which nothing makes from a real drawing yet.

Tests: [levels.py](../../tests/sheets/levels.py) makes the sheets, with the volume of each part worked out by hand, and [test_levels.py](../../plugin/importer/ci/test_levels.py) opens them with SolidCraft.

**Cost to change.** Small: no file format, and one call in the importer.
