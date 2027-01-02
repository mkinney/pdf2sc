# Round holes across the axis of a turned part

*Proposed* for [#378](https://github.com/mkinney/pdf2sc/issues/378), not decided. It says what is accepted without a person's look.

**What is taken.** A view from the side with whole circles whose middles are on its axis. The part is turned without them, and then each hole is cut along its own axis ([cross_holes.rs](../../plugin/src/build/cross_holes.rs) finds them, [cross_sizes.rs](../../plugin/src/build/cross_sizes.rs) has their sizes, [cross_build.rs](../../plugin/src/build/cross_build.rs) cuts them). This is tried only when no other way gives a part. There is one exception: where a view shows that a hole goes through one wall of a tube, that part takes the place of one with the hole in both walls.

**What says that the body is round.** The view of an end, or a diameter with its sign from edge to edge across the view from the side. Without both it can be a flat bar, and it stays a question.

**A dashed circle** around such a hole is the sign of its thread. The hole of a thread is as wide as its drill.

**How deep.**

- THRU in a solid body: through.
- A depth: from the outside of the round body.
- THRU in a hollow body: as the walls in another view show it, one wall or both. When it is one, this is marked. When no view shows for sure that it is both, both are cut, and this is marked (next part).
- No word, and another view shows the walls: as far as they go, marked.
- No word, no bore, and no hidden line in any view: through, marked, as at a hole in a plate ([201-assumed.md](201-assumed.md)).
- All else is a question.

**One wall or both.** One rule for each hollow part, not only for a turned one: a tube, a square tube, a block with a wide hole or a window, and a part of levels ([far_wall.rs](../../plugin/src/build/far_wall.rs)).

- A part is hollow for a hole when a hollow lies across the middle of that hole: a bore, another hole or a window. How wide the two are does not matter: a hole as wide as the hollow, or wider, has a far wall too. A blind hole counts as a hollow when it goes so far.
- The far wall is known only by lines that nothing else can have drawn: no other hole with a size of its own, and no edge, can have a line at that place in that view. The edge of the hollow itself is no such edge in the view that looks along the hollow: there it is the outline of the hollow, and not in the walls. Two equal holes, each with a THRU of its own, draw the same lines in the view of the end, so they do not show it. Holes that share one size are equally deep.
- When it is not known, both walls are cut, and this is marked at the size of the hole. In SolidCraft its comment begins with "check this: One wall or both?", the page marks the size, and the panel that opens a saved file names the hole with its size.

**The note of a thread** is taken for a hole across the axis only when no bore and no other hole with a size of its own can be the one that it means. Else it is a question. A diameter of the outside of the part is no such hole.

**Where it is.** A size along the axis. Without one, its place is measured from the lines under the rules of [201-assumed.md](201-assumed.md), marked "check this".

**The mouth of the hole** in a second view from the side can be a curve, a straight line or a gap. The comparison knows all three ([#373](https://github.com/mkinney/pdf2sc/issues/373)).

**What stays a question.** A hole beside the axis, over a shoulder or the end of a bore, or as wide as the body; one as wide as the bore, unless an older way builds it, and then it asks as above; a counterbore or a countersink; a section; a slot, a keyway and a saw cut.
