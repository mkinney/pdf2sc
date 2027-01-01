# 319: The check draws the part again, and counts what the sizes fix

**Status: accepted**, with one change, in [this comment of #319](https://github.com/mkinney/pdf2sc/issues/319#issuecomment-8224434023); the change is worked in under [The verdict](#the-verdict). What is marked "open" below is not decided. Slice 11 of [#301](https://github.com/mkinney/pdf2sc/issues/301), with the idea of [#323](https://github.com/mkinney/pdf2sc/issues/323). The code is the crate [slices/11-check](../../slices/11-check/README.md); the importer runs it beside `look.rs` ([how](#in-the-importer)).

## The idea

The check is the last guard before a person gets a part. It gets the part as slices 9 to 10b made it, the lines of the sheet, the views and the sizes at their places, and it repairs nothing. It asks two questions that do not lean on each other.

**1. Does the part, drawn again, show the sheet?** A small projector of our own draws the part in each view of the sheet: its edges, and where a round turns away from the eye, each as seen or hidden. The part is told with two shapes only, each added or cut away: an outline with corners that may be round, pushed along an axis, and a round along an axis whose two ends may differ (a cylinder or a cone). A hole, a slot, a groove, a pocket and a round corner are these two. Then four questions for each view, as [look.rs](../../plugin/src/build/look.rs) asks them today: is each seen line of the part a thick line of the sheet, each thick line of the sheet a seen line of the part, each hidden line of the part drawn, each dashed line of the sheet a hidden line of the part. What differs is said in plain words with its view.

**2. What do the sizes fix?** Each number of the part (where a face is, how wide a round is, how deep a hole) is one unknown; what stands at the same place along an axis is the same unknown. Each size at its place is one equation between unknowns. Counting gives three answers: an unknown that no equation reaches is **not fixed**; an equation that follows from the others is **fixed twice**, a question when it does not agree and a witness for each number that it can tell from the next one; and the part must **go by** each size, measured where the size stands. Then each size is moved a little and the part is made again from its formulas: its own measure must move as far, and no other. A size that moves nothing, or moves what another one measures, is tied wrongly, also when today's numbers happen to agree.

A third, small one: **has each number a second witness?** The sheet says how exact it is: most of its sizes fit their lines to some part of a point, and one that is much farther off than those is named with what its line says. A line cannot show a wrong last digit, so the part must go by each size exactly, unless other sizes say the same thing in another way: then each of them may be rounded. Other sizes speak for a number only where they fit it better than the next one, closer than half of its last digit: 14 and 26 do not say 41. And only *another* size does: what follows from a size alone is no witness for it. A number that neither a line nor another size can speak for (a length of a broken view, a depth that no view shows) is marked.

## Why it is right

- **Two witnesses that share nothing.** The lines know nothing of the numbers, and the count knows nothing of the lines. A hole that is moved shows in the lines; two equal numbers at each other's place show only when one is moved.
- **The scale comes from slice 8 and never from the part.** Today the look takes it from the part itself, so a part that is wrong all over can pass.
- **A view is laid where most of its lines fit,** not middle on middle: one wrong length then leaves the other lines in place, and the words name what is wrong and not everything.
- **Few rules, each general.** No rule knows a kind of part. What is no outline (lines of sizes, hatching, centre lines) is told by the pen: thin, or dashes that are not all alike. Where the lines of the sizes have the pen of the edges, a line that the part lacks can be one of theirs: that is a mark, and no question.
- **A dash ends at nothing, and an edge ends at a line.** Simple programs draw each dash as a line of its own, and some with the pen of the edges. So before a view is laid, strokes as wide as the edges that lie in one run, are alike, have gaps that are alike and have free ends between them are put together to the dashed line that they stand for (`dashes.rs`). The tops of equal ribs, teeth or slots lie in such a run too, but each ends at a corner: they stay edges. Two strokes alone are such a line only when their gap is on the sheet three times or more. The pen does not say for sure what these are, so in such a view a hidden line that differs is a mark and no question; an edge that is not drawn stays a question.
- **What is not proven speaks against no part.** In a pen as wide as the edges a short stroke can be a dash, a piece of a middle line or an edge, and no list of patterns tells them apart on every sheet: three repairs each lost another right part. So the rule is the other way round (`undecided.rs`). A stroke is proven to be an edge when it is longer than the longest one of its view that can be a dash, when it is one side of a closed outline, or when it is as long as an edge of the part at just that place. What has another stroke in line with it behind a gap has to end in a corner at both ends for that, as the top of a rib does. All others are undecided: they do not lay the view, they are never a difference, and the view gets one mark, "3 short strokes of the top view could not be told apart, so they were not compared". Where only they could show a line of the part, the mark is "No second check of one place". The same when the proven strokes leave the place of a view open and all strokes together would lay it elsewhere. What is proven is as strict as before.
- **It says how fine it sees.** A size is proved by its line only as far as the sheet is exact. Where the last digit of a number is finer than that, or the next number would fit the line as well, the check marks the size and does not close its doubt.

## The verdict

Fits, marked, or asked. **Asked**: a seen line differs, sizes contradict, the part does not go by a size. **Marked** (the part, with a mark at the size or the place): something is not fixed by a size, a size does nothing or moves the wrong thing, a number does not fit its line, hidden lines could not be compared, the sheet is too coarse for a last digit, a number has no second witness. A doubt that comes in is closed only with a named reason, and only where other sizes say just the same number in another way (14.4 and 26 answer no doubt about a 40, which can have lost its decimal), the part drawn from it shows the sheet and nothing is marked at it; all others go on, and `sheet::lost` holds that none is gone.

What follows from it depends on what the person chose ([accepted](https://github.com/mkinney/pdf2sc/issues/319#issuecomment-8224434023)):

| Verdict | "Build it" (the default) | "Stop and tell me" |
|---|---|---|
| Fits | built, no mark | the same |
| Marked | built, each mark at its size or place, `CHECK:` in the name | the same |
| Asked: sizes contradict, or the part does not go by a size | built by the sizes that agree, the odd one left out and named first in the report, `CHECK:` in the name | stops and asks |
| Asked: a seen line differs | built, the view and the line named first in the report, `CHECK:` in the name | stops and asks |

There is no part in both when no solid can be made, or when nothing says which of the readings is the likelier one.

## In the importer

`plugin/importer/src/again*.rs` make the input of the check from the plan of the builder and the page, after `look.rs` has passed the part. What `look.rs` has worked out about the part it hands over (`looked.rs`), because on a part with many holes that is most of its time. Each adds its marks; none of `look.rs` went. "Fits" takes no mark away: a sheet on which a size is missing fits too, when that size was measured from the same lines.

- **What it closes.** Only the question whether a number is right (it does not fit its line, the sheet has no scale, a narrow reading, a sign), only where other sizes say just that number, and only when nobody doubts those. The report then says which sizes answered it. A hole without a depth keeps its "check this" ([decided](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8157722411)).
- **Which size is left out.** The builder has chosen that before the check runs. The check names the sizes that differ, first; it does not build the part again without one.
- **"Stop and tell me"** asks at the end of every way to a part, also of the one for [places of different height](362-levels.md) (`tried.rs`).
- **How fine a number is written** (`given::last_digit`) is looked up in one place for all of the check, and a decimal comma counts as a point there. The number itself comes from the reader or the person: the check reads none.
- **Not all is compared.** A part or a sheet that the check has no input for gets no verdict, and nothing is closed there. The same for a part of more than 200 bodies, a hole being one: the work grows about with the square of them, and faster near the limit (natively 0.007 s for 100 holes in one view, 0.04 s for 196, 0.19 s for 324). The report then has a row that begins with "No second check"; it is no mark. The size of a thread has no word in it (`Place::NoWord`). A size that begins at a [middle line](90-what-follows.md) or an axis where the part has nothing (`Size::from_nothing`) keeps its place: only "stands where the part has nothing" is no finding there, and the look of the builder answers for where it leads. Its number is held against its line as any other. An exemption names the one kind of finding that it drops, and never drops all that is said about a size. The lines of a thread, a drill that is drawn on through its counterbore, a curve at which a hole ends in a slanted face, a groove or another hole, and an edge that bends by less than 10 degrees are taken as `look.rs` takes them (`again_drawn.rs`): else a right part would be called different.
- **Slip.** A line may lie 0.7 points from its place. A sheet with very small sides is looked at larger (`small_sides.rs`); there a line may be off by 1/500 of the largest view, because the check draws no finer than that where a hole ends in a slope, and never by more than 0.7 points of the page as it came.
- **The web page** compiles the same `part.rs`, and does not run the check yet.

**Open: "too coarse for a last digit".** The text above makes it a mark. The importer does not put it at the size as a new question: it is so on most right sheets with rounded sizes, and each of them would be marked. It still keeps a doubt from being closed. **Open: closing.** On the made-up and public sheets that were counted this rule answered 3 questions, and at each of these sizes another question stays. So no size has lost its mark yet. Whether another reason may close one is not decided.

## Dropped

- **The projector of the importer** (`plugin/importer/src/{solid,edges,shot}.rs`). It belongs to the plugin's package and its steps; a slice is a crate of its own, and a judge of the builder should not be the builder's code. Its idea, to meet surfaces by pairs and to refuse a curve that is no line and no circle, is taken over.
- **A real constraint solver.** Sizes on a sheet give equations of the first degree between places along three axes; counting them needs school algebra. Angles and slanted sizes are outside, and are said to be.
- **A fixed tolerance for all sheets.** A drawing from a CAD program is exact to a thousandth of a point and a scan to half a point.
- **A percent for how sure the check is.** As in the rest of #301: a witness agrees, differs, or cannot see.
- **Repair.** The check names the size that is probably wrong; slices 7 to 10b make the next candidate.

## What it cannot do

- Views from the six sides only; no view from aslant. A section is compared by what is seen behind the cut and at it. A detail is laid, so that its sizes find their places, and not compared.
- Two bodies that meet in a curve that is no line and no circle (a hole across a round bar): "this part has a shape that the check cannot draw", a mark.
- Where a sheet has one width of line, a thin line cannot be told from an edge: then only "each edge of the part is drawn" is asked, and that is said.
- Where dashes are strokes of their own as wide as the edges, a real edge that is drawn broken into equal pieces with equal gaps counts as hidden. Two single dashes whose gap is nowhere else on the sheet are undecided.
- A wrong part whose one sign is an undecided stroke has a mark and no question.
- A feature that is nowhere seen, hidden or sized is not found. A depth that only hidden lines show is not checked on a sheet that draws none; then it is marked unless a size fixes it.
- What is equal along an axis counts as meant to be equal (one middle line, a hole through a plate). A wrong part that is equal there by chance, and fits every line, passes.
- Tolerances, threads, chamfers that are not drawn, texts: no part of it.

**How it is measured**, and the numbers: the [README of the slice](../../slices/11-check/README.md). **Cost to change:** small: the importer is the one user, through `again.rs` and `again_marks.rs`. The verdict becomes a type of `sheet` when slice 12 takes it over the seam, and from then on its change is a decision.
