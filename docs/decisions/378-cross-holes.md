# Holes and slots across the axis of a turned part

*Proposed* for [#378](https://github.com/mkinney/pdf2sc/issues/378), not decided. It says what is accepted without a person's look.

**What is taken.** A view from the side with whole circles whose middles are on its axis. The part is turned without them, and then each hole is cut along its own axis ([cross_cuts.rs](../../plugin/src/build/cross_cuts.rs) finds them, [cross_sizes.rs](../../plugin/src/build/cross_sizes.rs) has their sizes, [cross_build.rs](../../plugin/src/build/cross_build.rs) cuts them). This is tried only when the part cannot be built in one of the ways of before, so no part of before changes.

**What says that the body is round.** The view of an end, or a diameter with its sign across the view from the side. Without both, it can be a flat bar, and it stays a question. In the same way the dashed lines in a view from the side alone are the walls of a bore only when each has a diameter with its sign.

**How deep.**

- THRU: through both walls.
- A depth: from the outside of the round body, as the drill meets it first.
- Neither, and the view of an end shows the walls: as far as they go, through both sides or through the near wall of a tube, with "check this".
- Neither, and no hidden line on the whole sheet: through, with "check this", as at a hole in a plate ([201-assumed.md](201-assumed.md)).
- All else is a question.

**An open slot.** Two lines along the axis, as far above it as below, from an end of the part to a floor, with no line where the part ends. It goes through from side to side. The view of an end has to show its two walls; from the side alone it is marked "check this". A width that is missing is measured, with "check this", only when there is a view of an end.

**The curve where a hole meets the round body.** A second view from the side has a curve there, a straight line or a gap. All three are right. So the comparison of the drawing with the part passes over lines within the box of that curve ([look_cross.rs](../../plugin/src/build/look_cross.rs)), and only there.

**What stays a question.** A hole beside the axis, a hole over a shoulder or the end of a bore, a hole as wide as the body or its bore, a counterbore, a slot with round ends or closed at both ends, a slot at each end, and a slot together with a second view from the side.
