# 311: What the texts say about the whole sheet, and what is taken from them without a look

**Status: accepted** ([comment](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8211474069)), with an answer to each of the six points that were open, and [comment](https://github.com/mkinney/pdf2sc/pull/340#issuecomment-8220547435) on one word alone and on too few signs.

[Slice 4](https://github.com/mkinney/pdf2sc/issues/311) has one function now, `sheet_facts` ([docs/sheet-facts.md](../sheet-facts.md)): from the texts of a sheet to its unit, its scale and the scale of single views, its projection, its general tolerance, how many sheets and how many parts. Each fact says how sure it is and which texts say it. The steps are those of [the plan](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8207749091). The measure is the table of 270 made-up sheets in [tests/meaning/sheets](../../tests/meaning/README.md#what-the-texts-say-about-the-sheet).

| | before | now |
|---|---|---|
| right | 159 | 236 |
| marked | 22 | 22 |
| asked | 32 | 9 |
| lost | 37 | 3 |
| wrong without a mark | 9 | 0 |

"Before" is the branch of the table with the plain parts merged in; the table itself was first counted with 158, 23, 34, 37 and 7. It had 259 sheets then. The answers below changed the right value of nine rows and added eleven.

## What is taken without a person's look

A fact is **sure** only when words of the sheet say it and nothing on the sheet says something else. The one exception: sizes that name their own unit (`1.50"`, `25 mm`), or that stand in both units, 25.4 apart, say the unit of the sheet without a note. Everything else that has a value is **marked**: the likely answer, and a person has to look.

| Fact | Sure | Marked | A question |
|---|---|---|---|
| Unit | a note or the title block names it; one word alone, such as METRIC or MM, and nothing speaks for the other unit; each size names its unit; each size stands in both units, 25.4 apart | signs or the look of the numbers say it; two numbers of one size are not 25.4 apart; some lines fit only in the other unit; one word alone against the rest of the sheet; stated for the sheet, and the numbers plainly look like the other unit, or its scale fits the lines only in the other unit; nothing says it: mm | two units named and no word says which is first; signs for both; a unit that is neither |
| Scale | one scale; NOT TO SCALE, NTS, SCALE: NONE alone | a ratio without the word SCALE | scales that differ; a ratio beside NOT TO SCALE; only views have one |
| Projection | a word names it | only the drawn symbol | both are named |
| General tolerance | read, and no question | one for angles that stands alone | a question about a part of it |
| Sheets | SHEET 1 OF 2; a note that points to another sheet | `1 OF 2` without the word | two counts that differ |
| Parts | a list of parts, names with their counts, -1 SHOWN and -2 OPPOSITE; nothing speaks of a second part | one weak sign | |

New words, each as a general rule and none for one row: METRIC and HYBRID for the system of units; MASSSTAB, ÉCHELLE, SKALA and ESCALA for the scale; NOT TO SCALE, NTS and SCALE: NONE; the scale at the name of a view (in the same text, right below or above it, or behind it) is that of the view; 1ST and 3RD ANGLE, PROJEKTIONSMETHODE 1 and 3; SHEET, SHT, PAGE and BLATT with `n OF m`, CONTINUED ON SHEET 2 and SEE SHEET 2; for several parts WELDMENT, names with `2 REQD` right below, -1 SHOWN and -2 OPPOSITE, a short name that ends in ASSEMBLY, and the head of a list beside another sign; FRACTIONS, DECIMALS and LINEAR with a tolerance are a general tolerance without the head TOLERANCES.

## The importer

The importer takes the unit from the function (`plugin/importer/src/unit.rs`), and its old way of deciding is gone. Before that the two were compared with "Build it, and mark each guess". They came to the same on most drawings. Where they did not, the function had a mark that the old way lacked, or a part with a mark where the old way had none; it never had less. Points 1 and 2 below settle these two kinds.

With **"Stop and tell me"** a unit that too little says, or nothing, still gives no part.

## The six points

They were open when this file was proposed, and are [decided](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8211474069).

1. **A unit that only the brackets say** (`1.000 [25.40]`): no mark, as [decision 201](201-ends-and-units.md) says. 25.4 between the two numbers proves which one is in inches. When they are not 25.4 apart there is a mark.
2. **A sheet that says nothing about its unit:** mm, marked, and a part is built. The first line of the report and one of its first rows ask for the unit. This replaces that part of [decision 187](187-unit-from-the-sheet.md). The same holds when too little says the unit ([comment](https://github.com/mkinney/pdf2sc/pull/340#issuecomment-8220547435)): the function takes the unit that the few signs speak for, marked. **The price:** one sign can point to the wrong unit. Four plates of [tests/unit](../../tests/README.md) show it: one in mm with nothing but `±.005 IN`, one in mm with an inch thread, one in inches whose numbers look like mm, and one in inches on which nothing says the unit. They gave no part before. Now each gives a part that is 25.4 times too large or too small, with `CHECK:` in its name and "check this" at each size. Signs for both units still give no part, unless only a thread or a drill speaks for the other one.
3. **Zeros at the end** (`4.00`, `2.50`, `1.75` and nothing else): inches, marked, when two sizes or more have them and nothing speaks for mm (`reader/src/sizes/unit_lean.rs`). A zero that is the only decimal, as in `41.0`, says nothing ([#386](https://github.com/mkinney/pdf2sc/issues/386)): many programs write mm so. **The price:** a sheet in inches with nothing but `4.0` and `2.0`, or with one `4.00` beside `2.0`, is taken in mm, marked, and so is one with a metric thread. Beside one word alone such a zero [still counts](#one-word-alone). A length such as `0.50`, below one with its zero, speaks for mm (RULES 47).
4. **`ANGLES ±1°` alone:** the general tolerance for angles, marked: the report and the page say that it stands alone. When another text already gives one for angles it stays a question.
5. **More than one sheet:** a part is built, with `CHECK:` and a row that names what was not read (`plugin/importer/src/pages.rs`, [decision 301](301-pages-and-folds.md)): "Look here: page 2 was not read and is not in the part", or the same with the sheet. There is [one rule and one row](https://github.com/mkinney/pdf2sc/pull/340#issuecomment-8220547435): the fact `sheets` of the reader says what the texts count, and a note such as SEE SHEET 2 counts too.
6. **Said twice in two ways:** the function calls it a question. With "Build it" the importer takes the unit that the sizes and the lines fit, marked (`unit_that_fits`). When nothing speaks for either, or something for both, it asks. For two scales, and for two projections, the lines already decide ([301](301-plain-parts.md)).

## One word alone

[Decided](https://github.com/mkinney/pdf2sc/pull/340#issuecomment-8220547435) after a review: METRIC over a column of threads made a plate in inches 25.4 times too small, without a mark.

- **A single word** (METRIC, MM, INCH) names the unit for sure only when the numbers, the tolerances and the lines do not speak for the other one. A thread or a drill does not count, and neither does the unit at a single size.
- **When they do,** the part is built in the likelier unit: the other one when nothing else speaks for the word and the signs would be enough without it, else that of the word. Its name begins with `CHECK:`, each size has a doubt, and one row names both units. "Stop and tell me" gives no part. The page asks for the unit.
- **Weak signs count too.** `0.375`, and zeros at the end as in `4.00` or `4.0`, speak for inches here. They do not count when a tolerance or the lines say the unit of the word: many programs write mm with three decimals.
- **What is stated for the whole sheet wins,** but for [one case](#words-that-the-scale-of-the-sheet-does-not-fit): a sentence, or the cell of the title block with its label, such as `DIMENSIONS IN` beside `MILLIMETERS`, or `UNITS: MM`. A word without a label counts as a single word, also in the title block. When the numbers plainly look like the other unit (two or more such as `.250`, or three or more whole numbers, as in [decision 187](187-unit-from-the-sheet.md)), and no line and no tolerance says the stated one, the part has `CHECK:` and one row. **The price:** a large part in inches with whole numbers only gets this row, when its lines have no usual scale.

The rule stands in `reader/src/sizes/unit_word.rs`.

"Not to scale" is recorded ([comment](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222)), and so is that finish, material and hardness only have to do no harm ([comment](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8201259932)).

## Words that the scale of the sheet does not fit

Asked for in [#421](https://github.com/mkinney/pdf2sc/issues/421). A title block can keep the words of its template: `DIMENSIONS ARE IN INCHES` and `SCALE 1:1` over a line that is 90 mm long and has the number 90. That part came out 25.4 times too large. So what is stated for the whole sheet does not win when all of this is so:

- **The stated scale is that of the lines in the other unit, and not in the stated one,** to half a percent. 25 is not 25.4: a sheet in inches that is drawn at 1:25 and says 1:1 keeps its unit.
- **Two lengths or more** have that scale, and more than half of those with a line.
- **No size is written as only the stated unit has it:** `2"`, or two such as `.250` and `3/8`; `12 mm` or `12,5`. Only a size counts whose line has the scale of the others: `1/4"` for a bought pin on a sheet in mm is the unit of that size alone. Whole numbers stand on both kinds of sheets, and a general tolerance such as `.XXX ±.005` belongs to the template, as the words do.

Then the unit is a question, and the one that fits comes first. With "Build it, and mark each guess" that one is built: `CHECK:` in the name, a doubt at each size, and the first line says "the sheet says inches, and its scale fits only mm: it is taken as mm". "Stop and tell me" gives no part. Everything else stays as it was.

**The page** fills in the unit that fits and sets the scale from the lengths, as it does on each sheet whose scale fits only one unit. Here it also says that the words name the other one, and asks for a look: at the unit, at the scale and before the save. The work carries the sentence of the importer as an entry about the unit ([decision 303](303-assumed-about-the-sheet.md)), so the saved file, the plugin and the design say it too. The mark stands at the unit, not at each size. When the person chooses the unit, the entry goes.

**The price:** a sheet in inches with numbers such as `3.50`, `3.500` or `1.375`, whose program put one inch of the part on one mm of paper and still says 1:1, is taken in mm, marked. Three decimals do not protect the word "inches", because programs write mm so too.

The rule stands in `reader/src/sizes/stated.rs` and `unit_scale.rs`.

## What was dropped

- **A rule for one row.** `ITEM 3` alone on a sheet stays lost: one such name is no sign of several parts ([decision 293](293-several-parts.md)), and a rule for it would mark each sheet that numbers its one part.
- **A question for a ± alone and for UNLESS OTHERWISE SPECIFIED without a value.** Both rows stay lost. A tolerance that stands alone is often that of the size beside it, and the sentence begins many notes that are about a finish. A question for each would be a question that nobody needs on most sheets.
- **HYBRID as a sign for one unit.** It says that both are there, and not which one a number is in. Beside INCH [mm] it adds nothing.
- **The thickness.** It is worked on with the plain parts ([#301](https://github.com/mkinney/pdf2sc/issues/301)).
