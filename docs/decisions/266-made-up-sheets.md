# 266: Made-up sheets with their truth and their labels

**Status:** proposed in the pull request that adds this file, for [#266](https://github.com/mkinney/pdf2sc/issues/266).

A generator, [tests/sheets](../../tests/sheets/README.md), makes a test sheet from a part as data and a style as data. Beside the PDF it writes the truth of the part, and the place and meaning of what is on the sheet ([asked for in the issue](https://github.com/mkinney/pdf2sc/issues/266#issuecomment-8189216017)).

## What is chosen

- **The views follow from the solid.** A part is a few bodies that are added and cut away. Which edges a view shows, and which of them are dashed, is computed from these bodies, and so are the volume, the middle of mass and the holes. So a sheet cannot show another part than its truth.
- **A sheet is made when it is needed,** not kept: the same part, style and seed give the same bytes.
- **The format of the labels** is `pdf2sc made-up sheet, 1`, described in the [README](../../tests/sheets/README.md). Something that reads it can depend on it; a change of what a field means gets the next number.
- **Python without packages,** as for the other test drawings, and their pen, [pen.py](../../tests/drawings/pen.py). No new library. The letters are Helvetica, which each PDF program has by itself, where the style asks for nothing else; its widths are Adobe's public metrics.
- **Letters of our own.** Where a style needs other letters, they come from one alphabet that was thought out for it as strokes of a pen, [letters.py](../../tests/sheets/letters.py). It is drawn as lines, or made into a small TrueType font inside of the PDF, [font.py](../../tests/sheets/font.py), after the public OpenType specification. So no font of others is needed, and no licence.
- **Pictures are painted by a few lines of our own,** [raster.py](../../tests/sheets/raster.py): only lines and filled shapes, so these sheets have our letters and not Helvetica. A browser or a library would paint other dots in its next version, and a person would need it to make one sheet.
- **Old sheets are drawn by chance, not after a picture.** The styles `written`, `inked`, `old-scan`, `blueprint`, `crossed` and `unreadable` come from a list of troubles in words. Each sign has a few shapes of our own as strokes, and its points move each time that it is written. Paper, stains and folds are arithmetic. No drawing, no scan and no picture from the web was looked at for them.
- **A number that counts can be read.** After the damage, each size of an old scan gets ink back where too much is gone. Without that rule the truth would ask for what nobody sees. A size that is gone on purpose makes a sheet that must ask.
- **An old scan is a picture with 256 colours,** one byte for each dot and not packed, 1 to 4 MB. Packed it would be smaller, but another version of the packer writes other bytes.
- **A title block of the past says who drew it: `BY A SCRIPT`.** Its date is made up, from 1912 to 1964; so are the initials.
- **Clean room.** Nothing is traced, copied or resized. A trouble of a private sheet is taken over in words only. No part, size, text, logo or layout comes from one.

- **The judge compares the part, not the reading:** volume, box, middle of mass and each hole, in any of the 24 ways that a part can stand. The mirror image is a wrong part, because a misread projection makes just that.
- **Some sheets must not give a part in silence:** a size is missing, two sizes do not agree, a table has the sizes of three parts, or it is an assembly. No part and a reason is right for them, and so is the part as drawn with a size that asks. The right part without a question counts as wrong, because it was a guess. For a table and an assembly each part is wrong: there is no one right part.
- **What is not right yet stands in one list** with its reason, [known.json](../../tests/sheets/known.json). The test is red when a sheet gets worse and when it gets better, so the list is always today's state. A wrong part without a mark cannot be on it.

- **A pull request tests a small set, a day tests all pairs.** Each part and each style is in the small set once, with sheets that give a part before those that give a question. All pairs would take longer than they tell for most changes. The price: a change of the reader can make a sheet better or worse that only the daily run sees, so it can be started for a branch by hand. What runs when is now in [458-merge-and-daily.md](458-merge-and-daily.md).
- **Each day also tries five looks that were never tried,** and only a wrong part without a mark fails there. The number of the look is in the output, so the same sheet can be made again.

## What is usual on a sheet

The ranges in [styles.py](../../tests/sheets/styles.py) were set by eye after the published sheets in [tests/public](../../tests/public) and by the sheets that this repository draws already. They are choices for tests, not a standard:

| What | Range |
|---|---|
| outlines | 1.0 to 1.9 points; other lines about 0.35 to 0.5 of that |
| letters | 8.5 to 12 points |
| arrows | 6.5 to 10 points long, filled, open or a slash |
| extension lines | begin 0.8 to 4 points from the outline, and go 3 to 7 over |
| dimension lines | the first 25 to 36 points from the view, the next ones 20 to 27 on, more where level numbers need it |
| the title block | rows with labels, cells with small labels, or a low strip along the frame |

## Dropped

- **Sheets kept as files:** many files that nobody reads, and a new look of a style would change them all.
- **Views drawn by hand** for each part, as in the older test drawings: a second truth beside the first one.
