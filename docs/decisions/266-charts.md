# 266: Charts that try one skill of the reader each

**Status:** proposed on the branch that adds this file, for [#266](https://github.com/mkinney/pdf2sc/issues/266).

[tests/charts](../../tests/charts/README.md) makes two kinds of sheets: rows of text in real typefaces, and boxes with one simple shape and one way of giving its size. Each box and each row is also a test of its own ([asked for in #301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8197933882)). A runner compares what the importer's reader says with what each chart says.

## What is chosen

- **No whole parts on the charts.** The made-up sheets ask for all skills at once. A chart shows which font, which sign or which way of dimensioning fails. Proposed for [#301](https://github.com/mkinney/pdf2sc/issues/301): a few [whole parts](../../tests/charts/whole/standard_parts.py) beside them, each with one way that a drawing standard allows and that gives a wrong part when it is misread. Only a part shows that.
- **Ten real typefaces**, embedded as a program does it, because strokes of our own all have one shape of each digit. Only under the SIL Open Font License, whose text stands beside each file; [FONTS.md](../../tests/charts/FONTS.md) names the source. The strokes of [the made-up sheets](266-made-up-sheets.md) stay, named `strokes, ...`.
- **Each case alone, and on its large sheet.** The PDF is made when the test runs. What is right alone and not on the sheet is a fault of the neighbours, and is listed apart.
- **One table, one line for a case,** split into a file for each family, since a file here stays under 400 lines. The drawing is made from the line, so the drawing and the answer cannot drift apart.
- **The format of the labels** is `pdf2sc chart, 1`, close to that of the made-up sheets. A change of what a field means gets the next number.
- **The comparison is in Python and shares no code with the reader.** It uses the reader's two example programs, `read` and `sizes`, and only their output.
- **What is not right yet stands in one list** with its reason. The runner fails when a chart gets worse and when it gets better.
- **A small set with each pull request, all once a day.** A daily run that fails opens no issue by itself; it is red in the list of runs. Both changed: all charts run on each merge, and a red run is told in an issue ([458-merge-and-daily.md](458-merge-and-daily.md)).
- **The layout stays out of the way.** Where the reader took two boxes for one line, or the lowest row for the title block, the layout was changed, because that is not what the chart tries.

## Dropped

- **Charts kept as files:** many files that nobody reads.
- **A scale from the other sizes of a sheet** for a case alone: it has none, so nothing is learned from it there. The large sheets still try that.
