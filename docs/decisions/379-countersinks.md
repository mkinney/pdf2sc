# Countersinks

*Proposed* for [#379](https://github.com/mkinney/pdf2sc/issues/379), not decided. It says what is accepted without a person's look.

**What is taken.** A note at a hole with `CSK`, `CSINK` or the sign, and a diameter. The number is the outer diameter of the cone, and the angle is its full angle. The cone is taken out of the views, the part is built as if the hole were plain, and then the cone is cut ([sinks.rs](../../plugin/src/build/sinks.rs) finds it, [sink_cones.rs](../../plugin/src/build/sink_cones.rs) has its lines, [sink_cuts.rs](../../plugin/src/build/sink_cuts.rs) cuts it). Its depth is worked out from both diameters and the angle, and is not measured. A word in the note that is not known makes it a question.

**The angle.**

- The note has it: that one counts. The slanted lines have to be as long as it says, else it is a question.
- The note has none, and a view from the side shows the cone: it is measured in whole degrees, with "check this".
- Neither: a question. A usual angle is never taken.

**At which side.**

- The view from the side shows the cone: there. The second circle has to agree: a full line at the side that is seen, a dashed one at the other.
- Only the second circle is drawn: at the side where it is a full line. When the view from the side has hidden lines and no cone, that is marked "check this".
- BOTH SIDES: both. Lines that show one side alone make it a question.
- Nothing shows it: at the side that the view of the hole shows, with "check this".

**What the drawing leaves out.** A second circle or a cone that is not drawn is told, with "check this". For the comparison of the drawing with the part the missing lines are put into the view, so all other lines are still compared.

**A tapped hole with a second circle and no size for it.** When the view from the side shows a cone there, how wide it is and its angle are measured, with "check this". Without the cone it stays a circle without a size.

**A sentence about the middle.** `CENTERED BETWEEN EDGES`, also with `OUTER` or `THE`, is read as `CENTERED` was before: it gives the place of the hole, and is a question when the lines or the sizes say something else.

**What stays a question.** A countersink at a step or a boss and not at an end of the part, in a counterbore, beside the axis of a turned part, at a hole across it, at the far side of a blind hole, on a part from one view, and one whose count is not that of the holes.
