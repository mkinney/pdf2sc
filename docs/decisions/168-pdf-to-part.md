# 168: From the PDF to the part

**Status:** proposed in the pull request that adds this file. It goes the way that [166](166-open-a-pdf.md#which-way-168-should-go) recommends: the importer builds the part itself, and one drop gives one design.

## What is accepted without a person's look

[Rust first](163-rust-first.md) and [#168](https://github.com/mkinney/pdf2sc/issues/168) ask for the part right after the drop. So nobody has confirmed a size when the part is built. What stands in for that:

| What | What happens |
|---|---|
| a size with a doubt | the likelier value is used. Its parameter begins with "check this:" and the reason, and the report has a row with its value and the question. Its first line says how many sizes are doubtful |
| a size that can be read in more than one way | the reading that fits the length of its line within 1 %. Without one, the size is not used |
| a size that is not used (one without a line, one that cannot be read) | it is named in the report, also when there is no part. When a place of the part needs it, there is none |
| an angle ([#148](https://github.com/mkinney/pdf2sc/issues/148)) | the part goes by the lengths, and the angle is compared with them, as far as the last decimal of the angle and those of the lengths allow, and for a [measured length](201-assumed.md) as far as measuring can be off. The report says that it is the same, or that it could not be compared. When they contradict each other there is no part. One that does not fit its own lines, or is doubtful, is not compared, and that is said |
| a word inside of a view that is drawn as lines, as thick as the edges ([#148](https://github.com/mkinney/pdf2sc/issues/148)) | four small shapes or more in a row are taken for letters when one in three or more has loose ends or something inside, no size is at them, and they stand clear of the edges. They are not built, and the report asks whether these lines are edges. A row of plain closed shapes can be slots, and is a question. So is a row of nothing but slanted strokes, which can be hatching, and an `O` that is drawn as a true circle, which can be a hole |
| what stands on the sheet and is in no size: an open general tolerance with its reason, tolerances that belong to no size for sure, a dimension line without a number, texts that nobody sees, notes, signs | the part is built without it. The report names each of them, also after "Review first" |
| a text of the title block | it is named, unless this very text was taken as a field, the scale or the general tolerance, or it can say nothing about the shape: one or two words without a number, a date with its whole year, the number of the sheet such as 1 OF 2. A short text that says how thick the plate is or speaks of the edges is named also when it is a field (`PLATE 12THK`, `STEEL T=12`, `BREAK EDGES`, `DEBURR`; the words are in `speaks.rs`) |
| a note that also names the scale (`SCALE 1:1, ALL CHAMFERS 1 X 45°`) | it is named when something stands beside the scale, unless that is only the name of a section or a view, or the size of the sheet |
| the name of a section or a view (`SECTION A-A`), who drew or checked the sheet, the heads of the list of changes, the frame of the sheet, small marks such as the ends of a section line | they are named nowhere ([#188](https://github.com/mkinney/pdf2sc/issues/188)): none of them can be a part of the shape. With a number or another word beside it, a text is named. A name counts as that of a person only with its first letter (`J. DOE`) or with the year in which the sheet was drawn: `CHECKED BY GO GAUGE` is named |
| a report with any point, also a mild one such as a picture on the page | its first line sends the person there |
| the drill of a thread, when the note does not say it | the usual one, as in [62](62-tap-drill.md), and "check this:" |
| the unit is not named | the likely one, by [the signs of the sheet](187-unit-from-the-sheet.md), and "check this:" at each size. The report asks it in one row for all sizes. When the signs disagree or are too few, there is no part |
| the shape, the unit or a needed size is not found | no part. The sheet is shown with [its views as sketches and its sizes](201-always-a-file.md), and the first row says why |

The report always says that nobody has checked the part yet.

## How the report is written

- **The first line says how it stands and one next step.** Never two.
- **Each row is the whole message,** for a person in a shop who sees it for the first time. SolidCraft shows a row in one line and cuts the rest off. Its own test `import_report_shows_whole_type_labels_and_notes` (0.75.0) holds a row of 68 letters in a window of 1280 x 720, so no row has more. A smaller window can cut a row off, so new rows have fewer; **Copy report** has all of it. No sentence goes on in the next row: the whole text stands behind its row, under **Details**. The first line of a part that was built with guesses [says them](188-asked-in-solidcraft.md#one-drop-one-part).
- **At most about 200 rows.** Notes and other texts that are only left out are one row, the last one. On a sheet with more, a row says how many were cut off. A question about a size is never cut off.
- **What was not found is not called missing.** The number can stand on the drawing and not be readable. Then the report without a part names it too, also when it was read as a note, such as `5.0O0` or `8 THK`. When the thickness was not found, it also names the texts that can say it, such as `T=8`, `PLATE 8 MM` or `PL 8` in the title block, and asks whether they do.
- **SolidCraft puts a word before each row, by its severity.** `dropped` is "Left out": what is not in the part. `info` is "Note": a size to check, or what was assumed. `degraded` is "Changed" and is not used, because nothing was changed.
- **The reasons for no part stand in one table,** [reasons.txt](../../plugin/importer/src/reasons.txt): the reason of the builder, the same in plain words, and the next step. A test looks through the builder's source, so that no reason lacks its words. The released plugin still says its own words.

**The mark is "?? check this:"** since [#211](https://github.com/mkinney/pdf2sc/issues/211). This and the other decisions call it "check this:". In the narrow column of SolidCraft's parameters only the first letters are seen, so they have to be the mark. The words behind it stay, so the Filter still finds them.

**Never a wrong part without a word** is not the same as never a wrong part: a number that is read wrong, fits its line and has no doubt is built. The sheet is in the design for that reason, [hidden](188-asked-in-solidcraft.md#the-part-comes-alone). A number that does not fit its line is found by the look at the drawing, and then there is no part: tried with one wrong number at each of 32 places on five sheets, each off by a tenth or by one. A smaller difference is built, since a line is not drawn more exactly than that. Measured on the paper, one of up to 0.2 mm is not asked about (of a size over 35 mm there, up to 0.6 %), one of 0.3 or 0.4 mm gets "check this:", and from 0.5 mm on there is no part: a plate that is drawn 8 mm thick at 1:1 is built with 8.2, built and asked about with 7.7 and 8.4, and not built with 7.5 and 8.5. Since the check of [319](319-check-slice.md) runs beside this look, a sheet whose other sizes fit their lines much more exactly than that is judged by its own exactness: there the 8.2 gets "check this:" too.

## The rules are those of the released plugin

What to build is decided in `plugin/src/build`, and only there. The importer takes that crate without its glue to SolidCraft (`default-features = false`), so no rule stands in two places. Its plan becomes sketches and features with formulas of the parameters, so the part follows when one is changed. The importer brings one more crate along, serde, which the released plugin has too.

What judges a size or the sheet stands in `reader/`: which reading of a number is the likelier one, which way the views stand, and what is in no size. The importer only writes this as a file of dimensions (`sizes.rs`, `sheet.rs`), as the page does in `proposals.js`, `linework.js` and `filled-in.js`. So until the page uses the Rust reader, the way that the views stand, the kinds of lines and the known length stand in both languages. That JavaScript goes with "The web page uses the same Rust reader" in [#163](https://github.com/mkinney/pdf2sc/issues/163).

## How the part is looked at

The released plugin compares pictures of the built part with the drawing. `evaluate@0.2` gives an importer no pictures, only `inspect.measure`, `model.edges`, `model.faces`, `document.inspect` and `timeline.roll_to`. So there are two looks:

1. **The plan against the drawing.** The importer works out from its own plan which edges and outlines each view would show, and which of them are hidden. The rules of the released plugin (`look.rs`, `flat.rs`) compare them with the lines of the sheet.
2. **SolidCraft against the plan.** SolidCraft builds the design aside. It has to be one body with the same box, each edge at a place where the plan has one, the same length of all edges, and about the same volume.

If one of the two fails, there is no part, only the sheet, [its views and sizes](201-always-a-file.md) and the reason. A shape whose edges are neither lines nor circles, such as two rounds that run across each other, cannot be worked out and is refused.

## Where "Review first" is

It is an option of the importer, **Create the model** (default) or **Review first**. The second gives the sheet and all sizes as parameters, and no part. It is in the form that SolidCraft shows each time, also after a drop or **File > Open** ([188](188-asked-in-solidcraft.md)).

A design from "Review first" does not turn into a part by itself: the person opens the drawing again with **Create the model**. An importer cannot come back to a design.

## Left out

- Tolerances stand in the comments of the parameters. The released plugin can also write them as dimensions of a sketch; the importer does not yet.
- The number of sizes to check stands in the report after the import and is not shown beside the part later. An importer has no panel ([#163](https://github.com/mkinney/pdf2sc/issues/163) has this as a point of its own).
- Only the first page is read.

The question of [how it is released](166-open-a-pdf.md#open-how-it-is-released) is still open.
