# 572: A size to the edge of a hole

**Status:** proposed in the pull request that adds this file, for [#572](https://github.com/mkinney/pdf2sc/issues/572). It belongs to slice 7 of [301-slices.md](301-slices.md).

One plate can have its sizes from one edge, from hole to hole, to the edges of its holes, or mixed. A size to the edge of a hole was not used: the place of the hole was measured from the lines and marked, or there was no part.

**The rule** ([hole_edges.rs](../../plugin/src/build/hole_edges.rs)). Where the extension line stands says what is meant. The distances are on paper, in points (0.35 mm), also when a sheet with very small sides is looked at larger ([78-nothing-left-out.md](78-nothing-left-out.md)).

A hole is **small** when its radius on paper is below 0.8 points. Its edge and its middle are one place there: a reader can not tell them apart. Such a hole comes first, and it has one rule:

| Where the end of the length stands | What is taken |
|---|---|
| at the edge (0.4 points) or at the middle (0.5 points) of a small hole, in any view | **always a mark that has both values**, whatever else stands there and whatever was taken out of the view. The nearer of the two is taken, the middle when both are as near |
| the same, and something else stands just there too, so near that the builder takes the two places for one (0.5 points of the page) | the same mark; the length stays where it ends |
| at the edge of a larger hole with a size, and by 0.25 points or more nearer to it than to its middle | the edge: the middle is half the diameter farther, as a formula, so it follows a changed diameter |
| by 0.25 points or more nearer to the middle of a larger hole | the middle, as before |
| neither is so much nearer | as at a small hole |
| something else stands at the edge of a larger hole too, within 0.8 points: an edge of the part, also of a flat plate in one view, a hidden line, a middle line that is not its own, the middle or the edge of another hole, or the edge of a chamfer's mouth or of the dashed sign of a thread | nothing is added; the place is asked or measured and marked, as before |
| both ends at one larger hole | not this rule: it can be the size of that hole |

The own rounds of a small hole (chamfer, countersink, ring of a thread) are never something else. At a larger hole their edge is: where it stands within 0.8 points of the hole's own edge, the line can be about either.

Two equal holes in line have their edges together, and the size is for both. Each end of a length goes by this table alone, so a size may go from edge to edge, from the near edge to the far one, or from a middle to an edge. An outermost point of a slot was a place before already ([301-slots.md](301-slots.md)).

A length shorter than the radius can run from the edge into the hole, and then the middle lies beyond its other end. So the radius is counted with the direction of the length, never by which of the two places is farther. On a flat plate in one view it is a question, and nothing is built, where that direction is not clear: the two ends stand nearer than 0.25 points to each other, or the number and the order of the two middles on the drawing do not agree.

The two values of a mark are in the unit of the sheet. With "Stop and tell me" a mark of this table is a question and no part.

**Why no mark when it is clear.** The line and the number are two witnesses. A number that is meant for the middle and stands at the edge makes another shape than the drawing shows, by half a diameter, and the check of the finished part against the lines refuses it: the sheets `says-middle` and `says-edge` try that. On a small hole this check cannot see the difference, so the mark always stands, also where the line is just at the middle.

**Left out.** A tapped hole: its thread and its drill are two rounds, and the sheet does not say at which the line stands. A circle in another width than the outline ([201-drawn-holes.md](201-drawn-holes.md)). A hole that only dashed lines show. All three are as before; when they are small, they have the mark, and the length stays where it ends. A length that was measured from the lines has a mark of its own and not this one.

**Dropped.** The number as the first witness, with the line as the second: on a small hole both numbers fit within the scale, and it would choose by chance.

**Cost to change.** Small: one file and its two callers, no file format.
