# 301: What kind of sheet it is: inch, mm, both or mixed

**Status:** accepted, as recorded in [pull request #332](https://github.com/mkinney/pdf2sc/pull/332#issuecomment-8211159080), with one change that is worked in below: a fraction without a sign on a sheet in mm is taken in inch. For [#301](https://github.com/mkinney/pdf2sc/issues/301). It is about the Rust reader, which opens a PDF in SolidCraft. The web page reads a PDF with the same reader since [#303](https://github.com/mkinney/pdf2sc/issues/303) and says the unit that was taken; for a scan it knows none of this and asks as before.

Hobby machinists mix units: a 1/2" plate with mm holes, an inch part with a seat for a metric bearing. A size in the wrong unit is 25.4 times wrong. So a unit is never changed without a word.

| Kind | What it is |
|---|---|
| **inch**, **mm** | one unit. A bought thing of the other unit does not change that: a thread, a pipe, a drill, a pin, a bearing or bar stock in a note |
| **both** | the same size in both units, at each size or at most. Which of the two counts: [decision 201](201-ends-and-units.md) |
| **mixed** | some sizes were made in mm and others in inches, and each stands there once |
| **open** | the unit of the sheet is not known, or two readings fit equally well |

**The unit of one size on such a sheet:**

| The size | Its unit | Mark |
|---|---|---|
| has its own sign: `"`, `IN`, `mm` | that one, with its tolerance | none |
| has no sign, and its line fits | that of the sheet | none |
| has no sign, and its line fits only in the other unit, while most lines fit in that of the sheet | the other one | "?? check this" |
| is a fraction without a sign on a sheet in mm, `3/8`, and its line does not fit in mm | inch: nobody writes a fraction of a millimeter | "?? check this" |
| has no sign and no line that says it, and is written as the other unit is: `.500` in mm, `22` between inches such as `1.250` | that of the sheet | "?? check this" |
| is a depth or a counterbore with its own sign: `X 6 MM DEEP`, `⌴Ø.500" ↧.25"` | that one | none |
| is a depth without a sign behind a hole whose own unit has a mark: `Ø.500 X .25 DEEP`, `3/8 X .5 DEEP` in mm | that of the sheet | "?? check this", at the depth too |

- **Two readings that fit equally well are a question.** When about as many lines fit in mm as in inches, or the scale in the title block is right only in the other unit, no size changes its unit, and each one without a sign asks.
- **A fraction has no vote.** It is settled before the lines are counted, so three fractions on a sheet in mm do not make its other sizes ask. When all sizes of a sheet in mm are fractions, their lines agree with each other in any unit: they stay in mm, and each one asks.
- **When no word names the unit, but some sizes name their own,** the page is read once in mm and once in inches. The lines of the sizes with a sign say the scale, and the others have to fit it. The unit is taken when that is so in one of the two only. Two lines or more have to fit, and four times as many as do not.
- **A size that was converted keeps its text**, and what stands behind it says both: "1/2" was taken in inch: that is 12.7 mm". A design has one unit here, so the number in it is the converted one.
- **It is said once.** One row for the sheet: "This drawing mixes inch and mm: 4 sizes were taken in inch". Behind it are their names, depths too, and apart from them those that only the line proves and those that are only written as fractions. The other sizes have no mark because of it.
- **The choice of a person counts for the sizes without a sign.** A size with its own sign keeps it, and the row says so. When the person chose against what the sheet says, the numbers stay as they are written, as before.
- **A guess is no choice of a person.** When the only word that names a unit does not fit the rest of the sheet, and the importer takes the other unit, a size with its own sign keeps it: `20 mm` under METRIC over `7/8` and `1 1/8` is 20 mm.
- **The plugin takes a text in another unit only when the number is that text, converted.** `1/2"` with 12.7 mm is right. `1/2"` with 0.5 mm is refused, as before. A depth that names the other unit is built in it, also `3/8" DEEP`, and keeps its text; the look at the finished part compares it with the views as before.
- **The kind is a fact that is handed on:** `Sizes::kinds` has the kind, each text that speaks for a unit (`Witness`, with `speaks_for`), and each size that was taken in the other one with its proof.

**What changes for sheets that were known.** A plate in inches with one size `101,6 mm` gave no part, because one sign was too little ([decision 187](187-unit-from-the-sheet.md)). Now that size gives the scale, all other lines fit it in inches only, and there is a part with the right volume. The comparison with the web page allows this one difference: the text names its unit, and number and limits are those of the page times or divided by 25.4.

**How sure this is.** 70 made-up sheets are in [tests/charts/units/kinds](../../tests/charts/units/kinds), and the rule was written with these in view. 69 of the 70 kinds are right, and no size is in a wrong unit without a mark. On private real drawings the kinds add no mark to any page, but only one page there has a size with a sign of its own beside two units, so **real mixed sheets were hardly tried**.

**Not done:**

- A row of sizes that adds up only in the other unit, and lists of usual sizes such as bearings and bar stock, are no witnesses yet. Without a line that fits, such a size keeps the unit of the sheet; it asks only when it is written as in the table above. So on a sheet that is not drawn to scale, a `22` beside only two-digit inches stays in inches without a mark.
- A size with its own sign and a thread behind it, or a depth that names no unit (`Ø1/2" X 9 DEEP` on a sheet in mm), stays a question: the 9 can be meant in both. So does the depth of a thread in the other unit.
- Feet and inches stay without a value, as before.

**Dropped:** a mark at each size of a mixed sheet (a person who sees 20 marks looks at none), and to take the other unit by the way of writing alone (a `.500` can be a careless mm).
