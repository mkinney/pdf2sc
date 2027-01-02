# 301: Can the drawing exist with the sizes that were read?

**Status:** three points are decided in [this comment of #301](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222): sheets not to scale, rounded chains, and marks a little off. What follows from it for whole numbers stands in [a later one](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8199953700). The rest is proposed.

A misread or wrongly tied size shall be found before a part is built, and the one that is wrong shall be named. Nothing is ever corrected silently: the program says which size it doubts and what its line says, and the person decides.

## What is checked, and where

"No part" is a refusal with its reason. "A mark" is "?? check this:" at the size, with a part. Files are in [plugin/src/build](../../plugin/src/build) unless another folder is named, tests in [plugin/tests](../../plugin/tests).

| Check | Where | When it fails | Test | Missing before, and now |
|---|---|---|---|---|
| **a) Each size against its line** | the reader, for a PDF (`reader/src/sizes/doubt.rs`); `look.rs` on the finished part; `true_scale.rs` only for sizes that are measured; `measure.rs` only for the table of the panel | a mark; no part; not measured; a word in the table | `importer/src/sane`, `measured.rs`, `look.rs` | The refusal said only "a view is larger or smaller than on the drawing". **New:** `sane.rs` names the size, what its line says, and the usual slip behind it |
| **b) Chains and two ways to one place** | `places.rs`, `net.rs`, `corners.rs`; across two views by the shared axes of the part | no part; all sizes of the chain are named | `sane.rs`, `flat.rs`, `made/not-adding-up.pdf` | Which one of the chain is wrong. **New:** the one that line and chain contradict. **New:** a chain that differs only by its last digits gives a part and marks at the total and at the size that follows (`rounding.rs`) |
| **c) Each closed outline** | `corners.rs`, `outer.rs`, `closed.rs`; edges that cross in `flat.rs`; `look.rs` and the solid (`importer/src/edges.rs`) for the rest | no part | `flat.rs`, `round_ends.rs`, `importer/src/sane` | The size behind it. **New:** it is named when the lines show it |
| **d) Holes** | through an edge or another hole: `flat.rs`; counts: `round_sizes.rs`, `follows.rs`, `flat_holes.rs`; two sizes for one round: `round_sizes.rs`; depth: `floors.rs`; counterbore: `mouth_cuts.rs`, `side_drill.rs`, `unseen.rs`; all of them once more by `look.rs` | no part | `flat.rs`, `contradicts.rs`, `alike.rs`, `one_view.rs` | A part from several views has no rule of its own for a hole through an edge: only the look at the lines finds it. A wrong count on a turned part changes nothing in the part and is only named |
| **e) The views against each other** | `places.rs` (one axis for all views that show it), `views.rs`, `in_line.rs` | no part | `sheet.rs`, `in_line.rs` | Nothing found. A wrong size in one view is now named by the scale of all views |
| **f) Reasonable values** | the unit of the whole sheet: `importer/src/unit.rs` and the reader; one size: nowhere | asked; nothing | `unit.rs`, `numbers.rs`, `sane.rs` | One size that is 10, 100, 25.4 or 2 times off. **New:** it is said beside the size |
| **g) Enough sizes** | missing: `places.rs`, `lack.rs`; twice: `twice.rs`, `reference.rs`; not used: `unused.rs` | asked or measured with a mark; named | `measured.rs`, `left_over.rs`, `follows.rs` | Nothing found |

## The new rule: which one is wrong

All views of a part have one scale, unless the sheet has a detail. `sane.rs` compares each size with its line, by the exact lines of its view when they are found, else by its marks.

