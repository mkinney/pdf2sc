# 360: One part or several, and which lines are one view

**Status:** proposed in the pull request that adds this file, for [#360](https://github.com/mkinney/pdf2sc/issues/360). Nobody has decided it yet.

A sheet with three views and a shaded picture came out as six flat sketches on one plane: one view was in pieces, letters were taken for views, and nothing said that all of it is one part.

## Which lines are one view

- **On a picture** the width of a line says little. When the first look gives no part, a second one gives the pen of the edges only to what can be a view ([views_alone.rs](../../reader/src/views_alone.rs)). A line loses it for a reason only: it is behind an arrow head, under a text, an edge that runs on beyond the outline, or as small as a letter and in line with nothing. When the wide pen alone draws three views in line, the pens stay as they were.
- **The second look counts only when it brings a part that the first one did not** ([second.rs](../../plugin/importer/src/second.rs)). And each view of that part was a closed outline of the same size in the first look too, within 1 point, or the first look had drawn nothing there as an edge. In each other case all that the person gets is that of the first look: sketches, texts, reasons and counts. Nothing weighs which look has the better views: without this rule, and with one that compared only the boxes of the views, right views were replaced by worse ones.
- **A gap** of 0.9 to 8 points in two edges or more, at one place, is closed ([gaps.rs](../../plugin/src/build/gaps.rs)). The edges end there, meet nothing and go on in line behind it. The edges of two views end at corners, and at a [broken view](301-enlarged-and-broken.md) the line of the break meets them.
- **Both are guesses.** A part from them has a name that begins with `CHECK:`, and a row says what was assumed. The row stands in every outcome, also when there is no part: a view that is drawn shorter than its size says has its gap at the place to look at.
- **With "Stop and tell me" a closed gap makes no part.** When the gap alone stops it, that is the reason, and it names the other choice. The sketch of the view is closed there too, and says so: it is no part.

## Which views are one part

No sign alone says it: two plates can be equally wide and stand in line. So each is a witness with a weight ([witnesses.rs](../../plugin/src/build/witnesses.rs)).

| Witness, for two views | Weight |
|---|---|
| Both begin and end at the same places, one beside the other | +3 |
| They are only on one middle, as a round one can be | +2 |
| They stand out of line and have a side of one length | +1 |
| Two inner edges or middles or more go on from one into the other | +2 |
| One goes on | +1 |
| None goes on, though both have some | -3 |
| The side that they have in common has its length at one of them | +1 |
| It has its length at both, or twice at the two, wherever between them | -3 |
| The view above or below is as deep as the one beside | +2 |
| It is not | -1 |
| One shaded or slanted picture is on the sheet | +1 |

Two views are of one part when they are in line and the sum is 3 or more ([together.rs](../../plugin/src/build/together.rs)). What is joined to one of them is joined to all. When two that are joined only so stand in line and their own sum is 0 or less, or less than 3 while each has the length that they share, it is not sure: the side view of one block can join another block that stands beside it, also when a step of both is equally high by chance.

- **One part:** all views are joined, and no sign of [293](293-several-parts.md) stands on the sheet.
- **Several parts:** the signs of [293](293-several-parts.md) say it, or no view is joined to another part, nothing speaks for that, and each has a full set of sizes.
- **Not sure:** everything else, with the reason.

The weights are chosen: a view in line is enough when nothing speaks against it, and one strong sign against it is enough for a doubt. It is a doubt that no other sign outvotes: not the edges that go on, and not a picture, which shows one part but not which views are of it. They change no part, only its mark and the sketches. So the count on the [56 sheets for this question](../../tests/one-or-several/README.md) is the same with and without them: 39 right, 17 wrong, none of them without a mark. Among the 17 are two plates of one width beside each other, which are still built as one part and marked.

## What the person sees

- **A part is built as before.** When two of its views are in line and not joined, the row "Assumed: all views are of one part" gives the reason and what was weighed, and the name begins with `CHECK:`.
- **No part:** a row says that the sheet seems to show several parts, or that it is not sure. When all views are of one part and nothing speaks against it, that and what was weighed stand behind the row "Or extrude the sketch", and have a row of their own only without it: the report is short.
- **Each view is one sketch on its own plane:** from the front on XZ, from above on XY, from the side on YZ, folded round one corner. With several parts, the name of a sketch begins with its part, and the parts stand side by side. The design format has no folder for sketches.
- **When it is not sure,** views that are not joined stay beside each other, as on the sheet.
- **A sheet that does not say its projection:** of three views or more, the one above or below the front is taken as seen from above, not from below. Else it is third angle for inches and first for mm. A row says so. This is only for the sketches. No part is built from it. The rules: [folded.rs](../../plugin/src/sketches/folded.rs) and [views_told.rs](../../plugin/src/sketches/views_told.rs).
- **The sketches have their sizes as before** ([201](201-always-a-file.md#the-sizes-in-the-sketches)). Whose a size is, is decided on the sheet; then each view is worked out on its own plane. The place nearest to the common corner stays where it is, so a changed size does not pull the views apart there.
- **The shaded picture gets no sketch.**
- **A file from the web page** is weighed by its lines and sizes alone, for it has no signs of the sheet. A closed gap and views that may be of two parts are marked there too. The page itself says how the views were taken before it saves them without a part; at a part it does not weigh them yet.

**Sketches that contradict themselves.** An end of an arc was moved to the nearest corner and was then no longer on its circle. Now the middle of the arc moves along, by 0.2 points at most, or the arc keeps its own ends ([written.rs](../../plugin/src/sketches/written.rs)). An arc round the middle of another curve gets a middle of its own ([rounded.rs](../../plugin/src/sketches/rounded.rs)). What is still not sound is not drawn.

## Beside the older decisions

- [293](293-several-parts.md) dropped "to look for several closed outlines". That stays: outlines alone decide nothing here, and no part is refused for them. New is only the mark.
- [102](102-one-part-of-a-sheet.md) says that two parts of one height beside each other can be taken for two views of one. That is now marked. The person still chooses the views, and then nothing is weighed.
- [301](301-some-views.md) stays as it is: which shapes may be left out is asked before.
- [312](312-one-pen.md) reads a sheet a second time when all lines have one pen. That now holds for a picture too, also with two pens.

## What can go wrong

Two plates of one width with nothing inside, each size given once, are taken for one part. So are two that stand in line by chance and have no strong sign against them, as when one is the mirror image of the other or the holes of both are equally high. An edge that was read as the line of a size is missing in the sketch. At 100 dots for an inch many views still come out wrong.

**Open.** Two parts in line are still built as one, with a mark, where their lines and sizes fit one part. To refuse them, or to build each, is not decided.

**Dropped.** One sign as proof, such as the common width. Refusing each part that is not sure: most sheets with little on them would give nothing.

Tests: [together.rs](../../plugin/tests/together.rs), [folded.rs](../../plugin/tests/folded.rs), [gaps.rs](../../plugin/tests/gaps.rs), [every_outcome.rs](../../plugin/importer/tests/every_outcome.rs), and the sheets `pictured`, `in-pieces`, `equal-plates`, `equal-steps`, `shortened`, `hatched` and `hatched-detail` of [causes.py](../../tests/sheets/causes.py).

**Cost to change.** Small: no file format, and the weights stand in one place.
