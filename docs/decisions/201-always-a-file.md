# 201: A SolidCraft file also without a part

**Status:** proposed in the pull request that adds this file, for [#201](https://github.com/mkinney/pdf2sc/issues/201).

**Status of the rule for [#375](https://github.com/mkinney/pdf2sc/issues/375):** [accepted by the owner](https://github.com/mkinney/pdf2sc/pull/402#issuecomment-8252239939) on 2026-12-31. When a drawing does not say whether it is in first-angle or third-angle projection, SolidCraft may build the part without asking, if only one of the two gives a part with all lines of the drawing (then marked with `CHECK:`) or if both give exactly the same part.

Most drawings of strangers give no part. Until now the importer then showed the sheet with all its lines at the size of the paper, and the web page saved nothing. Now both give what was read, for the person to go on with:

| What | How |
|---|---|
| the outline of each view | one sketch for each, in true size, [on its own plane](360-one-or-several.md): from the front, from above and from the side round one corner. Where it is not sure that views are of one part, they lie side by side as on the sheet. The lines are real ones and share their corners, so most outlines can be extruded as they are. Dashed lines inside a view are for construction |
| the sizes | parameters, as with "Review first", and [dimensions of the sketches](#the-sizes-in-the-sketches) |
| the drawing | the picture, as large as the sketches, visible under them. In the importer all its lines are a hidden sketch too |

**It is no finished part, and says so** in the name of the design ("NOT A FINISHED PART, only sketches and sizes"), in the name of each sketch, in the first line of the report, and on the page also in the name of the file. There is never a body in it. SolidCraft calls a design after its file once it is saved; the sketches keep "(no part)" in their names.

## How large the sketches are

`plugin/src/sketches.rs` decides it, for the importer and the page alike:

1. **The sizes say it:** two or more agree with their lines, and they are more than half. Then a view is sure when most of its own sizes agree too, or when it has none and lines up with a view that is sure.
2. **Else** the known length of the file, then the scale in the title block, then the paper at 1:1. No view is sure then.

**No view is sure while the unit is not known,** also when it is only likely by its signs or was filled in as last time: in a wrong unit the sizes agree with each other just as well, and all is 25.4 times too large or too small. The report has a row about the unit then. A unit that a person chose against the drawing counts as not known here, in the importer and on the page: the drawing names the other one, both, or one that is not read, such as centimeters. That is so too when the choice was made on another page of the same PDF.

A size speaks for the scale of a view only when its ends are at places of that view. Any other size near it can only speak against it.

A view that is not sure is called "?? check this: size of view 3". That is so for a detail in another scale and for a picture seen aslant.

## The sizes in the sketches

*Proposed in the pull request for [#359](https://github.com/mkinney/pdf2sc/issues/359), not decided.* A size that was read, belongs to a view and ends at two places of it is a dimension of its sketch, about where the drawing has it: a length across, up or along a slope, the distance between two slanted lines, a diameter, a radius, an angle. Its number is the size in Parameters: where it drives the sketch, change it there, and the outline follows. `plugin/src/sketches/` does it, for the importer and the page alike.

- **The sketch can always be solved.** A size drives the sketch only when it says something that the lines and the sizes before it do not say. One that the others give already only measures (a driven dimension), and the report names it. Of too many sizes the doubtful one only measures, and one for reference does so before all others.
- **A size that does not agree with its line or with the others never moves anything.** The sketch keeps its shape, the dimension shows what the sketch has, not the number of the drawing, and the report says "Check 88 mm: the sketch has 84 mm there". So it is in a view that stays as it is drawn: there its sizes are compared with each other and with the lines. When the lines have the odd number too, or the view has another scale, the row says "the other sizes say 84 mm". Sizes that would take too much work to compare are named as not compared.
- **Only what no size holds stays fixed,** and the report says how many places that are. One corner is always fixed, or the sketch could slide. An edge that is drawn level or upright stays so.
- **The mark stands at the dimension too:** the parameter of a doubtful one is called `check_this_d3`, because a name in SolidCraft has no `?`, and its comment has the reason.
- **A view in another scale has no dimensions** when most of its sizes do not fit its lines, and its sizes are only in Parameters. So is a size whose two places are not found. The report names them.
- **A view stays as it is drawn, and its sizes only measure, when it has more than 100 places, or when working out which place follows which goes beyond the limit of work for one view or for the whole sheet.** The work is counted and not timed, so a drawing gives the same sketches on each computer. The views that a size can move come first, and the simple ones of them before the full ones, so no other view takes the work from them.
- **What does not move is said.** A view that no size moves has a row. What no size holds beside that, single places and views without any dimension, stands in one row for all views, with the list behind it: a report is short. That a size moves the outline is said only when one does. The importer says it in its report, and the page above its button before the save, from the same count and with the same rows.
- **When all sizes of a view agree with its lines,** two of them, or one where the sheet's other sizes give the scale, make it sure, and its name does not say "check this". The unit has to be known for that, as before.

## What is taken here, and never for a part

- **The unit,** when the drawing does not name one for sure. A part [stops there](187-unit-from-the-sheet.md). For the sketches the one is taken that fits the scale of the title block, or that has more signs. Each size says "check this:", and the report has a row that names the unit. A drawing in cm, m or feet gets its sketches by the scale of the title block, and no sizes.
- **More lines than a file of sizes can hold.** The importer has them all, and sketches need no such limit. A view of more than 4000 lines, with its dashed ones, is no sketch.

## Turned parts as strangers draw them

- **Which end a view shows,** on a sheet that does not name its projection. The solid is the same either way, as far as the side view shows it: on a sheet without hidden lines, a recess in one end that is as wide as a step is not seen, and the result then only says "Assumed: nothing is hidden". When both ways give the same steps, and the circles of each end view are exactly those that are seen from that end, the part is built and nothing is asked (`plugin/src/build/which_end.rs`). When the circles fit no end, it stays a question.
- **A part that is one outline drawn out straight,** with nothing but cuts that go right through, such as a standing pin, a plate with holes or an angle bar ([#188](https://github.com/mkinney/pdf2sc/issues/188)), on a sheet that does not name its projection (*proposed, not decided*). It is its own mirror image, so both projections make the same part. Only its views differ: an edge that is seen from the one side can be hidden from the other. So the part is built, and nothing is asked, in the projection in which each view has the full and the dashed lines that the part has there (`plugin/src/build/straight.rs`); when both fit, in third angle. When neither fits, the question stays as it was. On a sheet without any hidden line, an edge without a line fits only when it is hidden from both sides. A floor, a step or anything else that one side alone has stays a question.
- **From which side the views of a plate or a block are seen,** on a sheet that does not name its projection (*proposed, not decided*). Here third-angle and first-angle projection can give two parts, one the mirror image of the other. An edge that runs from end to end of a view in a full line has nothing before it, and the view beside it shows on which side that is so. When all such edges are seen in one projection, and at least one of them is hidden in the other, the part is built that way, and the report says "Assumed: the views are in third-angle projection, which the sheet does not say" (`plugin/src/build/which_side.rs`). When both fit or neither does, and when one of the views is itself a section, it stays a question. A section that is not one of the views, because it is drawn in another scale, does not stop this rule. What can go wrong: a sheet that draws hidden edges in full lines gives the mirrored part, or a question.
- **A diameter beside the end view,** with a straight dimension line above, below or beside it, counts for the circle that is as wide there.
- **What the views alone do not tell** ([#375](https://github.com/mkinney/pdf2sc/issues/375), [accepted](https://github.com/mkinney/pdf2sc/pull/402#issuecomment-8252239939)), when a PDF is opened in SolidCraft. The importer makes the part in both projections and compares each with all full and dashed lines of the sheet (`plugin/importer/src/either_way.rs`). When only one fits, and lines are what speaks against the other one, that one is built, and the report says "Assumed: the views are in third-angle projection, which the sheet does not say". When both fit and are the same part, it is built and nothing is asked: the same means to 0.000001 mm, since both come from the same sizes, so a hole that stands just beside the middle makes two parts. When both fit and are two parts, it stays a question. This rule comes only where the one above, from the views alone, gives no answer. **There a sheet with a section always stays a question:** the section cuts away what would hide an edge, and many sheets do not draw what lies behind the cut. That holds also when the section is not one of the views, because it is drawn in another scale or lies elsewhere on the sheet: four or more slanted full lines side by side, anywhere on the sheet, count as its hatching (`plugin/src/build/hatched.rs`). Hatching in groups with wide gaps between them, or only a few lines in pairs, is not always seen. An area that is hatched for another reason keeps the question too. When neither fits, the report says what stops the part and not that the projection is missing: first what has nothing to do with lines, such as a size that is not there. When one fits and the other one is stopped by something else than a line, it stays a question too, and so it does when the one that fits has hidden lines that the sheet leaves out. What can go wrong: as above, a hidden edge that is drawn in a full line.
- **The usual projection of a sheet in inches** ([#636](https://github.com/mkinney/pdf2sc/issues/636), [accepted](https://github.com/mkinney/pdf2sc/pull/653#issuecomment-8303629155)), when a PDF is opened in SolidCraft with "Build it, and mark each guess". When all of the above ends in the question about the projection, a sheet in inches is built in third angle, as is usual in the US (`plugin/importer/src/usual_way.rs`). The name begins with `CHECK:`, the parameter `drawing_projection` says "check this", and the first line of the report says "Built in third-angle projection, which the drawing does not say. If it is in first angle, the part is mirrored." The first row says it too. So two parts that both fit are no longer a question on such a sheet. **"In inches" means the unit that its sizes are read in:** the one that the sheet names, the one that was taken with a mark when it names none or two, or the one that the person chose. So a sheet in mm that is opened with inches chosen counts as one in inches, and one in inches that is opened with mm chosen does not. What can go wrong: a sheet in inches that is in first angle, and shows it nowhere, gives the mirror image, with that mark. It stays a question on a sheet that is read in mm, on one whose words name both projections, on one without a word that has something drawn like the symbol for the first angle which is not accepted as one (its cell touches it, something is in line with it, the symbol for the third angle is there too, or it is drawn too badly for an answer), on one with a section, with "Stop and tell me", in a saved file, and when the part in first angle needs fewer guesses. The same symbol twice in one row is a question for either angle, though nothing contradicts it: the circles of the one and the cone of the other look like the opposite symbol. "Too badly" has limits of its own (`reader/src/sizes/symbol_limits.rs`), wider than those for an answer: in a PDF corners and middles up to 1 point off, a cone up to 25 % wider or narrower than its circles, and one that is at least 1.8 times as long as each side comes in. What is beyond them, or has a larger circle under 2 points or over 30 in radius, is not seen, and the sheet is built. A slender tapered hole that is seen from its wide end is drawn like this symbol too, so such a sheet is a question.
- **A bore that only the end view shows,** on a sheet without any hidden line, goes through: the next part.

## A hole that only the view of its end shows

**Decided by the owner on 2026-12-28** ([the record](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8157722411)): a bore or a hole that only the view of its end shows, without a depth, goes all the way through, also on a drawing with two or more views. It is marked "check this:" with its reason. Before, [189](189-page-saves-sc.md) kept it a question with two views.

The mark stands at the size of the hole in the design, in the report of the importer, and in the list of the page. The rule is in one place for all of them, `plugin/src/build/unseen.rs`. It also counts for a hole whose walls another view may show, when something else at the same height can have drawn them: if the hole ended inside, its floor would be drawn there.

**What speaks against it.** Then it is a question on the page, with the reason, and no part in the importer:

| On the drawing | Such as |
|---|---|
| a word about a depth that no hole has, wherever the reader put it | `BORE DEPTH .50`, `BLIND`, `NOT THRU`, `DO NOT DRILL THRU`, `C'BORE`, `CTSK`, `↧`, `12 TIEF` |
| a hidden line that ends inside the part there, or one wall that does not go from face to face | a floor, the tip of a drill |
| a section that shows a floor | |
| a section that goes through the hole and shows no wall of it | on a turned part each section goes through its middle. For a plate or a block see below |
| hidden lines on the sheet, and none of them for this hole in a view from the side | |
| a hidden circle at the same height | two blind holes from both faces draw the same lines as one that goes through |
| an outline from the side with a step as wide as the circle | a round boss looks the same from its end |
| a view of the other face without the circle | |
| a counterbore whose step has no depth: the word, or another circle about the same middle | "Does it go through?" is the wrong question then, so the page says that the depth of the wide end is missing |

`THRU` beside the size, typed by a person or read on the sheet, wins over all words elsewhere on it.

**A window, such as a slot with corners** (proposed in the pull request that adds this paragraph; the decision above names only a bore and a hole). It goes through in the same way, and one of its own sizes is marked, but only on a sheet without any hidden line and without a section, with no second view from the same side or from the other one, and when no line in a view from the side ends inside the part at its height. Words about a depth count as for a hole. Else it stays a question. The rule is in `plugin/src/build/open_windows.rs`.

**Which words count.** All texts of the sheet: also those of the title block, comments and stamps in the PDF, and what stands at a size that no part can go by. Left out is only what stands at another hole of the plate or block, because it is about that one. What stands at an outside diameter, a radius or a length counts: the reader puts a text to the nearest size, and that need not be the hole. One text too many costs a question, and one too few a wrong part. The same texts speak against a hole of a part with one view ([#207](https://github.com/mkinney/pdf2sc/issues/207)).

**A section of a plate or a block can lie beside the hole.** It goes through the hole for sure when the walls of another hole in it say where it is cut, or when the sheet has a line for the cut over the view with the hole: beyond the view at both ends, with an edge or an arrow to the same side at each. Then it has to show two walls, or it is a question. When nothing says where it is cut, or it is cut beside the hole, the hole is built and marked. So it is with a cut that goes in steps, or that has only marks at its ends and no line between them.

**The note `ALL HOLES THROUGH`** ([#211](https://github.com/mkinney/pdf2sc/issues/211), proposed in the pull request that adds this paragraph) saves the question for each hole and each bore that has no depth of its own, but only when nothing else on the sheet could speak against it: the builder understands every other text, or knows that it cannot concern a hole (title block, scale, unit, material, tolerance, finish, edges, the number of a note). One text that it does not understand, or more words in the note itself, and the holes still go through as without the note, but each keeps its "check this:", and the report names that text once. So a wrong guess costs a question, and never a wrong part without a mark.

- The rule is in `plugin/src/build/all_through.rs`, and the words that are known in `harmless.rs` beside it. There is no list of words that take a hole out: it would never be complete. A word that can count, narrow, exclude or place something never comes into `harmless.rs`.
- A hole with a depth keeps it. What speaks of a depth, and a section that is cut through a hole and shows no wall of it, are looked for as without the note, for all holes. Each of them is a question.
- Where a hidden line, a step or a counterbore speaks against the note, it stays a question. Where the drawing gives the floor of a hole with its depth, in a section or in the side view of a turned part, the hole is built so deep, its size is marked, and a row names the hole and the note. On a part with one view, two circles about one middle are a step: both sizes keep their mark.
- A saved `.json` file does not have the other texts of the sheet, so there the note saves no question.

**What it cannot see:** a text that is drawn as lines. And the `.json` file of the page has only sizes and notes: a text that the page left out of them is known on the page, and not when that file is opened in SolidCraft.

## The parameter that names the unit

[Asked for by the owner on 2026-12-28](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8156376751): each design that the importer or the page writes, a finished part too, has a parameter `drawing_unit` at the top of the list, with the text `mm` or `inches`. Its note says who said the unit: the drawing or a person. When nobody did, or something on the drawing speaks against it, the note begins with "check this:" and has the reason (`plugin/src/unit_named.rs`).

- It is a text parameter of SolidCraft. SolidCraft lists texts behind the numbers, so it has the star of a favorite, which puts it first.
- It only names the unit. To write another word there changes no size, and the note says that.
- One parameter that resizes the whole design is not made yet. It is the second point of the same comment.

## What is left out

- When the page asks a question (the thickness, a missing place), the button waits for the answer, as before.
- A scan, or a sheet without a shape that goes around something, has no sketches. A sheet whose frame is drawn like the part and does not lie at the edge of the page can be one sketch with its frame; its scale is then marked.
- "Review first" is as it was: the sheet and the sizes.