- The scale that most sizes agree on counts. More sizes must agree than disagree, and a number with a second reading is no witness.
- A size that does not fit it is named: "80 mm does not fit: its line and the chain of the others say 50 mm". The chain is mentioned only when it gives the same.
- When only two sizes speak and they contradict each other, both are named: nothing says which one is wrong.
- A usual slip is added when the ratio is 10, 100, 25.4 or, at a round, 2.
- Two sizes or more that agree with each other in another scale are a detail and are not named, unless that other scale is 25.4 times the first.
- Nothing is said when more than three do not fit, in a picture, and on a sheet that says that it is not to scale. A single size that the sheet calls so is neither named nor a witness.
- How exactly a line and a number are known counts: 0.2 points for a line that was found, 1 point and 2 % for a mark, half the last decimal, and the tolerance.
- One scale has to fit all sizes at once, not only each of them the longest one ([#641](https://github.com/mkinney/pdf2sc/issues/641), *proposed*; the rule is in [201](201-assumed.md#when-the-scale-is-sure)). When each fits the longest one and still no scale fits all, the one without which the others agree is named, or else the two that are farthest apart. Where one scale fits all only because whole numbers count as rounded, a number can be off by several times its rounding (2 mm of 200 in a test), and none is named here. So such a part always has a mark, at the size that is farthest off its line.

It never stops a part. Behind a refusal it adds its sentence. On a part that is built all the same it is a mark.

## The new rule: not to scale

[Decided](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222): what the sheet itself calls not to scale does not stop the part.

**One size.** The sheet calls it so by a line under its number, or by `NTS`, `N.T.S.`, `NOT TO SCALE`, `NOT DRAWN TO SCALE` or `NOT SHOWN TO SCALE` in its text or beside it (`not_to_scale.rs`, and `underline.rs` in the reader). It counts as it is written and is marked "check this: the sheet calls it not to scale".

- All others are still checked. The part is looked at once with that size as long as its line, and longer sizes over it changed by as much. Only when this looks like the drawing is the real part built. So another wrong size is found as before.
- A line is an underline when it is level with the number and close below it, begins and ends where the number does, and touches nothing. A dimension line, a leader's shoulder, a box and a table do not pass.
- An underlined number that fits its line asks nothing.
- When only one other size is left, only that one says the scale, and nothing can contradict it. The part is built, and the report says "48 mm is right, but nobody could compare it".

**The whole sheet.** The scale in the title block, or a text of its own, says so. A text with DETAIL, VIEW, SECTION, ISOMETRIC or the like is about one view and does not count, and `DO NOT SCALE DRAWING` does not either: it stands on sheets that are to scale.

- When all sizes fit their lines, the part is compared with the drawing like any other, and nothing is said.
- When one does not, the sizes alone decide. They still have to agree with each other: a chain that does not add up is refused. The lines are no witness then, and the report says "nobody compared the part with lines". The name of the design begins with `CHECK:`.

What this gives up: on such a sheet a wrong size that no other size contradicts goes into the part, and only that one line in the report warns of it.

## The new rule: a rounded chain

3 x 33.33 is 99.99, and the total says 100. None of the numbers is wrong. [Decided](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222): a mark is enough, the total counts, and the limit follows the digits that stand there. There is a part when

- the chain has three sizes or more, all plain lengths, none for reference;
- parts and total differ by no more than one of the last decimal of each member together: 0.03 mm for three members such as 33.33, 0.3 mm for three such as 33.4. The total is no member. Before, it was half of it for each size, and never more than 0.1 mm.

The part goes by the total, and the part of the chain that was rounded most follows from the others. This stands under "Assumed". The total has a mark, and so has the size that follows ([#431](https://github.com/mkinney/pdf2sc/issues/431)): its reason names what the sheet says and how long it is built, such as 1.5 and 1.8 in a chain of three times 1.5 on 4.8. So it is also on a sheet that is not to scale, and in a design that the web page saves. Where sizes overlap and the sum does not say how long it is, the reason names no number for it. Two sizes for one place that differ, however little, stay a question.

**Whole numbers.** 3 x 33 = 100 is such a chain too, [as was said later](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8199953700): it is built, the total counts, and each size of the chain has a mark. When the drawn lengths say that one member differs from the others, it is a question. This is how it is done, when the decimals alone do not explain the difference:

- Parts and total differ by less than one of the last digit of each member together. For 3 x 33 that is less than 3 mm: 102 is a question, also when the lines are drawn evenly.
- The members share what lacks, each by its last digit: 3 x 33 = 100 is built as 3 x 33.333. If only one of them took it, as with decimals, the part would have a step up to a mm beside its line. The parameters still say 33, and the places of the part follow from them and from the total.
- The line of each member is as long as its share, by the scale of the total and as exactly as lines are known. 33 that is drawn as 34 between two others is a question.
- The total fits the scale that most of the other sizes agree on. So 100 for 99 is not taken for rounding when the heights speak against it.
- Without lines that say so, as in a picture, it stays a question. Fractions are exact.

What this gives up: on a small sheet, where a line cannot tell the two apart, a wrong last digit in a chain can pass as rounding. Then the sizes of the chain are marked, and before there was no part. A flat part from one outline (`flat_plan.rs`) does not have this rule, nor the one for decimals: there such a chain is refused.

## Marks a little off

[Decided](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222): marks that are 0.1 points off do not stop a right sheet.

- A length whose two marks were not level to 0.05 points was taken as one that runs up the page, so nothing lay at its ends ("no outlines that the sizes belong to"). Now it runs across when the marks are level to 0.3 points and farther apart across than up, as the places of the part had it already (`way_of` in `page.rs`).
- Three marks on a short arc give a circle that is far off when they are a little off. When this circle fits no round, the size belongs to the only arc that carries all three marks. When two arcs do, it stays a question.

How far the marks of real PDFs are off is not counted; 0.1 points is the number of the decision.

## What it finds

`plugin/importer/src/sane` changes one thing at a time on 33 made-up sheets (17, and 16 of them again at a quarter of the scale), the same cases each time: 1568 wrong ones and 923 right ones. It goes from the sizes and lines on, without a PDF, so what the reader itself doubts is not counted.

Each cell is before / after. "Named": no part or a mark, and the wrong size is among those that are named. "Found": the same, and it is not named. "Harmless": the part is right all the same.

| Wrong on purpose | Cases | Named | Found | Harmless | No mark |
|---|---|---|---|---|---|
| one digit | 248 | 103 / 246 | 142 / 1 | 1 / 1 | 2 / 0 |
| a 6 for an 8 | 67 | 18 / 66 | 48 / 0 | 0 / 0 | 1 / 1 |
| a lost point | 248 | 80 / 247 | 167 / 0 | 1 / 1 | 0 / 0 |
| the other unit | 248 | 126 / 247 | 121 / 0 | 1 / 1 | 0 / 0 |
| at the neighbour's line | 181 | 93 / 181 | 88 / 0 | 0 / 0 | 0 / 0 |
| radius for diameter | 51 | 26 / 51 | 25 / 0 | 0 / 0 | 0 / 0 |
| a wrong count | 55 | 26 / 26 | 4 / 4 | 25 / 25 | 0 / 0 |
| two at once | 222 | 86 / 221 | 136 / 1 | 0 / 0 | 0 / 0 |
| one missing | 248 | - | 224 / 224 | 24 / 24 | 0 / 0 |

`sane.rs` alone blames only wrong sizes in 1348 cases, a right one beside the wrong one in 15 (14 of them on a sheet with only two sizes that speak, where both are named), only a right one in 2 (one sheet in both scales: two wrong sizes that agree by chance), and nobody in 339. On no right sheet it blames anybody.

| Right sheets | Cases | Stopped | A new mark | Quiet |
|---|---|---|---|---|
| sizes rounded to 1, 2 or 3 decimals | 468 | 14 / 2 | 10 / 22 | 444 / 444 |
| a tolerance at each size | 99 | 0 / 0 | 0 / 0 | 99 / 99 |
| marks up to 0.1 points off | 264 | 28 / 0 | 0 / 0 | 236 / 264 |
| one hole not to scale, and the sheet says so | 92 | 68 / 0 | 0 / 0 | 24 / 92 |

One hole of each sheet called `NTS` beside its size, 46 cases: a part each time, with a mark at that size and at no other. With one of the other sizes wrong as well, 799 cases: 771 named, 9 found, 18 harmless, 1 without a mark at the wrong size. That one is a pin with three sizes. When one of them is not to scale and another is wrong, nothing is left that could contradict it. It still has no mark, and the report says now that nobody could compare it.

The 1568 wrong ones once more, with all marks up to 0.1 points off as well: 1287 named, 4 found, 28 harmless, 1 without a mark, which is the same one as with exact marks. Of the 248 with a size missing, none is without a mark.

False alarms, which are the right sheets that are stopped: 98 before the three decisions, 2 now. Both are plates with holes, drawn at 9 points for a mm with sizes to one decimal: the lines are more exact than the sizes.

## What it cannot find

- **What no line can show.** The one case without a mark among the 1568 is a hole of 0.408 in for 0.406 in: 0.05 mm, less than the width of a line. No other size speaks of it.
- A wrong size on a sheet whose sizes mostly do not fit, or that calls itself not to scale.
- A size not to scale in the panel of SolidCraft. The panel compares the finished part with the lines and has no second part to look at, so it still refuses there. A PDF that is opened, and the web page when it saves a design, build it.
- The hole in a counterbore when it is not to scale: its leader ends at the larger circle, and only its size says which one is meant.
- A single size of a detail looks like a wrong one, and is named when there is no part for another reason.

## Run in SolidCraft

Four made-up PDFs with three steps went through the packed importer with `solidcraft-cli` 0.77.0, without a window: 3 x 33 = 100 drawn evenly is a part of 100 x 16 x 45 mm with marks at all four sizes of the chain. One member drawn as 38, a total of 102, and 38 for 33 give no part, and the report names the sizes. In the window it was not tried.
