# 201: What is assumed when the drawing leaves a size out

**Status:** the three assumptions and their limits are [decided by the owner](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8163603472). Two questions about measuring were [decided later](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8171675093): it goes in although it frees no drawing by itself yet, and a diameter or a radius may be measured by the same rule. How they are built, and each number below, is proposed in the pull requests that add this file and its parts.

**Status of the rule for [#374](https://github.com/mkinney/pdf2sc/issues/374):** [accepted by the owner](https://github.com/mkinney/pdf2sc/pull/402#issuecomment-8252239939) on 2026-12-31. When a view leaves out its dashed lines, SolidCraft may build the part all the same and mark it with `CHECK:`, if another view shows the same place or the note at the hole says how deep the hole is.

| Missing | What is taken | Marked "check this:" with |
|---|---|---|
| The place of a hole | the middle of its view, when it is drawn there both ways | "is it in the middle?" |
| The size of some of several equal rounds | the one size that stands at one of them, or [the note of a thread](62-tap-drill.md#a-note-at-one-of-several-equal-holes) (proposed) | "is it for all 4 equal rounds?" |
| The angle of a length between two equal holes that lies aslant, such as the diagonal of a square pattern (*proposed*, [below](#a-diagonal-between-two-holes)) | 45 degrees, when it is drawn so | "is it at 45 degrees?" |
| For how many edges a note about a chamfer is | all that are drawn exactly that large ([below](#one-note-about-a-chamfer)) | "is it for all 4 chamfers that are drawn this large?" |
| How deep the drill of a tapped hole goes behind its thread, and the angle of its point (*proposed*, [there](62-tap-drill.md#a-thread-that-is-drawn-shorter-than-its-drill)) | what the lines measure | "does the drill go this deep behind its thread?", "is this the angle of the drill's point?" |
| The radius of a half circle whose two sides have a size between them, as in a slot that is open at one side (*proposed*, [there](301-slots.md)) | half of that size | "is it half of the width?" |
| Any other length | what the lines measure, when their scale is sure | "measured from the left edge of the front view", with the number, its error, and the number that was taken |

One rule, in Rust, for the importer and the page: [lack.rs](../../plugin/src/build/lack.rs) says what can be taken, [assume.rs](../../plugin/src/assume.rs) takes it. Nothing is taken as long as the drawing itself gives a part. When there is no part all the same, nothing of it stays, and the person reads the question with the reason why it was not taken.

Equal are also round corners that the file draws a hair apart, because it rounds its places (#127, proposed in its pull request). The limits are those for a count or `TYP` ([alike.rs](../../plugin/src/build/alike.rs)): no more than 3 % between the largest and the smallest, and less on a large sheet, so never R5 and R5.2. The part then also says that they are drawn "almost alike". Whole circles have to be drawn exactly alike, and the outer round of a bent wall is never one of them: its radius follows from the wall.

## What speaks against it

Each of these makes it a question again:

- **A text** anywhere on the sheet that says that it is not to scale, or that nobody shall measure on it: `NOT TO SCALE`, `NOT TO BE SCALED`, `DO NOT MEASURE`, `N.T.S.`, `SCALE: NONE`, and the same in the other languages of the sheets that were seen. Also when the label `SCALE` and its `NONE` are two texts, or when the scale in the title block is `NONE`. It does not stand against [half of a printed width](301-slots.md), because nothing is measured for that; neither does a size that does not fit its lines.
- **A size that does not fit its lines** in that view. It stands against all three: in a view that is stretched, or that has a piece broken out, what looks even or equal proves nothing either.
- **Another size.** A size of the drawing always wins, also one for reference. When one for reference does not fit the others, so that it cannot be used, and the missing place can follow from it, that is a question which names it. A round with a size of its own keeps it.
- **Another width of line:** one of the equal rounds is drawn in another width than the others. It [can be only a mark](201-drawn-holes.md). For the same reason a round without a size that is drawn in another width than the edges is never measured.
- **A count at the size:** `1X Ø6` is not for all of them. The reader says that it read a count, also when that is 1.
- **A dimension line whose number could not be read,** when it can be about what is missing. The drawing gives a size there, and only the program does not know it. (With "Build it, and mark each guess" a length or a round is measured all the same, [below](#when-one-size-is-missing).) One to the middle of the view stops the first assumption, and one across one of the equal rounds the second. One that runs along the view stops all measuring that way, because the place can follow from it. This holds for each view that shows the same axis of the part: depth runs up and down in the view from above, and from left to right in the view from the right.
- **A size that was seen and could not be used,** in the same way. One at another place is not about it. One without a line can be about anything of its kind, but a number that is surely larger than the whole view is no place and no round in it. An angle never is. What a number without a line and without a sign says about equal rounds stands [below](#a-number-without-a-line-beside-equal-rounds).
- **A file of sizes without its drawing.** It does not say what else stands on the sheet, so nothing is assumed from it.

### A number without a line beside equal rounds

*Proposed for [#537](https://github.com/mkinney/pdf2sc/issues/537), not decided.* A plain number such as `53` whose line was not found is often a length of the outline, or a number of the frame. It stops the guess for equal rounds only when it can be the size of one of them ([about.rs](../../plugin/src/build/about.rs)):

- **by its sign:** it is a diameter or a radius, wherever it stands;
- **by its place:** its text is no farther from one of these rounds than two heights of its letters;
- **by the lines:** it is within a quarter of the diameter or of the radius that they are drawn with. This is wide, because a hole that is drawn as large as its neighbours and is not shows it only by its number;
- **in doubt:** nobody knows its value, its place or the scale of the view. The place is not known either after one view was set in line or an enlarged detail was put back, because nobody knows to which view such a number belongs.

Else the guess is made with its mark, and the number has its row in the report: "its line was not found. Compare it". The same holds for a round without a size that is measured after a yes. For the place of a hole and for a length nothing changes: there such a number can always be the one that is missing.

**What can go wrong:** the number is the size of one of the rounds, stands far from it, and is off by more than a quarter from how that is drawn. Then the part is wrong, and has its mark "is it for all 4 equal rounds?".

The sheets are in [tests/unused/run.py](../../tests/unused/run.py).

## One note about a chamfer

Proposed for [#188](https://github.com/mkinney/pdf2sc/issues/188). `2 X 45°` often stands once on a sheet, and several edges are drawn with it. It is taken for all edges at 45° whose legs are drawn within 0.3 points of its size. This moves nothing on the drawing: an edge that is drawn larger or smaller has no size, and stays a question.

It is a question, too, when

- the sheet or the person says how many there are, and the views show another number;
- a text of the sheet names 45° and says more than a size and a count, such as `BOTH ENDS`, because it can say which edges are meant;
- the sheet is not to scale, a size does not fit its lines in a view with one of these edges, or the file of sizes comes without its drawing.

Two notes with the same size and no count are for two edges, and nothing is asked. When more are drawn, the first one is taken for all of them. The part goes by the first note, and the report says that a change of the second one changes nothing.

**What can go wrong:** an edge at 45° that is as large by chance and is no chamfer, such as the side of a groove, gets its size from the note. It is as large as it is drawn, but it follows the note when somebody changes that.

## When the scale is sure

Each size of a view, also one for reference, is compared with the lines that it stands at, along the way that it runs; a round counts for both ways. The scale of a view is sure along one way when

- two different sizes of this view or more agree with each other, and one of them runs that way. Two that are as long are not different: small holes that are drawn larger than they are agree with each other in any scale;
- no size of the view disagrees, whichever way it runs;
- the sizes that prove it have one reading only. A number that was read with doubt can speak against the scale, not for it.

The scale of another view, or the one in the title block, proves nothing here: a detail often has a scale of its own. One exception is [below](#when-one-size-is-missing).

**The limit is 0.2 points of the paper** (0.07 mm), and in proportion more for a length, compared with the longest size that proves the scale the same way. It was chosen from 141 comparisons of a size with its lines on real drawings: 120 were within 0.12 points, one was at 0.25, one at 0.7, and 19 were off by more than 15. So 0.2 lies in the gap between how exactly CAD programs draw and what is not drawn to scale. A limit in per cent would let a long size be off by more than a small step is long.

**A number that is rounded** (*proposed* for [#641](https://github.com/mkinney/pdf2sc/issues/641)): `3.15` inches stands for 80 mm, and its line is as long as 80 mm. So each size allows a range of scales: its number give or take half of its last decimal, over its line give or take 0.2 points. The sizes agree when ONE scale lies in the range of each ([one_scale.rs](../../plugin/src/build/one_scale.rs)). A long size has a narrow range and counts for most.

- This comes after the exact comparison: what agrees without it is measured as before. Where rounding is needed, what is measured can be off by that much more.
- When all sizes but one agree four times better than they have to, and they are three or more, they say the scale, and the other one cannot hide in the slack of each.
- A whole number of mm is exact as a rule. It counts as rounded, by half a mm, only when two sizes or more do not fit without that, and not when each way of the paper has an exact scale of its own: then the drawing is stretched. When it is not clear which ones do not fit, as when leaving out 201 or 120 is as good, one of them can be wrong: nothing counts as rounded then. The same number with a line as long, as the length in two views, counts once: it is one mistake. On a sheet that leaves out the zeros at the end it is as exact as the finest number.
- The built part is laid over its drawing by the same rule ([look_rounded.rs](../../plugin/src/build/look_rounded.rs)): what a size says goes to where this size is marked, when its line is as long as rounding explains, and the limits of the look stay.

What can go wrong:

- **Numbers with decimals:** each may be off by its rounding, and the scale is free within what all of them allow. So a wrong number can pass without a word when it is off by its rounding and a little more, as far as the lines of the others let the scale move.
- **Whole numbers that count as rounded:** there the short sizes let the scale move by up to about 1 %, and a long number can move with it. In a test a bar of 199.94 mm that said 202 still gave a part: 2 mm off, four times what rounding explains. A scale in the title block that says otherwise is not asked. So **a part by this rule always has a mark**, also when all its numbers are right: "check this" stands at the size that is farthest off its line by the scale of the others, with what its line says ([off_line.rs](../../plugin/src/build/off_line.rs)). It stands on the page, in the importer and in the panel. The size that is named is most often the wrong one, and not always.

**On a picture the limit is 0.4 pixels** of the picture, before it is made larger for reading (*proposed* in [#405](https://github.com/mkinney/pdf2sc/pull/405)). Its page has no size of its own: it is made so large that the letters of the sizes are as high as usual. So 0.2 points were another number of pixels on each sheet, and the same lines could be measured on one page and not on another. On made-up pictures at 100, 150, 200 and 300 dots per inch, 1567 lengths were compared with their lines. In pixels they are about as exact at each resolution: 95 of 100 were within 0.31 to 0.41, and 98 within 0.55 to 0.68. In points the 95 were within 0.22 at 100 and 0.09 at 300. A level line stands where the middle of its ink is, also between two rows of pixels; before, it stood on a whole row, and a length could be off by a whole pixel.

### When one size is missing

For [#469](https://github.com/mkinney/pdf2sc/issues/469). One missing size stopped the whole part, although the lines show it. The owner [decided on 2026-12-31](https://github.com/mkinney/pdf2sc/pull/494#issuecomment-8276444573) that it may be measured with the scale of another view, and at a dimension line whose number could not be read, both only with "Build it, and mark each guess". The rule for a size with two limits is *proposed*, and so are the numbers in all three and [what the mark names](#what-else-the-sheet-says-stands-in-the-mark). The three rules:

- **A size with two limits** (*proposed*; or one that may be off one way only) is drawn by a CAD program at either limit, or at the plain size, which can lie outside of both ([#376](https://github.com/mkinney/pdf2sc/issues/376)). When the sizes of a view do not agree, the plain ones have to agree without those with limits. A size with limits whose line fits its number is a witness as before. The line of any other one has to lie between its limits, or outside of them by no more than they are apart. Else the scale is not sure, as before ([sure_scale.rs](../../plugin/src/build/sure_scale.rs)).
- **The scale of another view,** only with "Build it, and mark each guess", and only for a view whose own sizes do not say the scale that way. The two views show the same axis of the part, are drawn as long along it within 0.4 points, and stand in line when they lie side by side. The sizes of the other view have to prove its scale along that axis. A size of the view itself that does not fit forbids it, and so do two such views with different scales ([other_scale.rs](../../plugin/src/build/other_scale.rs)). It is not used when the person typed a thickness, or when words of the sheet are known to speak of one, also when they could not be read as a size, such as `T = 8`, `t8` or `8 THK HOT ROLLED` in the field MATERIAL: what is typed wins, and what is written is a question. Words that the program does not know [stand in the mark](#what-else-the-sheet-says-stands-in-the-mark). Each measured size says from which view its scale is, also the depth of a drill.
- **A dimension line whose number could not be read** no longer stops a length or a round from being measured there with "Build it, and mark each guess". The web page has no such choice, so it stays a question there, also after a yes to one line that does not fit. The mark says that there is a number on the drawing, and that it counts. What only looks even or equal stays a question, and so does everything with "Stop and tell me". So does a sheet that names its sizes by letters and has their numbers in a table: they are often for several parts, and the lines are true for one of them at most. Such a sheet gets no scale from another view either.

`NOT TO SCALE` and the like forbid all three.

**What can go wrong:** a view that was stretched one way, without a size of its own and without a word about it, is measured by the scale of its neighbour. The size has its mark, and the mark names the view that the scale is from.

### What else the sheet says stands in the mark

*Proposed for [#469](https://github.com/mkinney/pdf2sc/issues/469).* No list of words knows each way to write a thickness: `10 PLATE HOT ROLLED` was not understood, the thickness was measured as 12 mm, and nobody was told of the 10. So the mark of each length, diameter, radius or depth that was measured because no size was read for it names every text of the sheet that has a number and was used nowhere, as it was read: `The sheet also says "10 PLATE HOT ROLLED": is that this length?` ([also_said.rs](../../plugin/importer/src/also_said.rs)). First those with a word for the stock and the field MATERIAL, then those with a word for a thickness, then the rest. Each rule judges the whole text, however long it is. Only where a text is shown it is cut, and what is shown has its number in it: in the mark one of more than 90 letters keeps its numbers, the words beside them and its beginning ([brief.rs](../../plugin/importer/src/brief.rs)). The mark names three and says how many more there are. When more than three were found or something was cut, a row of the report has all of them, whole. The known words only give this order, and decide as before what is a question; they never decide that a text is left out.

Not named is only what the reader knows as something else:

- a size that was seen and could not be used: when it can be this one, nothing is measured, and else it has its own row in the report;
- a size, and the note that gave the thickness or says that all holes go through: they are used;
- the scale, the drawing number and the revision in their fields, a date with its whole year, and the number of the sheet (`SHEET 1 OF 2`);
- a tolerance, a surface sign, a number in a circle; what the reader takes for a finish, a hardness, a heat treatment, a coat, a torque or a weight, but only when nothing but its own value stands in it: one word and one number, or one from-to (`Ra 3.2`, `58-62 HRC`, `ZINC 8`). This goes by no list of words. A longer one is named (`ANNEAL 3/8 HRS`, `3/8 HRS, ZINC .0002`), and so is a number before a unit of torque, force or pressure, because `10 BAR` is stock too;
- the field MATERIAL or the name of the part when each number in it belongs to a word, has four digits or more before its point, or stands behind a letter: `6061-T6`, `A36`;
- a text whose only number is its own place in the list: `2. PAINT GRAY`.

**When in doubt the text is named:** one too many costs a look. An angle that was measured names nothing. The web page measures with a list that the person says yes to, and has no such mark.

## The number that is taken

- What was measured can be off by the same 0.2 points, in mm of the part. When that is more than 0.25 mm, nothing is measured: one whole mm could not be told from the next. On a sheet that is looked at larger for its small sides ([#78](78-nothing-left-out.md)) both limits count on the larger sheet, so they are up to 32 times finer; this is done only for a file whose lines meet to 0.004 points.
- A neat number is taken when it lies within that error: a whole or half mm; in inches a fraction down to 1/64, or a tenth or a half tenth. The step has to be four times the error or more, or almost every length would be near a neat number. When a fraction and a decimal are both possible, neither is taken.
- Else the number has only the places that the lines can tell.
- It gets no general tolerance: that one is for the sizes of the drawing.
- The mark says both: "The lines measure 30.05 ± 0.09 mm, and 30 mm was taken."
- Where a round with a size meets a slanted edge with a bend, only one place of that corner is measured, the one that moves it least, and the other one follows from the round: two neat numbers would lie beside it. When both are measured for another reason, the round goes before one of them, as long as they differ by no more than 0.2 mm. More, or two sizes of the drawing that do not lie on the round, stay a question ([round_ends.rs](../../plugin/tests/round_ends.rs)).
- A length is measured from the nearer end of the view that has a place, so that errors do not add up. At most 40 things are taken for one part by itself: nobody checks more. For more the page [asks, with one list](201-asked.md), and the importer goes by [what is chosen in its form](188-asked-in-solidcraft.md#one-drop-one-part).

## What the look at the finished part lets pass

*[Decided](https://github.com/mkinney/pdf2sc/pull/283#issuecomment-8193642469) for a view without its hidden lines; the two others are proposed in the same pull request.*

The finished part is compared with every line and size of its drawing. Three differences are none ([#188](https://github.com/mkinney/pdf2sc/issues/188)), and the first two are said:

- **A length that is printed rounded.** Where a round meets an edge, the corner follows from the round, and the sheet can give the way to it as `12.7` where it is 12.679. The length may differ by half of its last decimal, and by 0.05 mm at most. The size says "check this:" and how long it is on the part. Not for a whole number, a fraction or a size with a tolerance of its own. The corner then lies exactly on the round, also when the number is off by less than 0.004 mm. Only when the round is by so little too small to reach its side, the given place stays.
- **One view without its hidden lines,** when other views have theirs: a CAD program can leave them out of one view. Each hidden edge of the part in that view has to be a visible line in another one. A view with some hidden lines has to have them all, and a floor that is only asked about has to be drawn. The part is built, and the report names the view under "Assumed". That is a guess like any other, so the name of the design gets `CHECK: ` for it ([#263](https://github.com/mkinney/pdf2sc/pull/263)). A section is not named: it has no hidden lines as a rule.
- **A long cross in the middle of a hole,** up to three radii and 7 points from its middle; on a fine picture the 7 are [as many more pixels](163-pictures.md) as for any middle line. It has to be even about the hole, or it could be the middle line of something else.

### What else explains a view without hidden lines

*For [#374](https://github.com/mkinney/pdf2sc/issues/374), [accepted](https://github.com/mkinney/pdf2sc/pull/402#issuecomment-8252239939).* A hidden line of the part in a view that shows none is also explained by

- **a hidden line of another view,** when the sheet has hidden lines there: that view has to have them all, so they have been compared;
- **a note at the hole** that says how deep it is: for the floor of that hole, on a sheet without any hidden line too. Only the height is compared, so it also explains the floor of something else at the same height;
- for a hidden circle: the same circle in a view from the same or the other side, or both of its sides, in one view across when it lies about the axis of a turned part, else in the views across both ways.

The dashed circle of a thread about its hole is the sign of the thread. It does not make a sheet one that shows its hidden lines ([look_thread.rs](../../plugin/src/build/look_thread.rs)). A view with some hidden lines still has to have them all. **What can go wrong:** on a sheet without any hidden line nothing but the note says how deep the hole is, so a wrong number there gives a wrong depth. The design has its mark `CHECK: ` then, as for each sheet without hidden lines.

### What a view without hidden lines proves

*Proposed in the pull request that adds this part, not decided.* Since one view may lack its hidden lines, that a line is missing there says little. So a view proves that something is **not** there only when it shows hidden lines of its own, or when what is missing would have to be seen in full lines. On a sheet without any hidden line it stays as it was: "Assumed" says it once for all of it. Three rules asked less before:

| The rule | What the view can lack | Then |
|---|---|---|
| [A line that only divides a face](90-what-follows.md) is left out ([divided.rs](../../plugin/src/build/divided.rs)) | a face behind the other half that leans back | the line stays a question, unless there are views from both sides |
| A window goes through, when all its sides are also those of something else and one view more shows no floor ([windows.rs](../../plugin/src/build/windows.rs)) | the floor of a pocket | it is a question |
| The walls of a hole go from face to face in a view from the side, and a line crosses them inside the part ([walls.rs](../../plugin/src/build/walls.rs)) | in the view of its end, a second hole from behind: both can end at that line | another view has to show the walls without such a line. Else [only the view of its end shows it](201-always-a-file.md#a-hole-that-only-the-view-of-its-end-shows) |

The tests are in [silent_views.rs](../../plugin/tests/silent_views.rs).

## A diagonal between two holes

*Proposed, not decided.* Four holes in a square are often given by their diagonal, and no text says at which angle it lies. It is taken as 45 degrees ([diagonal.rs](../../plugin/src/build/diagonal.rs)) when

- its two marks lead straight to the middles of two whole and equal rounds, and to no other pair in any view;
- those two middles are as far apart one way as the other, within 0.4 points of the paper.

Then each way is the length x sin 45 degrees, so a new value moves the holes. When a round stands in the middle between the two, within 0.2 points, they are put evenly about it, and the mark says so. All that speaks against the other assumptions speaks against this one, and like the middle of a view it is taken only where the program may take what looks even. Else it stays the question "a length that lies aslant".

## Not assumed

- **Flat parts from a picture, and outlines that go by angles** ([31](31-outline-to-part.md)): there a person answers each question on the page.
- **The panel for a part in an open design:** it goes by the file of sizes.
- **A diameter or a radius,** also one that a turned part shows only from its side. It [may be measured](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8171675093) by the same rule, when the scale is sure, and marked "check this:". A diameter from the side is measured from the edge above the axis to the one below, and the given diameters are compared with their edges there, as sizes that run up and down. Nothing does that by itself: a round without a size is taken only after [a yes to the list of all of them](201-asked.md). So is the hole of [a thread that no table has](62-tap-drill.md#a-thread-that-no-table-has).
- **Rounds that their view shows only dashed** (#110): what speaks against it is looked for at the full lines.
- **That a row or a circle of holes is even about the middle,** except for the two holes of a diagonal about the round between them. Their places are measured like any other length, or asked for as before.

**What can go wrong.** A hole that is meant to be a little beside the middle, by less than 0.2 points of the paper, is put into it. A break in a view that no size spans, drawn without a break line, looks like a shorter part. A drawing with a wrong size and lines that fit another one is measured as it is drawn. That is why each number is marked, and the finished part is compared with all lines of the drawing as before. SolidCraft's picture leaves out an edge where two faces meet with only a slight bend. A line of the drawing there counts as one of the part when another view of the built part shows the bend, and the part has a corner at both ends of the line ([look_bend.rs](../../plugin/src/build/look_bend.rs)). It is not asked then whether that edge is seen or hidden.

**Dropped.** To measure with the scale of the title block when a view has no size: views and details often differ from it. To give a measured number as it is, without a neat one: 29.97 is no size that anybody meant.

**Cost to change.** Small. No file format changes; the numbers above stand as constants with a name.
