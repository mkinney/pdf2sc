# Round edges of a turned part

*Proposed* for [#377](https://github.com/mkinney/pdf2sc/issues/377), not decided. It says what is accepted without a person's look.

**What is taken.** The view from the side shows a round edge of a turned part as a quarter of a circle above the axis and the same one below. The part is turned from its sharp corners, and then each round is put into its corner ([round_edges.rs](../../plugin/src/build/round_edges.rs), [profile.rs](../../plugin/src/build/profile.rs)). The arc alone says which corner it is and whether the edge loses material (an outer edge, the mouth of a bore) or gets some (a shoulder).

**What needs no size.** The line in the view from the side and the circle in the view of the end where a round begins. They follow from the radius. A circle that is also a diameter of the part keeps its need for a size.

**What is marked.**

- One radius without a count, and more rounds that are drawn as large: it counts for all of them, with "check this".
- A round without a size, when the scale is sure: it is measured, with "check this" ([201-assumed.md](201-assumed.md)).
- A radius with TYP: the reader asks how many places have it, as at every other part.

**What stays a question.** A count that is not the number of the equal rounds, two sizes at one round, a round with no room for its radius, a radius that does not fit its arc, and an arc that is no quarter of a circle or stands on one side of the axis only.

**A plate or a turned part?** A side view with round corners looks like a plate. It is taken for a turned part only when all other views have nothing but circles, or when there is no other view and a diameter stands across it. When the person calls it a flat plate, it is one.

**The check.** SolidCraft's body is compared with the importer's own one as before: volume, box, edges, and each line of the drawing. For that the importer knows the face of a round edge too ([ring.rs](../../plugin/importer/src/ring.rs)).
