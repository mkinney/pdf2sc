# 598: A ring that is drawn a little flatter than round

**Status:** [accepted by the owner](https://github.com/mkinney/pdf2sc/pull/622#issuecomment-8290989720), 2027-01-01, for [#598](https://github.com/mkinney/pdf2sc/issues/598).

Some files draw a circle 1 to 4 % flatter than it is wide. By the rule for [a ring of short strokes](201-drawn-holes.md) it was no circle, so the Ø at it had no place.

**Where it comes from.** In the sheets of DraftForge a hole is two arcs, each from one side to the other. The file rounds the two places, so they stand a little less than a diameter apart (63.51 for a radius of 31.76), and each arc is then a little less than a half circle. The two halves make a lens: as wide as the hole, and 1.8 % less high. The radius in the file is right, and it is half of the **longer** way. The longer way is also the true one of a circle that is seen aslant.

| What | Taken when | Else |
|---|---|---|
| **The ring is one circle, as wide as its longer way** | it is closed, has 12 strokes or more of about one length, or is all curves; it is at most 4 % flatter than wide (0.2 % and 0.055 points more for rounded places); and it is flat one way only, as an ellipse or a lens is | it stays strokes or curves, as before |
| **Nothing is marked** | a Ø or R with its sign stands at it, and the number fits both its longer and its shorter way by the scale of the sheet: each within 0.6 % or 0.6 points, as for every size | see the next row |
| **It is a circle with a mark** | no number says so, the number fits one way only, or the sheet has no scale | |
| **It is no circle** | one of the rows below is so | |

**Where the mark is.** One rule: a ring that is taken as a circle, and that no size proves, is named wherever it is used.

- **At import** the size says "drawn 2 % flatter than round", a ring without a size has a row under "Assumed", and the name of the design begins with `CHECK:`.
- **On the page** the size says the same, and one sentence under "Assumed" counts all such rings, with a size or without.
- **In the work that the page saves** this sentence is an entry of `drawing.assumed`, `rounds` ([303](303-assumed-about-the-sheet.md)). The work does not save why a size is in doubt, so the rings with a size are in it too. It stays when the person confirms the size. A plugin from before refuses such a file.
- **In the design from that work** it is the text parameter `flat_rounds`, which begins with "?? check this:". When the importer opens the work, the report has the row and the name begins with `CHECK:`.

Only the circles of a symbol of the projection are not named: those that lie whole inside of its box.

**What says that it is no circle**

- Two different sizes stand at it, less than 6 % apart: one for each way.
- Another view beside it, along its longer way, has two lines just as far apart as the ring is high, in line with it. A true circle has them as far apart as it is wide. Where the two differ by less than 0.4 points, the lines cannot tell.
- Another view there has an edge that leans so that a circle on that face is seen just as flat.
- It is a letter: up to 30 points large, with other strokes of its own line width right beside it that are as high as it is, or with another such ring there, as in OO, when both are narrower along the word than high; or with one such stroke aslant through its middle, as in Ø. Where a second line or round goes through the middle, they are the middle lines of a hole.
- There are more than 200 such rings on the page: a pattern.

**What can go wrong.** An oval of up to 4 % that is meant, with nothing else on the sheet that says so, is built as a circle, with a mark. An oval so small that both of its ways are within 0.6 points of its Ø gets no mark: the sheet calls it a diameter, and the lines cannot tell the two apart.
