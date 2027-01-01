# What works, what is refused, what may still go wrong

We test pdf2sc in a circle. A program takes a 3D file, draws a sheet from it, and saves the sheet as a PDF. The page's reader reads the sizes from the PDF. A small test builder makes a part from them, and that part is laid over the 3D file. Reader and builder see **only the PDF**.

Measured on 2026-12-26 with **the reader of `d50d0ba` (#24)**, the one that the page had at the commit that was measured, the test programs of commit `7af01f1` and solidcraft-cli 0.68.0, on simple parts of the [FreeCAD library](https://github.com/FreeCAD/FreeCAD-library). While this was measured, `main` got a newer reader with #22. It has **no score of its own** here, because the parts that are set aside are read only once; what it does on the other parts stands [below](#other-readers-for-comparison).

## The score

One part in five was set aside by a [rule](../tools/roundtrip/family.py) before the first run. Only totals of it are printed, and nobody looked at which part gave what.

| 270 parts set aside | |
|---|---|
| got a full drawing | 261 |
| sizes read right and joined to their line | **1484 of 1488 (99.7 %)** |
| not joined / joined to a wrong line / wrong number | 2 / 2 / 0 |
| wrong, and still offered by the page as fitting | 0 |
| drawings read without a fault | 258 of 261 |
| built: the same part | 239 |
| built: **another part, without a word** | **0** |
| not built, with the reason | 21 |
| SolidCraft refused a step | 1 |

**This fifth is not untouched.** An earlier version was scored on it and made 3 other parts. We knew that number, not the parts, and looked for causes elsewhere. So we cannot say what became of those three.

## What works

- **Reading the sizes** of a clean CAD drawing of a simple part.
- **Building** bars, tubes, angles, beams, rings, shafts, plates with holes and slots, and simple steps.

## What is refused

The test builder says why and builds nothing. **By number of parts this looks rare, by kinds of shapes it is the rule:** every part is built in only 8 of 25 kinds of the fifth, and in 25 of 68 of the parts that we worked on. Six kinds, most of them bars and profiles, are 1224 of the 1417 simple parts. The most frequent reasons:

- a round that only dashed lines show, or a count ("4×") that does not fit the view
- views that do not line up, or that leave open what belongs together: two posts can look like four
- a pocket, a rib or a step that no outline shows
- a window whose lines could also be those of a pocket

Files with more than one body, with free, ball or cone faces or with more than 60 faces are not in this test at all. They are about half of the library.

## What may still go wrong

- **Another part without a word is still possible.** The case that was known is mended (#78): a three-cornered bar of 80 × 2 × 2 mm came out as a square one, because the builder took its small end view for a mark of the sheet. One of the 2797 private sheets that were to be built most likely had the same cause; it was not tried again.
- **Other cases are possible.** The built part is drawn again and has to have every line and every size of the sheet. Two different parts with the same lines and sizes in every view would still pass.
- **The checks were made with parts like these.** After the first repair, 1 of 999 new made-up blocks still came out as another part. That is mended too, but the next surprise may be of another kind.
- **Only one look was tested here:** clean sheets drawn by SolidCraft. Its other looks have [a table of their own](https://github.com/mkinney/pdf2sc/issues/554#issuecomment-8278305512), on 30 parts. Drawings of other programs, scans and old drawings are not measured here. Tolerances, threads and notes are not on these sheets.
- **On harder drawings the reader is worse.** On the made-up blocks [below](#the-search-for-another-part), 2 of 27779 sizes were joined to a wrong line and still offered as fitting: that is the fault a person sees least. On private parts, 14125 drawings read with the programs and the reader of `60419be`, 98.7 % of the sizes are right, about one sheet in thirteen has a fault, and 115 of 221477 sizes were wrong and still offered as fitting ([totals](results-details.md#private-parts-second-pass)). Nobody else can check that: neither those parts nor the program for them are in this repository.
- **Good parts are refused too.** The last rule, that two outlines need a third view, cost 19 of the 1998 parts by chance that had come out the same, and an angle with round corners in our own tests. The sheet could show a third view there; it does not yet.
- **The builder of this score is a measuring tool.** The [plugin](#the-plugin) has its rules, but was measured on fewer parts.

## The plugin

The [plugin](plugin.md) builds from the file that the page saves, inside of SolidCraft. Measured on 2026-12-26 with the plugin and the page of the pull request that adds this section, and solidcraft-cli 0.68.0. The person is played by a program that confirms every size that fits its marks.

| Sheets | Same part as the STEP file | Another part | Not built, with the reason | The same verdict as the test builder |
|---|---|---|---|---|
| 42 of our own parts | 42 | **0** | 0 | 42 |
| 93 made by chance or on a coarse grid | 38 | **0** | 55 | 93 |

Compared are the volume, the box, the holes, and what only one of the two has. In each of the 80 parts one size was then changed, and the part followed without an error.

**A [shop sheet](../tests/drawings/15-shop-sheet.pdf) of ours is built whole** (#62): a base with four ribs, a slot between them, a counterbore and four threads, from three views with a section, a frame and a title block. The part has the volume, the box and the holes that its sizes give. The drill of the threads is not on the sheet, so it is assumed and said.

**The other 14 [test drawings](../tests/README.md) are all refused**, each with its reason. They were made to test reading, and none is a full drawing of one part: six have one view only, two an angle, two lie on the sheet with views that do not belong together, the bracket does not say how high its holes are, the shaft and the spindle lack a diameter, and one gives two numbers for its thickness. With the one size that the shaft lacks, it is built, and has the volume of its sizes. Parts of the library, drawings of other programs and scans were not tried with the plugin.

### What the questions cost

Since #78 the plugin asks about a side that no view shows, and about everything beside the views that it cannot place ([decision](decisions/78-nothing-left-out.md)). Measured on 2026-12-27 with the plugin before and after on the same sheets, and solidcraft-cli 0.68.0. The table above is from before.

| Sheets | Same part, before | Same part, now | Another part, before | Another part, now | Built before, a question now |
|---|---|---|---|---|---|
| 42 of our own parts | 42 | 40 | 0 | **0** | 2 |
| 41 bars with a small end view, 1 to 12 mm | 26 | 41 | **5** | **0** | 0 |
| 143 new ones by chance | 92 | 82 | 0 | **0** | 10 |
| 134 new blocks on a coarse grid | 16 | 16 | 0 | **0** | 0 |
| The 15 test drawings | 1 | 1 | 0 | **0** | 0 |

- **All 12 that are refused now have the same reason:** two views with nothing but straight sides, which would also fit a wedge. Among them are the two plain plates.
- The 5 other parts were three-cornered bars that came out square: 1, 2 and 3 mm wide and 80 long, 6 wide and 300 long, 12 wide and 600 long.
- The test builder gave the same verdict as the plugin on every one of these sheets, the test drawings aside, which only the plugin gets.
- **The rule for views in other widths of line cost none of these sheets.** It was made wider after a review: an edge inside of such a view hid it. Measured again on the same 360 made-up sheets and the test drawings, with the same numbers. None of these sheets has such a view; that is tested with made-up lines only.
- **The other tables on this page are from before #78.** The score of the library would have more refusals now. It was not measured again.

## The search for another part

| Parts | Built the same | Another part | Not built |
|---|---|---|---|
| 1147 library parts that may be looked at (1116 with a drawing) | 1067 | **0** | 49 |
| 1998 made by chance, the same parts as in #25 | 1174 | **0** | 735 |
| 999 more by chance | 582 | **0** | 369 |
| 2599 blocks whose lines fall on each other on purpose | 186 | **0** | 2117 |

The rest got no full drawing. The blocks are the hardest test: of the first 600, the programs before this repair built 7 as another part. 1000 of the 2599 were made after the last repair. [random_parts.py](../tools/roundtrip/random_parts.py) and [aligned_parts.py](../tools/roundtrip/aligned_parts.py) make all of them again.

## Other readers, for comparison

The reader that `main` got with [#22](https://github.com/mkinney/pdf2sc/pull/22) (`8030a36`), on the same sheets that may be looked at, with the same programs. On these sheets neither reader gave another part or a wrong size offered as fitting:

| Sheets | Sizes set | Right with `d50d0ba` | Right with `8030a36` | Built the same with each |
|---|---|---|---|---|
| Library, not set aside | 6059 | 6056 | 6059 | 1067 / 1067 |
| 1998 parts by chance | 12199 | 12148 | 12161 | 1174 / 1181 |
| The last 1000 blocks | 10524 | 10472 | 10475 | 67 / 67 |

The library sheets were used to make both readers better, so they are no proof for other drawings.

The fifth that is set aside, with the test programs before this repair (271 parts, 262 drawings, 1497 sizes):

| Reader | Right | Joined to a wrong line | The rest |
|---|---|---|---|
| `d50d0ba` ([measured by the review of #21](https://github.com/mkinney/pdf2sc/pull/21#issuecomment-8109032218)) | 1493 | 2 | 2 |
| `2650b57`, an early state of #22 that never was on the page | 1495 | 0 | 2 |

One part less is set aside now, because an equal of it had been measured before the rule stood.

## More

[How it works and how to repeat it](../tools/roundtrip/README.md) · [the rules](decisions/8-round-trip.md) · [all earlier rounds, causes and private totals](results-details.md) · [the first trial](round-trip.md) · [ten old US sheets](old-us-sheets.md) · [240 sheets of DraftForge](draftforge.md) · [authors and licence of each library part](../tools/roundtrip/sources.json) (CC-BY 3.0; no part and no drawing of the library is in this repository)
