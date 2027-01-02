# What a text on a drawing means

A table of texts, each with what it must mean ([#301](https://github.com/mkinney/pdf2sc/issues/301)). No drawing, font or PDF is needed. Run it: `cargo test -p pdf2sc-reader --test meaning -- --nocapture`.

## Add a row

1. Open the file in `rows/` that fits: `sizes`, `holes`, `threads`, `tolerances`, `counts`, `general` (the whole sheet), `units`, `slips` (letters that a scan mixes up), `languages` (words of other languages, [the table](../../reader/src/sizes/languages.txt)) or `none` (no size). The files `std-*` hold what the drawing standards allow, see below.
2. Write one line: `text | unit | what | means | answer | why`, for example `Ø.250 THRU | inch | size | dia .25 through | taken | a hole through the part`.
3. **unit** of the sheet: `inch`, `mm` or `?` (not known).
4. **what**: `size thread tolerance general count angle reference basic scale unit none`, and the families that are no size: `finish hardness heat` (treatment and coating) `edge weld knurl stock` (material and bars) `torque weight view frame` (tolerance frames and datums). A size beside one of them, `40 // behind Ra 3.2`, belongs to the family too, and its means are those of the size.
5. **means**: `-` nothing, `?` nobody can know, else the words in the table below. Two things in one text: ` + ` between them.
6. **answer**: `taken` (a machinist reads it and does not ask), `marked` (the value is clear, but something needs a look, such as TYP), `asked` (a machinist would ask), `ignored` (no size).
7. **why**: the reason or the source. Write what is right by a standard, a handbook or shop use, before you run the test. Never what the reader says today.
8. More than one text: `.500 // below TYP`. The places are `below`, `above`, `behind` (same row) and `over`, `under` (small, one above the other, behind the first text).
9. Run the test. When your row is red and the row is right, the reader has a fault: repair it, or put the line that the test prints into a group in `known/`.
10. No text of a customer's drawing, and no name of a person.

| In "means" | Is |
|---|---|
| `len .5`, `dia .5`, `rad .5`, `ang 45` | a length, a diameter, a radius, an angle; `any 5` when the kind is not known |
| `or 1250` | the other value that it can have |
| `x4`, `through`, `deep .75`, `at 82` | how often, through the part, its depth, the angle of a countersink |
| `cbore`, `csk`, `ref`, `basic` | a counterbore, a countersink, for reference, a basic size |
| `tol .005 -.005` | upper and lower limit, as what is added to the size |
| `mm`, `inch` | the unit that the text itself names |
| `thread 1/4-20`, `chamfer .06 45` | a thread, a chamfer |
| `places3 .005 -.005`, also `decimals`, `fractions`, `angles`, `all` | a general tolerance, and for which sizes |
| `plain-basic` | a note makes each size without a tolerance a basic one, so no general tolerance holds |
| `standard ISO2768-m`, `unit mm`, `scale 1:2` | what is said for the whole sheet |

## What the standards allow

`rows/std-*.txt` has the ways of `tests/charts/STANDARDS.md` ([#301](https://github.com/mkinney/pdf2sc/issues/301)) that the text says by itself ([#311](https://github.com/mkinney/pdf2sc/issues/311)). Above each group stands the way, with the name of its case in brackets, and in most groups a look-alike that means something else. Only lines, places or views tell the others: [no-text.md](no-text.md) lists them. All words and numbers are our own.

A finish, a hardness, a torque, a coat or a weight is never a size, and never a tolerance of its neighbour ([decision](../../docs/decisions/311-statements.md)). Behind the table the test prints how many texts that are no size would become one, with a mark, when a line of the drawing carries them. That is no fault here, and not good either.

## What the texts say about the sheet

A second table, in `sheets/` ([#311](https://github.com/mkinney/pdf2sc/issues/311)): the texts of one sheet, and what is known about the sheet from them. No drawing is needed here either. Run it: `cargo test -p pdf2sc-reader --test sheets -- --nocapture`, 307 rows in less than a second.

A line of `sheets/rows/*.txt`, one file for each kind: `texts | what is known | how sure | why`, for example

`DIMENSIONS ARE IN INCHES ¦ 2.50 ¦ Ø9 mm | unit inch | sure | RULES 49: one size with its own unit leaves the unit for this size only`

1. **texts:** ` ¦ ` stands between texts that are apart on the sheet. Inside one of them ` // below `, ` // above ` and ` // behind ` are as in the first table.
2. **what is known**, more than one thing with ` + `:

| Written | Is |
|---|---|
| `unit mm`, `unit inch` | the unit of the sheet |
| `scale 1:2`, `scale none` | picture to part; `none`: the sheet says that it must not be measured |
| `projection first`, `projection third` | which way the views stand |
| `thick .25`, `thick -` | how thick the part is; `-`: the number is not the thickness of the part |
| `tol places3 .005 -.005`, also `places2`, `decimals`, `fractions`, `angles`, `all` | a general tolerance: for which sizes, upper and lower limit |
| `standard ISO2768-m` | the standard that gives the general tolerance |
| `count 4 .250`, `count 6 M5` | how often the size or the thread with this text is there |
| `parts several`, `parts one`, `sheets 2` | several parts on the sheet; so many sheets belong together |
| `sizes 40 12.5`, `sizes -` | these sizes and no others, each without a mark: the other texts do no harm |
| `unit ?`, `scale ?`, `projection ?`, `thick ?`, `tol ?`, `count ? .250`, `sheets ?` | nobody can say it from these texts |

3. **how sure:** `sure`; `marked` (the likely answer, and a person has to look: a unit that only the way of writing numbers says); `asked` when one of the things is a `?`, and only then. In a row with `asked` the other things are sure. `sizes` is always sure.
4. **why:** write what is right before you run the test, by a standard or by shop use, never by what the reader says. `RULES 46` is rule 46 of [docs/standards/RULES.md](../../docs/standards/RULES.md), which names the paragraph and the page; `STANDARDS` is [tests/charts/STANDARDS.md](../charts/STANDARDS.md), `HARM` [docs/standards/HARM.md](../../docs/standards/HARM.md). All texts are made up.

**How a row counts.** `right`; `marked`: right with a mark that it does not need, or wrong with a mark; `asked`: a question about something that the sheet says; `lost`: the reader says nothing; `unmarked`: another value, a guess, or a value where there is none, and nothing says so. For a `?`, each mark and each question of the reader is right, as in the first table. A number among other words is a size only at a line, and then with a mark: it counts as marked.

**Red says what broke:** the name of the row (`scale.txt:22` and its texts), what is right, what was read, and the command for this row alone: `ROW=scale.txt:22 cargo test -p pdf2sc-reader --test sheets -- --nocapture`. `sheets/known/` has the faults of today in groups, each with `why:` and `repair:`; a line is `how it fails | the file of the row | its texts`. A new fault is red, and so is a row of the list that is right now or fails in another way: the test prints the line to take off or to change. Nothing writes this list by itself. A fault without a mark can stand only in `1-unmarked.txt`, under a cause that a person wrote.

**One function answers** for the unit, the scale, the projection, the general tolerance, the sheets and the parts: `sheet_facts`, see [docs/sheet-facts.md](../../docs/sheet-facts.md). For the thickness, a count and the sizes the test asks what the reader says about each text.

## The other files

- `forms.txt`, `forms-more.txt`: forms such as `{n}X Ø{d}`. The maker puts values into them, with the same seed each time, and at most 20 rows for each form and unit. Its answers come from the values that it put in, never from the reader. How a form is written stands at the top of the file.
- `known/`: what fails today, grouped by fault, each with `why:` and `repair:`. A new fault is red. A repaired one is red too, until its text is taken off the list. `1-unmarked.txt` is the worst: wrong, and nothing says so. It is empty since [#310](https://github.com/mkinney/pdf2sc/issues/310), and has to stay so.
- `unmarked`: wrong or incomplete without a mark. `marked`: a mark that it does not need, or wrong with a mark. `asked`: a question that it does not need, or no value. `lost`: only listed as a note.
- A number among words that the reader does not know is used only when a line of the drawing carries it, and then with a mark. The test counts it as `marked`, or as `asked` when it has no value. In a row that is `ignored` it does not count as a fault.
- The mark that no line carries the size does not count: here nothing is drawn. The mark "two times, or 2 by" at `2X .500` comes for the same reason, but it counts: it stands in `4-needless.txt`, and the check behind it stays.
- In a row that wants `asked`, each mark or question is right, also one at another value: what stands in "means" is not compared there.

## Sources

Rows without one of these names are plain shop use.

| Name | Is |
|---|---|
| wiki-abbr | [Engineering drawing abbreviations and symbols](https://en.wikipedia.org/wiki/Engineering_drawing_abbreviations_and_symbols) |
| wiki-drill | [Drill bit sizes](https://en.wikipedia.org/wiki/Drill_bit_sizes) |
| wiki-uts | [Unified Thread Standard](https://en.wikipedia.org/wiki/Unified_Thread_Standard) |
| wiki-iso-thread | [ISO metric screw thread](https://en.wikipedia.org/wiki/ISO_metric_screw_thread) |
| wiki-tol | [Engineering tolerance](https://en.wikipedia.org/wiki/Engineering_tolerance) |
| wiki-rough | [Surface roughness](https://en.wikipedia.org/wiki/Surface_roughness) |
| wiki-rockwell | [Rockwell hardness test](https://en.wikipedia.org/wiki/Rockwell_hardness_test) |
| decision 56, 141 | [general tolerance](../../docs/decisions/56-general-tolerance.md), [one-sided tolerances](../../docs/decisions/141-one-sided-tolerances.md) |
