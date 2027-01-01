# What the texts of a sheet say about the whole sheet

One function of the reader answers it ([#311](https://github.com/mkinney/pdf2sc/issues/311), slice 4): `pdf2sc_reader::sizes::sheet_facts(page, sizes)` in [reader/src/sizes/facts.rs](../reader/src/sizes/facts.rs). It takes the page with its texts and their places, and what the reader read on it when nobody had chosen a unit. It gives `SheetFacts`: seven facts, each a `Fact` with

- `value`: the answer, or nothing when there is none to take,
- `sure`: `Sure` (the sheet says it, and nothing on it says something else), `Marked` (the likely answer, and a person has to look), `Asked` (the sheet speaks of it, and nobody can take an answer from what it says), `Unsaid` (the sheet says nothing about it),
- `by`: the texts that say it, as they stand on the sheet,
- `why`: one sentence.

`SheetFacts::asked()` lists the questions. The function decides nothing new about a single size and builds nothing. The table [tests/meaning/sheets](../tests/meaning/README.md#what-the-texts-say-about-the-sheet) asks it for the unit, the scale, the projection, the general tolerance, the sheets and the parts.

| Fact | Value | Where its rules are | How sure |
|---|---|---|---|
| `unit` | the unit of the sizes that name none, and the kind of sheet: inch, mm, both, mixed | `facts/unit.rs` over `unit.rs`, `named.rs`, `dual.rs`, `kinds.rs`, `unit_signs.rs`, `unit_lean.rs`, `unit_word.rs`, `stated.rs` | Sure when words name it, when the sizes name it themselves, or when each stands in both units, 25.4 apart. Marked when signs or the look of the numbers say it, when two numbers of one size are not 25.4 apart, when some lines fit only in the other unit, when a single word such as METRIC names it and the rest of the sheet speaks for the other one, when it is stated and the numbers plainly look like the other one or the stated scale fits the lines only in the other one, and when nothing says it: then mm. Asked when the sheet names two units and no word says which one is first, when signs for both stand against each other, and for a unit that is neither mm nor inch |
| `scale` | a ratio, or "not to scale" | `facts/scale.rs` over `said.rs`, `areas.rs`, `scale.rs` | Sure for one scale, or for NOT TO SCALE alone. Marked for a ratio without the word. Asked for scales that differ, for a ratio beside NOT TO SCALE, and when only views have one |
| `views` | the scales that stand at a single view | `areas.rs` (`of_view`) | They never change a size and never become the scale of the sheet |
| `projection` | first or third angle | `projection.rs`, `symbol.rs` | Sure by a word. Marked by the drawn symbol alone. Asked when both are named. Unsaid else |
| `tolerance` | the rules of the general tolerance, or the standard that gives it | `facts/tolerance.rs` over `general.rs`, `gather.rs`, `statement.rs`, `limited.rs`, `understood.rs` | Sure when the reader took it and asks nothing. Marked for one for angles that stands alone. Asked when it has a question; the value still has what was read |
| `sheets` | which sheet this is, and of how many | `facts/sheets.rs` | Sure for SHEET 1 OF 2, and for a note that points to another sheet: then there are so many at least. Marked for `1 OF 2` without the word, when it stands neither in the title block nor on a sheet with the label SHEET. Asked when two counts differ |
| `parts` | several or one, and how many | `facts/parts.rs` over `assembly.rs` | Sure for one clear sign, such as a list of parts or -1 SHOWN, -2 OPPOSITE. Marked for a weak one |

**The rules that hold for each fact:**

- A clear statement beats the look of the numbers.
- What is said twice in two ways is a question, never a silent choice.
- A fact that only a sign or a habit says is marked, never sure.
- "Not to scale" is a value of its own: the lines are then no witness for a size ([comment](https://github.com/mkinney/pdf2sc/issues/301#issuecomment-8198681222)).

**Who uses it.** The importer takes the unit from it ([plugin/importer/src/unit.rs](../plugin/importer/src/unit.rs)). When the sheet names two units the fact is a question, and `unit_that_fits` says which of them its sizes and lines speak for ([the decision](decisions/311-sheet-facts.md)). It asks it for the sheets too: a part whose drawing has more sheets than the one that was read gets `CHECK:` before its name and a row that says so ([pages.rs](../plugin/importer/src/pages.rs)). The scale and the parts are still taken by the importer from `Sizes` as before.

**What it does not say:**

| Question | Why not |
|---|---|
| The thickness | The reader has no word for it. It is worked on with the plain parts ([#301](https://github.com/mkinney/pdf2sc/issues/301)), and the table asks the old way for it |
| How often a size is there | It is a fact of one size (`Size::count`), not of the sheet |
| Finish, material, hardness | They only have to do no harm ([what counts](https://github.com/mkinney/pdf2sc/issues/311#issuecomment-8201259932)): the table checks that the sizes come out as without them |
| Which sheets were not read | The reader reads one page. `sheets` says how many belong together; the importer names the pages that it did not read |
