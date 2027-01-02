# 167: The sizes in Rust, one part after the other

**Status:** proposed in the pull requests that add and change this file. They are the two parts of [#167](https://github.com/mkinney/pdf2sc/issues/167), after [Rust first](163-rust-first.md).

## What the library finds

`Page::sizes()` in `reader/` gives what the page's own reader gives, by the same rules (`web/page/read*.js`), written again in Rust:

- lengths, diameters, radii and angles, each with its line or circle, its tolerance or its two limits, how often it is there, and the words that stand at it
- threads, depths and chamfers, as notes
- the unit, the scale, and the general tolerance of the sheet, which is written into no size
- the name, the number, the revision and the material from the title block
- the numbers of an inspection plan, the dimension lines without a number, and all texts that are no size, with the reason

The importer builds its part from them ([168](168-pdf-to-part.md)). The page and the released plugin are not changed.

## What it does not read, it says

A size with something that is not read, or that can mean two things, keeps its number and gets a doubt with one plain sentence. A size is `sure()` only when it has no doubt at all, a value, a line or circle, and a length that fits the scale. A person confirms each size all the same.

Some doubts are about the whole file, and then no size of the page is sure: the file may hide some lines (a soft mask, a layer that goes by an expression), it names a font that it does not have, or it has comments that are not looked at (more than 2,000, or without a place that can be read).

Two things are less than on the page:

- A tolerance frame makes a size ask, as on the page, but the library does not put its signs and cells into words.
- The page's sentences about a whole sheet ("3 lines with two arrows have no number ...") have other words. `Page::asides()` has them since [168](168-pdf-to-part.md): an open general tolerance, loose tolerances, dimension lines without a number, texts that nobody sees, notes and signs. How much of the page a picture covers is not known there, only that there is one.

## The comparison

Since [#303](https://github.com/mkinney/pdf2sc/issues/303) the page takes the sizes of a PDF from the library. The reader that it had before is "the page" in this section: it is kept for this comparison, and its rules for scans. `web/tests/same.mjs` compares what the page shows, in the same way, on each page of the drawings.

`web/tests/sizes.mjs` runs that reader and the library over each PDF under `tests/` and the page's example. It compares kind, value, tolerance, count, line, doubts, notes, unit, scale, general tolerance, title block, inspection plan and lines without a number.

- **The library never calls a size sure that the page doubts, does not have or reads as another one**, and never refuses a page on which the page finds sizes. The same holds for a note without a doubt, the general tolerance and a field of the title block. No list can allow it. CI also asks this of 620 sheets that `tests/drawings/make.py` and `tests/doubts/make.py` draw.
- **The one exception, for two reasons, each accepted by the owner on 2027-01-01.** A size may be sure although the page doubts it when "Not joined" is all that the page doubts, each of its lines on the list has the one reason, and a truth beside the sheet, which no reader made, has this kind and value at this place ([tip.mjs](../../web/tests/tip.mjs), one rule for both):
  - `tip` ([#501](https://github.com/mkinney/pdf2sc/issues/501), [the owner's yes](https://github.com/mkinney/pdf2sc/pull/592#issuecomment-8286919679)): a Ø or R on a slanted leader, which the page cannot follow. The truth has the arrow at the round that the library took.
  - `end` ([#577](https://github.com/mkinney/pdf2sc/issues/577), [#578](https://github.com/mkinney/pdf2sc/issues/578), [the owner's yes](https://github.com/mkinney/pdf2sc/pull/628#issuecomment-8290970993)): the page does not know this end of a dimension line. The truth has the line between the same two points. Of a Ø the library gives the round and not a line: there the two points are the ends of a line across that round.
  - Nothing wider: another reason, a second doubt or a sheet without such a truth gets no exception. `web/tests/tip-only.mjs` holds each of these conditions.
- Each other difference stands in [`reader/tests/differences.json`](../../reader/tests/differences.json) with its reason. A new one fails, and so does one that is gone but still on the list.

On the 62 files there are 509 sizes in both, 363 of them sure in both, and 5 differences for 2 reasons. On the 620 sheets there are 41 more, which CI does not list:

- 37 times the page also asks about a second circle with the same middle, and the library does not: the reason "circle" of the list. The size has another doubt in both.
- 4 times on one sheet with large letters: three sizes ask only in the library, and it does not find the inspection plan. There the number 120 and the circled number 1 behind it touch, so the library's reader takes them for one text.

**One text in letters of two sizes** is split by the page's reader and kept whole by the library's, which knows its parts. When digits or letters of two sizes touch in it, or some are much smaller than the others, the size asks: a 4 with a small 5 can mean 4.5.

**Who changes a rule** changes it in `reader/src/sizes/`, and can get a new difference by it. Then the difference goes on the list: run the test with `--write` behind the list, and put a reason in the place of each `?`.

## A page without end

The library counts what it looks at. After 60 million looks it stops, and the page has no sizes: "the page has so many lines on one place, or so much text, that its sizes cannot be found". The largest test drawing needs 165,000. It is a count and no time, so that the same file has the same end on each computer.

A long text can stop it no more than many lines can. The patterns that a text is compared with are read by code of our own. Its steps are counted too, and after 200 million of them the page has no sizes, with the same sentence. The largest test drawing needs 1 million. For most patterns the steps grow only as fast as the text does. A few rules go through a whole row again for each limit in it: there the count is what ends it.

## What remains

The page takes the library as WebAssembly, and its JavaScript for these rules goes: "The web page uses the same Rust reader" in [#163](https://github.com/mkinney/pdf2sc/issues/163). Until then each rule stands in two places, and the comparison holds them together.
