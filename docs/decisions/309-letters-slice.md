# 309: One reader for letters that the file does not name

**Status: accepted for the rules in the table below, which have a record; proposed for all else.** The table also has the record for the one use of the crate ([below](#where-it-is-used)). It is slice 2 of [301-slices.md](301-slices.md), in `slices/02-letters/`; its board is [#309](https://github.com/mkinney/pdf2sc/issues/309).

| Rule | Record |
|---|---|
| The letters are a slice of their own, in `slices/02-letters/` | [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8200642513) |
| A doubt is handed on and never dropped; the slice is scored alone, with the true answer of slice 1 | [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197724416) |
| "Not known" is an honest answer. A wrong sign, digit or decimal point without a mark is a fault, however worn the sheet is | [#309](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8200792419) |
| A sheet whose letters are drawn as lines and were not read has `CHECK:` before the name of its part. That is for the first user of the crate | [#301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8199277818) |
| On a picture, the crate may read a place where the first reader read nothing. Each number from it has a doubt, it never replaces a number that was read, and it takes no line, arc or hole out of the drawing without a word | [#309, by the coordinator](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8245524840) |
| What reads a drawing is one Rust library | [163-rust-first.md](163-rust-first.md) |

**Proposed, each of them:** that strokes, filled shapes and pixels go through one reader; how pieces and rows are found; the two witnesses for a sign, a network and kept examples, and their bounds; what the row settles (0 and O, 1 and I, large and small); the list of doubts; how lines, arcs and worn paper are dealt with; and what stands under "What was dropped". The crate does not hold the second and third rule yet for each text: what is still wrong without a mark stands under "What it cannot do".

The picture reader that runs today is another one, `reader/src/scan` ([163-pictures-in-rust.md](163-pictures-in-rust.md), accepted). This file does not replace it.

## Where it is used

**Accepted** ([record](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8245524840)). On a scan or a picture, and only there, `reader/src/scan/second.rs` gives this crate the picture with all that was read painted over, and takes the rows with a number that it finds in the rest.

- **An answer of the picture reader is never changed,** and what a PDF draws or names does not come here.
- **Each number from here has a doubt at one of its signs,** also where both witnesses are sure: only one reader saw it. A point that can be missing, or another sign that it can be, is what the doubt says.
- **The doubt goes with the text, not with its place** (`Text::unclear`). So a rule of `reader/src/sizes` that moves, cuts or joins a row keeps it, and one that takes a value for the whole sheet from such a row looks at it: a general tolerance or a field of the title block with an unclear number is offered and not taken, and a row that only this crate saw does not say the unit.
- **Two values that contradict each other are both offered,** however they were read: material, name, number, revision, scale, unit, general tolerance and the number of the sheet. The doubt puts the unclear one behind the clear one and drops none. A row that only this crate saw does not say the unit, but it speaks against another one. A value of which a sign was not read counts too, with `?` in the place of that sign. The same value twice is sure when it was clear once. On a picture the space behind a label is often lost (`SCALE1:2`, `DIMENSIONSININCHES`): it is put back before any rule reads the text. A scale or a count of the sheets that could not be read whole (`SCALE 1.4`) is taken for no value, but it speaks against another one. All this holds for pictures only: a PDF keeps its answers.
- **The drawing stays as it is without this crate.** What a row was read from is still followed as a line or a round, because a small hole beside a number looks like its 0 and an edge like a 1. So ink that is a letter stays in the drawing too, as it did before.
- **Its numbers find their lines last,** when those of the picture reader have theirs: a larger number beside a dimension line had taken it from the right one. **Not so in a row of sizes from one zero edge** (`in_rows` in `reader/src/sizes/read_steps.rs`): there all numbers of the row are tied together, and those of this crate have a vote on the scale. So a row of them that lost their points can outvote right sizes, which then get a mark; nothing gets wrong in silence by it.
- **It takes no field from the title block.** A number from here that stands near `MATERIAL: 1018` names that note in its doubt, and the material is still read.
- **A watermark is taken out before,** so that it sees the same picture as the picture reader.
- **Not taken:** a row without a digit, a row of which half is not known, one in which each sign can be another one, one sign alone that is not sure (the head of an arrow is a 7), bars (hatching), and a row that leans or touches one that was read.
- **Not asked** on a picture that needs more than a third of the plugin's time without it.

Why not in place of the picture reader: on the same pictures it is right less often and loses more decimal points, 331 where the other loses 7 on private pages at 100 pixels to the inch, 10 of them without a mark. Why beside it: of the 357 numbers that the picture reader missed on the same pages at 200 pixels to the inch it has 249 right, and none wrong without a mark. All counts are in [the README of the slice](../../slices/02-letters/README.md#beside-the-picture-reader-on-the-same-pictures).

## The idea

A letter can reach us in three ways: as strokes of a pen, as a filled shape, or as pixels of a picture. **All three become the same thing before anything is read:** a piece of ink with a box, in a row, painted into a small picture of 24 × 24 places together with five numbers that say how high and wide it is and where it stands in its row. One reader looks at that. So a repair is made once, and the same letter gives the same answer in a CAD file, in a font without a table and on a scan.

1. **Pieces.** Strokes that touch are one piece; a filled outline with its holes is one; in a picture, ink that hangs together is one. What is larger than a letter can be is a line of the drawing and is left alone.
2. **Rows.** Pieces of like height that stand beside each other are a row, level or upright, or aslant when three or more say so. The row gives the height of a capital and the foot line. Small marks (point, comma, degree, minus) are put to the row at which they stand, and pieces above each other are one sign (±, =, :, i). A row that says nothing gives its marks back, so that digits beside lines of the drawing are not lost among them.
3. **Two witnesses for each sign.** A small network says how likely each sign is. A second witness that works in another way compares the shape with kept examples. *Sure* is a sign only when both name it and the next best is clearly behind. If not, the best ones are handed on as `alts` and the claim is narrow. What neither knows is the sign `�` with a doubt. There is no percent in what is handed on ([rule 2](301-slices.md)).
4. **The row decides what a shape cannot.** 0, O and o; 1, I, l and a bare stroke; a large and a small letter of the same shape are the same ink in many hands. The signs of the word that have no such twin are the witnesses: between digits the digit is taken and the letter stays as an `alt`; one witness against a clear shape leaves the sign unsure; alone, both are handed on. A digit that comes out of a letter, or a letter out of a digit, needs a second witness, also for S and 5, B and 8, Z and 2, G and 6: `NO.10` is no `N0.10`, and `R10` no `RIO`.
5. **Nothing beside a text is dropped in silence.** A sign with a ring around it, a row from which a line was left out, a text beside ink that could not be read, a gap in a coarse picture where a point can be lost: each is a doubt of its own. What stands alone is handed on, marked, when it is as high as the letters of the page.
6. **What is handed on:** `Claim<Text, Doubt>` of the crate `sheet`, one for each row, and the texts that the PDF names go through unchanged. The slice reads no value and uses no line of the drawing as evidence.

## Why this is right

- The three cases differ only in how the ink is painted. After that, each rule (rows, the point, the twins, the margin) is the same, so it stands in one place ([decision 163](163-rust-first.md)).
- A wrong letter without a mark is the worst fault, and a single judge is sure also when it is wrong. Two that work differently, and a mark where they differ, is the rule of #301 for the whole way: two witnesses that agree are sure, two that differ are a mark.
- It runs where it must: no dependency but `sheet`, no network, no system library. The numbers of the network and the examples are files in the repository, far below 1 MB.
- It can be made again: the network is taught only with made-up letters (the open fonts of `tests/charts`, our own strokes of `tests/signs` and `tests/sheets`), from one seed, on a processor, by `examples/teach`. **The network was made on Linux x86-64. There both files come out byte for byte,** from the test folders as they were at `cd47cfaf`; on another kind of processor the network does not ([record](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8208957998), [how](../../slices/02-letters/README.md#the-numbers-of-the-network-how-they-are-made-again)).

## The trial that chose the way

Three ways were tried on 2026-12-29 on the 1,581 signs of `tests/signs`, with the same pieces and rows before them. Ink in zones against kept examples: 109 right, 1 wrong without a mark. A distance map against kept examples: 104 right, 0 wrong. A small network alone: 592 right, 3 wrong. **The network and the distance map together: 581 right, 0 wrong**, and that is the way. On the 1,916 signs of today: 724 right, 0 wrong. Fonts and hands are counted apart in [the folder of the slice](../../slices/02-letters/README.md), with the made-up sheets: 1 text wrong without a mark of 9,502.

## What was dropped

- **Strokes and their graph** (ends, crossings, loops after thinning) as the reader: thin lines of a letter that is 8 pixels high or filled up are not stable, and each font needs its own exceptions. The count of holes may come back as a third witness.
- **One reader for each case** (as today: a reader for pictures, one for the shapes of a few signs, nothing for strokes): three sets of rules that drift apart.
- **A large text recognition** as a library: too large for the plugin, and it is sure when it is wrong ([decision 163](163-rust-first.md) has the count).
- **A percent in the claim**, and a network alone as the judge.
- **Teaching with real drawings:** private data never goes into numbers that are published.

## What it cannot do

- **Not solved: wrong without a mark.** 1 of 9,502 texts of the made-up sheets, 4 of 960 that were damaged on purpose, and up to 45 of 2,718 on sheets that are worn on purpose (faint ink 15, broken strokes 22, thick strokes 45). The first 5 stand by name in [known.txt](../../slices/02-letters/tests/known.txt), and CI is red when one more comes. Rule 4 of [301-slices.md](301-slices.md) wants 0.
- A text whose ink hangs together with a line of the drawing is marked `Crossed`, and often not read.
- Letters that touch each other come out as `�`.
- One number above another without a bar comes out as rows of their own; slice 3 puts them together. A fraction with a level bar is one text since [#491](https://github.com/mkinney/pdf2sc/issues/491): which of its signs are digits, and how high its row is, is only known with the bar.
- A row that stands on its head and reads as well that way (66 and 99) is read level and has no mark, where rule 10 of [RULES.md](../standards/RULES.md) asks for one; an upright one gets a doubt and both readings.
- Signs of tolerance frames, welds and surfaces are not read as what they are: they come out as `�` or marked.
- **Real scans: not better than the picture reader of main** ([counts only](https://github.com/mkinney/pdf2sc/issues/309#issuecomment-8208654261), at an older state): 461 numbers of 875 read where that one read 493, and nearly all of them marked. The two lose different texts.
- **Not solved:** lettering by hand. A teaching with our own pen strokes, signs that touch and wear was tried twice and read fewer made-up sheets right, so it was not taken. It is kept as `examples/teach_tried`, with its numbers in the README of the slice.
- Writing that runs on (script), other alphabets, and letters under about 7 pixels.

## Cost to change

Small: one user, in one file, called at one place; without that call the picture reader is as it was. The input type `Page` of this crate is what slice 1 has to hand on (strokes with their pen, filled outlines, pictures as grey pixels, named texts); today `reader::Page` hands on neither the corners of an outline with many of them nor the pixels of a picture. The list of doubts is the slice's own until it moves into `sheet`.
