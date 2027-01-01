# 301: Holes on a bolt circle

**Status:** proposed in the pull request that adds this file.

A flange has equal holes on a circle about its axis. The drawing gives the diameter of that circle, as `6X Ø.18 EQ SP ON Ø1.10 B.C.` or at the dash-dot circle through the middles. The builder looked for a round edge of that size, found none, and there was no part. [201-axis-holes.md](201-axis-holes.md) left this case out.

**The rule** ([bolt_circle.rs](../../plugin/src/build/bolt_circle.rs)). A diameter is that of a bolt circle when `B.C.` or `BOLT CIRCLE` stands beside it, or when it is marked at a dash-dot circle about the axis where no edge is. The one in the words beside the holes becomes a size of its own, so that the person can correct it. That number needs `Ø`, `DIA`, `ON` or `ON A` beside it, and a number before `HOLES` needs a `Ø` of its own: in `HOLES 6 EQ SP B.C.` and `DIA 6 HOLES EQ SP B.C.` the 6 is how many there are, and the size stays a question. The holes are cut only when

- the view shows as many equal holes on that circle as their size counts;
- they are drawn evenly around the axis, and one of them, or the middle between two, lies on a middle line of the view, within 0.3 points of the paper;
- no other word stands beside them, and no edge that runs along the part lies where they are. Between two flanges their walls have to be drawn in both, as for one hole.

**What is taken without a word, and marked "check this:".** The angles, when no text says that the holes are evenly spaced, or when it says so and no hole stands on a middle line. Four holes that all stand on the two middle lines have no mark: a hole at the height of the axis had none before. Holes without `THRU` go through when the view from the side shows their walls from face to face, or when the sheet has no hidden line at all.

**Bites at the rim** ([#475](https://github.com/mkinney/pdf2sc/issues/475), [rims.rs](../../plugin/src/build/rims.rs), proposed in the pull request that adds this paragraph). When the circle of a hole crosses the rim, the view of the end shows an arc, and the rim in pieces. Such a hole is a bite, and the same rule holds for it. The part is turned as it was before the bites were cut, and the view from the side gets the edge of the whole rim again. That is done only when

- each arc that is no piece of the rim begins and ends at the rim and goes into the part, and the pieces and the bites close the rim without a gap;
- each edge in the view from the side that is as far out as the rim has the edges of a bite between its two ends: another flange that shows none stays a question.

A whole hole in a bitten flange stays a hole: the bites prove nothing about its walls, and the rule above holds for it. A sheet that draws the hidden lines of its bites is no sheet without hidden lines.

When the note counts more or fewer than there are, the question names both numbers, and no part is built with those that were found.

**What can go wrong.** Holes that are meant to stand a little beside even places, by less than 0.3 points of the paper, are put evenly. The finished part is compared with all lines of the drawing as before: the dash-dot circle, each hole, and the size of the circle.

**Dropped.** The same holes in a plate, where the circle does not lie about the axis of a round part, threads on a bolt circle, and an angle that is written: these stay questions.

**Cost to change.** Small: one file, no file format.
