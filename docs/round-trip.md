# The round trip: the first trial, with 100 parts

**This page is the first trial (#18). What holds now: [results.md](results.md).** The faults of the reader that are named here are mended in #19.

STEP file → drawing (PDF) → the page's reader → sizes → part → compared with the STEP file. The reader and the builder see **only the PDF**. The programs are in [tools/roundtrip](../tools/roundtrip/README.md).

Measured on 2026-12-26 with the reader of commit `ec2e9a2` and solidcraft-cli 0.68.0.

## The result in short

- **No part came out wrong.** What was built from the reading is the right part, or nothing is built and the reason is given.
- **The reader offered no wrong size as fitting.** Its faults are sizes that it does not join to their line, or that it doubts.
- **Most parts are not built from the reading yet**: 117 of 323 drawings end in the same part. With the same sizes given without a fault of the reader it is 221 of 323. Two causes explain 101 of the 104 parts in between: a radius or diameter that is not joined to its round (73), two numbers close together (14), or both (14).

## The groups

| Group | Parts | Full drawing | Left out |
|---|---|---|---|
| **Own**: 20 made-up parts, each in two sizes | 40 | 40 | 0 |
| **Library**: simple parts of the [FreeCAD library](https://github.com/FreeCAD/FreeCAD-library) (CC-BY 3.0) | 100 | 88 | 12 |
| **Private**, used while the programs were written | 215 | 149 | 66 |
| **Private, kept aside** for the last score | 60 | 46 | 14 |

A drawing whose sizes do not fix the part is left out: nobody could rebuild it. A program checks that from the texts on the sheet alone, and a test takes away each size of four sheets, one at a time: every time the sheet is refused.

### Sizes read against sizes set

| Group | Set | Right | Right, not joined to its line | Wrong | Wrongly joined | Missed | Invented | Wrong, yet offered as fitting | Drawings without a fault |
|---|---|---|---|---|---|---|---|---|---|
| Own | 287 | 272 | 15 | 0 | 0 | 0 | 0 | 0 | 27 of 40 |
| Library | 614 | 494 | 94 | 13 | 0 | 13 | 0 | 0 | 22 of 88 |
| Private | 1575 | 1292 | 134 | 68 | 12 | 69 | 1 | 0 | 65 of 149 |
| Private, kept aside | 418 | 324 | 43 | 24 | 3 | 24 | 0 | 0 | 18 of 46 |

"Wrong" counts everything about a size: its number, sign, count, words, depth. Most of these have the right number, but the number beside it was taken as words of this size.

### Parts built and laid over the STEP file

| Group | From the reading: same / another / not built | From the sizes as they were set: same / another / not built |
|---|---|---|
| Own | 27 / 0 / 13 | 40 / 0 / 0 |
| Library | 22 / 0 / 66 | 69 / 0 / 19 |
| Private | 52 / 0 / 97 | 83 / 0 / 66 |
| Private, kept aside | 16 / 0 / 30 | 29 / 0 / 17 |

Same kinds, from the sizes as they were set: 138 plates, 53 turned parts, 30 stepped blocks. "Same" means: volume within 0.1 %, box within 0.02 mm, the same holes, and what sticks out of either body when both lie on each other is at most 0.1 % of the volume. A mirrored part has the same volume, box and holes, and fails by the last one; a test holds that.

## The ten most frequent causes

Counted by drawings; one drawing can have several. In brackets: own, library, private, kept aside.

| | Whose | Cause | Parts |
|---|---|---|---|
| 1 | **reader** | The scale of the title block is not taken. The cell "Sheet 1/1" looks like a second scale, 1:1. It happened on all 214 sheets with another scale, and on one with 1:1. | 215 (29, 60, 100, 26) |
| 2 | **reader** | A radius is read, but not joined to its arc: its line runs from the middle over the arrow out to the number, and the reader follows only the line behind the arrow. | 142 (8, 64, 51, 19) |
| 3 | **reader** | Two numbers in neighbouring rows: one is taken as words or a limit of the other. In 220 of 223 such sizes the next number is 1.3 letter heights away; the reader counts up to 1.5 as near. A person reads these rows without trouble. | 63 (0, 12, 37, 14) |
| 4 | **building** | Lines inside a view that no outline shows: pockets, ribs. The builder does not know them and says so. | 53 (0, 17, 28, 8) |
| 5 | **reader** | A diameter is read, but not joined to its circle: its slanted line ends under the middle of the text. | 40 (7, 1, 27, 5) |
| 6 | **drawing** | A slanted face that runs into a round: our program does not know how to give its sizes. Left out. | 36 (0, 3, 23, 10) |
| 7 | **drawing** | Too many sizes for one side of a view. Left out. | 20 (0, 2, 17, 1) |
| 8 | **drawing** | A round that none of the five views shows as an arc. Left out. | 16 (0, 3, 11, 2) |
| 9 | **building** | A place follows from the sizes only by a way that the builder does not know, for example from the depth of a hole. | 12 (0, 0, 9, 3) |
| 10 | **building** | A diameter or radius of a round that only dashed lines show. | 9 (0, 0, 7, 2) |

As often as the tenth: the builder finds a round to which no size belongs (9).

**One more thing about the reader:** SolidCraft writes the lines of the same sheet into the PDF in another order each time, and the reading can depend on that order. In two equal runs over the 215 private parts, 3 drawings were read differently. So a repeated run can differ from these tables by a few sizes. The same file is always read in the same way.

## What these numbers do not say

- **One look only.** All drawings come from SolidCraft, on clean sheets. Another program's drawings, scans and old drawings can give other results. A second maker of drawings came later: [a second look](../tools/roundtrip/README.md#a-second-look-from-any-step-file).
- **Simple parts only**, and mostly plates. The 100 library parts come from 26 folders, and 76 of them are steel profiles in different shapes and sizes. Read their numbers as those of a few families, not of 100 different parts.
- **No tolerances, threads or notes** are on the sheets.
- **The builder is a measuring tool.** It is not what will build parts in SolidCraft for a person.
- **The private parts** cannot be checked by others. Only numbers of them stand here.
- **The parts kept aside were scored twice.** The first time our own comparison rounded some numbers in another way than the sheet, and so counted right sizes as wrong ("wrong" 36 instead of 24, "wrong, yet offered" 10 instead of 0). Only the comparison was corrected, nothing was tuned; the parts built are the same: 16 and 29.

## Another part without a word

The tables above show no part that came out as another one. A later run over more parts of the library found some (3 of 262 in the fifth that is set aside, [#21](https://github.com/mkinney/pdf2sc/pull/21)). Nobody looked at which ones. Instead [random_parts.py](../tools/roundtrip/random_parts.py) made parts by chance, 17 kinds with equal and nearly equal sizes, and each was built from the sizes as they were set. It found three causes:

1. **A hole that ends inside of another hole was "THRU" on the sheet.** Our drawing said something wrong, and the builder drilled on through the wall behind. Now the sheet does not say THRU, and the builder says "a circle that is neither THRU nor has a depth".
2. **A step was left away when its line lies at the place of another step.** The builder looked only at where a line lies, not at how far it runs. Up to 26 % of the part was wrong. Now the built part is drawn again and compared with the sheet, line for line, seen and hidden. If they differ: "the built part does not look like the drawing".
3. **SolidCraft could not measure the difference, and that counted as another part.** Now it is "not compared", in a column of its own.

| Parts | Programs | Same | Another | Not compared | Not built | Left out | SolidCraft refused |
|---|---|---|---|---|---|---|---|
| 1998 by chance, made after the mending | before | 1086 | **3** | - | 801 | 107 | 1 |
| | now | 1085 | **0** | 0 | 805 | 107 | 1 |
| 243 for causes 1 and 3: 240 blocks with a hole that ends in a bore, and 3 parts found before (their program is not in this repository) | before | 0 | **41** | - | 124 | 78 | 0 |
| | now | 0 | **0** | 1 | 164 | 78 | 0 |

In the second group, 5 of the 78 stopped the old programs with an error: SolidCraft gives no direction for one of their flat faces. Now they are left out with that reason.

The one good part that is refused now is a beam whose web ends 3 millionths of a millimetre above its flange, by a rounding in `random_parts.py`. The sheet has a line there.

**A fourth cause was found later**, by the [review of #25](https://github.com/mkinney/pdf2sc/pull/25#issuecomment-8111372605): the hidden lines of a pocket were taken for the middle lines of holes. It is stopped in #21, where turned parts are drawn again too. The numbers of now stand in [results.md](results.md).

**What this did not say:**

- Whether the 3 parts of the library have these causes.
- Two parts with the same lines in every view of the sheet cannot be told apart by this, nor by a person.
- 4 of 10 parts by chance are not built. That is safe, but it is no success.

## How the parts were chosen

**Library.** At one commit, 1038 STEP files are at most 200 kB and have no name of a part with fine detail (screws, gears, bearings and so on). 700 of them were tried in an order by chance, and 100 were taken. The others: 517 because 6 of their folder were in already, 29 more than one body, 29 other faces than flat ones and cylinders, 10 the same shape as another, 2 more than 60 faces, 1 not opened; the rest were not needed. The files are not in this repository: [library.json](../tools/roundtrip/library.json) names each with the account of its author and its commit, and `library.py fetch` gets them and checks their sums.

**Private.** 2563 STEP files, sorted by a program: 275 simple ones, 389 in folders that were not to be used, 731 more than one body, 621 other faces (threads are among them), 284 not opened or not measured within 40 seconds, 201 files too large, 37 more than 60 faces, 23 the same shape, 2 not closed. 60 of the 275 were set aside by chance before the first run.
