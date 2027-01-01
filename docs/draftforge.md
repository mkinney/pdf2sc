# DraftForge: our reader on 240 sheets that are not ours

[DraftForge](https://huggingface.co/datasets/dattasid/draftforge-cad-engineering-drawings) is a public set of about 25,000 made-up drawings of single parts. For each sheet it says what stands on it and where, and the volume and the box of the right part. So it can tell us what our own made-up sheets cannot: how we do on a style that we did not draw ([#115](https://github.com/mkinney/pdf2sc/issues/115)).

**In short**, counted on 2026-12-31 with `main` at `acc3963b`, and the sizes again on 2027-01-01 by a stricter rule:

- **Sizes: good on PDFs.** 1955 of 2029 are right (96 %). On the clean pictures 1561 of 2029 are right (77 %), on the dirty ones 135 of 442 (31 %).
- **Parts: nearly none.** Of 200 clean sheets 11 become a part from the PDF and 1 from the picture. 9 of these 12 parts are right; 3 have the right shape and stand turned. Of 40 dirty pictures none becomes a part.
- **No part is wrong without a mark.** All 12 have a mark, the right ones too.
- **One number is wrong without a mark:** on a dirty picture `M12 x 1.75` is read as `M12 x1.7`, because the outline of the part runs through the 5 ([#530](https://github.com/mkinney/pdf2sc/issues/530)). It is the only one in the callouts of all 440 opened files in which something was read, with each number of a callout counted. No part was made of it.
- **It is our fault, not that of the sheets.** I looked at 10 of the sheets that give no part: all 10 are complete and right.

So the letters are not what stops us on a clean PDF. It is joining a size to its line, and building.

## The set and the sample

*DraftForge: Dimensioned Engineering Drawings to CadQuery*, Siddhartha Datta, 2026, [arXiv 2612.23643](https://arxiv.org/abs/2612.23643), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Version 2.1, revision `ef6f394eee898b58e26265b149ecd51deaa15d5a`. [source.json](../tools/draftforge/source.json) has the SHA-256 of each file that we read.

- **Only the test split.** 10 clean sheets of each of the 20 families, and 40 of the dirty ones: 240 sheets.
- **The rule:** the rows of a family in the order of the SHA-256 of their `id`, the first 10 (of `dirty` the first 40). Nobody chose a sheet.
- **Left out:** the part `extra` of the set, and every program in it. Its scripts are not run and not even read.
- The set is not in this repository. [Eight small sheets](../tests/draftforge/README.md) are, as tests.

The sheets are in mm, and most do not say so. They have no tolerances at the sizes.

## How a sheet is opened

Each clean sheet is opened twice, as a PDF and as the picture of the set; a dirty one only as its picture. The reader is called by [a small program](../tools/draftforge/read/src/main.rs). The part is made by the importer in `solidcraft-cli` 0.76.0, as when the file is dropped on SolidCraft, with the choices that it has at first.

**The PDFs are made by our own script,** [topdf.py](../tools/draftforge/topdf.py), from the SVG of the set. Lines stay lines, arcs become curves, and text stays text. The font of the sheets is not in the set, so the letters are those of DejaVu Sans, each line as wide as the set says.

**Is anything lost on the way?**

- [whole.py](../tools/draftforge/whole.py) asks two programs that are not ours. `pdftotext` finds every letter of the SVG in 200 of 200 PDFs. `pdftoppm` paints them, and the ink is where the picture of the set has it, in 200 of 200.
- By eye, the PDF beside the picture of the set: five whole sheets (shaft-800623, masterrod-3200417, plate-600005, clevis-1700019, disc-300000) and large parts of four more. Nothing was missing. Only the font differs, and a few Indic letters in the name of a company are empty boxes.

These are easier PDFs than many real ones: all text is real text.

## Sizes

What counts is in [judge.py](../tools/draftforge/judge.py), which shares no code with the reader. What the sheet says in one callout and what was read there are two lists of (kind, number): the value, the count where one is written (4X), a depth, a pitch, each further size. Each thing stands there once as often as the callout has it. Equal ones are paired off one by one. What is left of the sheet is **lost**, what is left of the reading is **made up**, and a size is **right** only when nothing is left. So `M6` for `M6 x 1` is wrong.

It is **marked** when the reader has a doubt about one of its numbers, or says that it does not fit its line. A wrong size is marked only when each number that is lost or made up has a mark: that of its own reading, and for a lost one that of the reading that should have it. That a whole sheet comes from a picture is no mark here.

| Opened as | Sizes | right | right, marked | wrong, marked | wrong | not found | invented, marked | invented |
|---|---:|---:|---:|---:|---:|---:|---:|---:|
| PDF | 2029 | 1423 | 532 | 19 | 0 | 55 | 24 | 0 |
| PDF, first angle | 956 | 689 | 236 | 8 | 0 | 23 | 9 | 0 |
| PDF, third angle | 1073 | 734 | 296 | 11 | 0 | 32 | 15 | 0 |
| picture | 2029 | 712 | 849 | 274 | 0 | 194 | 74 | 0 |
| picture, first angle | 956 | 380 | 381 | 122 | 0 | 73 | 37 | 0 |
| picture, third angle | 1073 | 332 | 468 | 152 | 0 | 121 | 37 | 0 |
| dirty picture | 442 | 53 | 82 | 34 | 1 | 272 | 12 | 0 |
| dirty picture, first angle | 303 | 37 | 60 | 20 | 0 | 186 | 4 | 0 |
| dirty picture, third angle | 139 | 16 | 22 | 14 | 1 | 86 | 8 | 0 |

- Of the 55 that were not found on PDFs, 52 are named in the report as text that was not used. Of the 194 on clean pictures 94 are; nothing names the other 100.
- "Invented" is a number that is no size of the part. 14 of the 24 on PDFs are the sheet number `1/1` ([#506](https://github.com/mkinney/pdf2sc/issues/506)); the others are revisions and the like, such as `01`.
- 224 of the 272 that were not found on dirty pictures stand on the 19 sheets that were refused as a whole.
- **Lost and made up,** number by number, where something was read: 15 and 26 on PDFs, 259 and 343 on clean pictures, 27 and 38 on dirty ones. All have a mark but one of each on a dirty picture: the 1.75 that is lost and the 1.7 that is made up in the `M12 x1.7` of wingnut-1100016-d0-x.
- **The 19 wrong ones on PDFs:** 5 lost the second line of a thread callout (the tap drill and its depth), 10 have words that stand nearby, such as `C1.5` at `Ø70`, and in 4 the kind is wrong, such as a slot `10.0 WIDE` read as `Ø10.0`.
- **Of the 274 wrong ones on clean pictures,** 38 have the right size and beside it only a 0: the `. 0` of a number that fell in two, and once `THR0` for `THRU`. So have 7 of the 34 marked ones on dirty pictures.
- **The kind is not told** by every sheet: in `Ø22.4 X 1.1` the text does not say what the 1.1 is. Such a number is compared without its kind. The table has 30 such callouts among the 2029, and 5 of the 442 on dirty pictures. They are right 13 times on PDFs, 6 times on clean pictures and once on a dirty one, so for these 20 only the number is proved.
- **Tables of holes** are not counted above. On PDFs all 138 numbers in them are kept as text; on pictures 122 are, and 16 are lost.

## Parts

**Right** is one body whose volume is within 0.1 % and whose box is within 0.01 mm: wide, deep and high as the sheet has it. **Marked** means that the name begins with `CHECK:` or that a size says "check this". **Sketch** means that no part was built: views and sizes come, with the reason. **Refused** means that nothing comes.

| Opened as | Sheets | right | right, marked | wrong, marked | wrong | sketch | refused |
|---|---:|---:|---:|---:|---:|---:|---:|
| PDF | 200 | 0 | 8 | 3 | 0 | 189 | 0 |
| PDF, first angle | 93 | 0 | 4 | 1 | 0 | 88 | 0 |
| PDF, third angle | 107 | 0 | 4 | 2 | 0 | 101 | 0 |
| picture | 200 | 0 | 1 | 0 | 0 | 199 | 0 |
| picture, first angle | 93 | 0 | 0 | 0 | 0 | 93 | 0 |
| picture, third angle | 107 | 0 | 1 | 0 | 0 | 106 | 0 |
| dirty picture | 40 | 0 | 0 | 0 | 0 | 21 | 19 |
| dirty picture, first angle | 24 | 0 | 0 | 0 | 0 | 12 | 12 |
| dirty picture, third angle | 16 | 0 | 0 | 0 | 0 | 9 | 7 |

- **Right (9):** key-1800472 (PDF and picture), key-1800323, key-1800011, link-2500059, pin-1600038, plate-600142-d1, plate-600847, plate-600005.
- **Turned (3):** key-1800698, key-1800140, key-1800235. The view that stands at the left was taken for the front. The first of them is also 0.05 mm too short in one direction, because that size was taken from `(12.6)`, a rounded size in brackets; the exact one follows from two others. All three have a mark, but it is about other things, such as a size that was measured: no line of their reports says that the front may be wrong ([#312](https://github.com/mkinney/pdf2sc/issues/312)).
- **Why all 12 are marked,** as the first lines of their reports say: a size was missing and is measured from the lines, the unit is not named and taken as mm, sizes are in doubt, or a slanted side is too small to be built.

**What this does not see.** Volume and box are the same for a part that is the mirror image, or that has a hole in the wrong place.

**Threads.** The set has no helix: an outside thread is a cylinder of the major diameter, a tapped hole one of the tap drill. Our builder does the same with a tapped hole, so the volumes can be compared, and nothing was allowed for. No part with a thread was built, so this was not put to the test.

## By family

Ten sheets each. "Other part" is a part that is not right; all of them are marked.

| Family | PDF: sizes right | PDF: right part | PDF: other part | PDF: sketch | PDF: refused | picture: sizes right | picture: right part | picture: other part | picture: sketch | picture: refused |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| clevis | 103 of 111 | 0 | 0 | 10 | 0 | 92 of 111 | 0 | 0 | 10 | 0 |
| conrod | 145 of 147 | 0 | 0 | 10 | 0 | 101 of 147 | 0 | 0 | 10 | 0 |
| disc | 87 of 87 | 0 | 0 | 10 | 0 | 84 of 87 | 0 | 0 | 10 | 0 |
| eyebolt | 69 of 70 | 0 | 0 | 10 | 0 | 60 of 70 | 0 | 0 | 10 | 0 |
| flangehousing | 120 of 125 | 0 | 0 | 10 | 0 | 97 of 125 | 0 | 0 | 10 | 0 |
| graphlink | 148 of 150 | 0 | 0 | 10 | 0 | 114 of 150 | 0 | 0 | 10 | 0 |
| hexnut | 62 of 64 | 0 | 0 | 10 | 0 | 49 of 64 | 0 | 0 | 10 | 0 |
| key | 50 of 53 | 3 | 3 | 4 | 0 | 36 of 53 | 1 | 0 | 9 | 0 |
| knob | 74 of 84 | 0 | 0 | 10 | 0 | 63 of 84 | 0 | 0 | 10 | 0 |
| lever | 81 of 83 | 0 | 0 | 10 | 0 | 68 of 83 | 0 | 0 | 10 | 0 |
| linearblock | 125 of 132 | 0 | 0 | 10 | 0 | 111 of 132 | 0 | 0 | 10 | 0 |
| link | 76 of 76 | 1 | 0 | 9 | 0 | 75 of 76 | 0 | 0 | 10 | 0 |
| locknut | 62 of 65 | 0 | 0 | 10 | 0 | 43 of 65 | 0 | 0 | 10 | 0 |
| masterrod | 163 of 177 | 0 | 0 | 10 | 0 | 126 of 177 | 0 | 0 | 10 | 0 |
| pillowblock | 145 of 147 | 0 | 0 | 10 | 0 | 127 of 147 | 0 | 0 | 10 | 0 |
| pin | 55 of 58 | 1 | 0 | 9 | 0 | 52 of 58 | 0 | 0 | 10 | 0 |
| plate | 169 of 172 | 3 | 0 | 7 | 0 | 98 of 172 | 0 | 0 | 10 | 0 |
| shaft | 46 of 48 | 0 | 0 | 10 | 0 | 39 of 48 | 0 | 0 | 10 | 0 |
| square_nut | 77 of 79 | 0 | 0 | 10 | 0 | 52 of 79 | 0 | 0 | 10 | 0 |
| wingnut | 98 of 101 | 0 | 0 | 10 | 0 | 74 of 101 | 0 | 0 | 10 | 0 |

## Why there is no part

The first reason that the report gives, in one word. Behind it there can be more.

| Word | What it is | PDF | picture | dirty | Issue |
|---|---|---:|---:|---:|---|
| specks | specks at the title block are taken for views | 0 | 77 | 10 | [#502](https://github.com/mkinney/pdf2sc/issues/502) |
| leader | a size is not joined, mostly as its leader comes at a slant | 47 | 30 | 3 | [#501](https://github.com/mkinney/pdf2sc/issues/501) |
| views | the views do not line up | 19 | 48 | 4 | [#360](https://github.com/mkinney/pdf2sc/issues/360) |
| corner | the size of a round corner was not found | 30 | 5 | 1 | [#469](https://github.com/mkinney/pdf2sc/issues/469) |
| circle | the size of a circle was not found | 11 | 8 | 1 | [#469](https://github.com/mkinney/pdf2sc/issues/469) |
| photo | taken for a photo, refused | 0 | 0 | 18 | [#507](https://github.com/mkinney/pdf2sc/issues/507) |
| diameter | a Ø across a side view finds no round | 16 | 1 | 0 | [#503](https://github.com/mkinney/pdf2sc/issues/503) |
| thread | which holes have the thread | 6 | 7 | 0 | [#504](https://github.com/mkinney/pdf2sc/issues/504) for 4 PDFs |
| drill | no tap drill for the thread | 9 | 2 | 0 | [#505](https://github.com/mkinney/pdf2sc/issues/505) for 6 PDFs, [#504](https://github.com/mkinney/pdf2sc/issues/504) for 3 |
| length | a length stands at no view | 5 | 5 | 0 | [#508](https://github.com/mkinney/pdf2sc/issues/508) for 3 PDFs |
| size | another size was not found | 8 | 1 | 0 | [#469](https://github.com/mkinney/pdf2sc/issues/469) |
| slanted | a slanted length or a slanted dashed line | 6 | 2 | 0 | |
| count | more or fewer rounds than the size says | 5 | 1 | 0 | |
| differs | the built part has other lines than the sheet | 5 | 0 | 0 | |
| outline | the outline of a view is not closed | 1 | 3 | 1 | |
| equal | do all equal rounds have one size? | 2 | 3 | 0 | |
| depth | the depth of a hole | 1 | 3 | 0 | |
| projection | first or third angle? Two of the three sheets do not say it | 3 | 0 | 0 | |
| countersink | `X 90° BOTH ENDS` beside a hole | 3 | 0 | 0 | [#379](https://github.com/mkinney/pdf2sc/issues/379) |
| chamfer | more or fewer edges than the chamfer says | 3 | 0 | 0 | |
| hidden | a hole that is seen only from the side | 3 | 0 | 0 | |
| unit | mm or inches? | 0 | 2 | 0 | |
| close | two shapes too close to tell apart | 1 | 1 | 0 | |
| straight | an arc drawn as straight lines | 2 | 0 | 0 | |
| gap, angles, twice | one sheet each | 3 | 0 | 0 | |
| pixels (refused), frame | one sheet each | 0 | 0 | 2 | |

The [sheet number 1/1](https://github.com/mkinney/pdf2sc/issues/506) is no first reason of its own, but it keeps a missing size from being measured on 3 PDFs and 5 pictures. The turned keys are noted in [#312](https://github.com/mkinney/pdf2sc/issues/312), the mm sheets that are taken for inches (4 PDFs, 33 pictures, all marked) in [#386](https://github.com/mkinney/pdf2sc/issues/386). The lines without an issue wait, so that not too many are opened at once.

## Our fault, or that of the sheet?

| Looked at by eye | Sheets | Our fault | The sheet is wrong |
|---|---:|---:|---:|
| Parts that are wrong without a mark | 0 | 0 | 0 |
| Sheets that give no part | 10 | 10 | 0 |

The ten are the first PDF, in the order of the sample, for each of the ten most frequent reasons: clevis-1700488, clevis-1700437, clevis-1700085, clevis-1700135, disc-300059, eyebolt-1500195, conrod-2800618, eyebolt-1500025-d1, disc-300094, locknut-1400010-d1. On each of them all sizes that the part needs are there, and agree.

## Count again

```sh
python3 -I tools/draftforge/sample.py <folder>      # 23 files, outside of the repository; needs pyarrow
python3 -I tools/draftforge/topdf.py <folder>
python3 -I tools/draftforge/whole.py <folder>       # needs poppler-utils
cargo build --release --manifest-path tools/draftforge/read/Cargo.toml
python3 tools/draftforge/run.py <folder> read tools/draftforge/read/target/release/draftforge-read
python3 tools/draftforge/run.py <folder> parts target/pdf2sc-open    # the importer; needs solidcraft-cli
python3 -I tools/draftforge/count.py <folder> --list
```

Reading took 51 seconds and building 280, five sheets at a time. It is no part of the CI, because it downloads the set; the CI runs the [tests of the judge](../tools/draftforge/test_judge.py) and the eight sheets.
