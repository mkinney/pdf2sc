# 201: Holes in another line, corners like holes, and the axes of a sheet

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201).

| What | Taken when | Else |
|---|---|---|
| **A circle in another width than the outline is a hole** | all of the rows below are so | it is named as a line that is not built, as before |
| **A ring of short strokes is one circle** | it is closed, has 11 strokes or more, none much longer than the others, and each corner is within 0.11 points of the best circle, and within 3 % of its radius. More than half of a ring is one arc by the same rule | it stays strokes |
| **A size at a hole is not for a corner of the same radius**, nor the other way round | the size counts for exactly the equal rounds of its own kind, or the other kind has a size too | all equal rounds are counted together, as before |
| **The two middle lines across a view** are passed over, and the panel and the report name them | a size is measured from each middle line of that view that has no other reason, and they go on beyond the view | a middle line without a round is [said or marked](201-asked.md#a-middle-line-without-a-round) |

**When a circle in another width is a hole**

- Its line is 0.6 to 1.7 times as wide as the outline. Thin lines are about half as wide: they stay lines of the sheet.
- It lies in the material of a view, and no edge of the view ends in it.
- No other circle has its middle in it or on it. So the round of a thread, a countersink, the line through the middles of some holes, and a circle around a detail are not taken.
- No line leads to it, or a diameter or a radius stands at it. A number in a circle has a leader.
- It is not the sign for a diameter in a text that the file draws as lines: one line in its own width goes aslant through its middle and a little beyond it at both ends, and no other line or round of the sheet, however long, goes through its middle. A level or an upright line is a middle line of a hole. A circle with a size at it, or at an equal one in its width, is never a sign.

Such a hole needs a size like every other one. Without one there is no part, and the circle is named. Before, the part was built without the hole, and only a line in the report said so.

**Equal rounds in two widths of line.** One size, or one with `TYP`, is [taken for all equal rounds](201-assumed.md) only when all of them are drawn in one width. Else one of them can be only a mark: it stays a question for how many the size is. A count on the drawing, such as `4X`, still says it.

**Why another middle line is not passed over.** In a view from the side it can be all that is seen of a hole. The axis of a shaft, the middle of a view and the middle of a round are lines with a reason. Any other one is looked at when the part is there ([#384](https://github.com/mkinney/pdf2sc/issues/384)). If a hole does belong where the two axes cross, the row "where no round is" says that this is not the whole part.

**The ring on the page.** The page reads a PDF with the same library since [#303](https://github.com/mkinney/pdf2sc/issues/303), so the rule is the same there. The other three are in the builder, which both use.

**What can go wrong.** A circle that is only a mark, in a line almost as wide as the outline and without a leader, stops the part until somebody looks. No hole is made from it without a size. A size that has no place on the drawing goes to the only round that it fits, as before; that can be such a mark, and the report says so under "Assumed".
