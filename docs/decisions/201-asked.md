# 201: Three questions, when the sizes alone make no part

**Status:** that a part is built although one line does not fit is [decided by the owner](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8168419797). That the importer does not wait for a yes is [decided later](188-asked-in-solidcraft.md#one-drop-one-part). All else is **proposed** in the pull requests that add this file and its parts: the other two questions, each number below and the order of the questions.

| Question | When | What a yes does |
|---|---|---|
| "Is this one flat plate, cut right through? How thick is it?" | one view would make such a plate | the part is made from that view |
| "The page found no numbers for 50 sizes, and the lines of the drawing show them. Take them all?" | with these sizes there is a part, and there are more than 40, or a round is among them | each of them is taken from the lines and says "check this:" |
| "One line does not fit the others: ... Build the part all the same?" | without this one line the part looks like the whole drawing | the part is built, and the sizes that lead to the line say "check this:" |

On the page nothing of it happens without the yes. One rule for the page and the importer: [first.rs](../../plugin/src/first.rs), [plate.rs](../../plugin/src/plate.rs), [measured.rs](../../plugin/src/measured.rs), [look_odd.rs](../../plugin/src/build/look_odd.rs).

- **The page asks,** at most three questions in a row, then whether to go on. "Back" shows the question before, with the answer that was given.
- **The importer cannot ask:** SolidCraft shows its form before the drawing is open. So it [builds with the fewest guesses and marks each](188-asked-in-solidcraft.md#one-drop-one-part). With "Stop and tell me" it builds nothing, the report asks, and the person opens the PDF again.
- **The panel for a part in an open design** does not ask. It goes by the file of sizes, and none of the three answers is ever in that file.

## Which question comes first

The page and the importer go by [one order](../../plugin/src/first.rs):

1. The thickness, when there is one view and the thickness alone makes a part.
2. The plate, when all other views show only its edge. Then a yes loses nothing.
3. How the views stand, when the sheet does not name its projection and [its full lines do not say it](201-always-a-file.md). With the answer there is a part, and a plate would lose what the other views show.
4. All missing sizes in one list, when with them there is a part.
5. The plate that is made from one view alone, and one length that is missing.

How deep a hole is, and a number that nobody could read, come before the plate: the plate would hide the question.

The page asks one after the other. With "Stop and tell me" the importer has one form, so its report names the thickness together with what comes behind it. Its form has no field for a single length, so there the plate or the list comes instead.

## One flat plate

The part is made from one view. What the other views show and the plate does not have is named: these views, and their sizes. A thickness that stands at the edge of the plate in another view is offered on the page. The importer uses it when the person types none, with "check this:". When the edge has no number, or more than one, the report says to type it. When another number was typed with "Stop and tell me", one sentence has both ways: leave it empty for the number at the edge, or type the other one again. **What the person typed counts.** When the edge says another number, the report names both, and the thickness says "check this:".

It is not asked when the sheet says something else:

- Another view that shows how thick the part is has a slanted line, a round, a step or a channel in the lines of the edges ([#382](https://github.com/mkinney/pdf2sc/issues/382)). It counts wherever it stands, also beside the front view and not in line with this one. It is known by its length: one of its two ways is as long as a side of this view. When both are, as on a block that is as high as it is deep, it counts too, unless it has the same lines as this view, mirrored or turned: that is the other face. Then the importer does not try the plate either, also not with a typed thickness, and when the views make no part, the report names the view that shows it.
- Another view in line with this one shows a round, or a slot whose side ends inside the thickness.
- The same in dashed lines: a wall or a floor that ends inside the thickness, a round, or the point of a drill.
- A dashed round alone in the view itself: a hole from behind that ends inside.
- The view is hatched. A section is no view of the face.
- A smaller round lies inside a hole. Of it nothing would be left.
- A size goes beyond the view on both sides and belongs to nothing that was seen: there is more of the part.
- A text speaks of a depth, such as `BORE DEPTH 5` or `BLIND`.
- The view is smaller than half of the largest one.

A real plate with a bevel or a groove that its views alone do not make is a question now: the plate would come without it. So is a plain block that is as high as it is deep, when a view out of line shows the walls of its hole: nothing says which way of that view is the thick one. A line in a thinner pen than the edges is only named, as before.

**What can go wrong:** the part has a step which no view and no word shows, or only a view in another scale. The report says "because it was made as one flat plate".

## What the lines show

Up to 40 missing lengths are [measured without a question](201-assumed.md), each with its mark. The list is for what goes beyond that: more than 40 things, and rounds without a size. It is the same measuring, with the same rules for when the scale is sure, the same numbers, and the same things that speak against it. A size of the view proves the scale for a round, whichever way it runs.

The list has all sizes that the part needs from the lines, also those that would be taken without it: the person sees them all before the yes. The depth of a drill behind its thread and the angle of its point are shown there as what they are, `a drill, 20 mm deep` and `the point of a drill: 118°`. The page writes no size for them: a yes is for them too, and the builder takes them at their thread, with their marks ([#371](https://github.com/mkinney/pdf2sc/issues/371)). When nothing else is missing, the list is not asked for them alone. When measured sizes do not add up, even by a hundredth of a mm, there is no part.

## A middle line without a round

*[Decided by the owner on 2026-12-31](https://github.com/mkinney/pdf2sc/pull/451#issuecomment-8268539584) ([#384](https://github.com/mkinney/pdf2sc/issues/384)).* Such a line stopped the part before. Now the finished part is compared with each straight chain line of its views, inside of them and beyond ([look_chain.rs](../../plugin/src/build/look_chain.rs)):

| The line | Then |
|---|---|
| is a side of a closed box of four, and no corner is the middle of a round | nothing is said: a frame for a note |
| goes through the middle of the outline, or between two equal holes that lie evenly about it | nothing is said: both sides are alike |
| belongs to a round of the part | nothing is said, as before |
| is none of these, and another view shows that nothing is there: it looks along the line, the sheet has hidden lines in one of the two views, and no middle line stands at that place | a remark under "Not in the part" |
| is none of these, and no view shows it | a mark: the sizes that lead there say "is a hole missing near it?" |
| crosses another one inside of the view, and the part has no hole there | the same mark, at the sizes of both ways |

**When a crossing counts.** Both lines have to lead there. One that belongs to nothing does. One through a row of holes does when it goes on past its last hole. One that shows that both sides are alike does when the other line belongs to nothing, or when it has holes itself, goes on past them, and the holes on the other line are not even about it: then the one that is missing is the one that would make them even.

**What still stops the part.** A round chain line through no holes. A line along the middle of a bar that is as high as it is deep, when the line ends inside of the view and no view shows the end of the bar: it could be round. When the line goes on beyond the view, nothing is said, as before. And with "Stop and tell me" each place that would get the mark, whichever way built the part.

**What a person sees.** A part instead of a question, and where a hole can be missing "check this" at the sizes that lead there, or no part with "Stop and tell me". The importer and the web page show this mark at the sizes. The panel in SolidCraft compares the part when it is built, so there the message after that names them: `Check`, the sizes and "Is a hole missing?".

**What can go wrong.** A hole that is missing on the drawing in the middle of an even pattern, or in a row whose line goes on far beyond the view, is missing in the part too, and nothing is said, because nothing tells the sheet from one of a part without that hole.

## One line that does not fit

Only a line that is there and should not be: when it is taken away, and nothing else, each view looks like the part. The question names the view, how long the line is and how far from its end, and the page lights it up. The view has the number that its sketch has in the browser of SolidCraft, such as "View 2 (from above)". A yes is for that line only. When another line does not fit after a change, it is asked again.

**In the importer nobody has seen the line before the part is there.** What keeps it from being silent:

- The first line and the first rows of the report are the line: where it is, and what the other views show. The name of the design begins with `CHECK: `.
- Each size that leads to the line says "check this:".

Not asked: a line that is missing, or one at another place than its size says. The builder refuses these before it compares, and that stays.

**Cost to change.** Small. No file format changes.
