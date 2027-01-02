# Decisions

One file for each critical decision, `<issue>-<slug>.md`: what was chosen, why, what was dropped. [AGENTS.md](../../AGENTS.md) says what counts as critical. Whether it is decided or proposed stands at the top of each file. A new file gets its row here in the same pull request.

## How the work and the code are divided

| File | What it is about |
|---|---|
| [163-rust-first.md](163-rust-first.md) | Rust first, one library that reads |
| [301-slices.md](301-slices.md) | The work is split into slices, and the code follows the split |
| [309-letters-slice.md](309-letters-slice.md) | In part proposed: one reader for letters that the file does not name |
| [314-ties-slice.md](314-ties-slice.md) | Proposed: the sizes of a sheet get their places all at once |
| [317-features-slice.md](317-features-slice.md) | In part proposed: features and their depth are found by what explains the lines |
| [361-lines-of-sizes.md](361-lines-of-sizes.md) | Proposed: lines of sizes are known by their form, then by their color, and are no edges of a sketch |
| [319-check-slice.md](319-check-slice.md) | The check draws the part again, and counts what the sizes fix |

## Reading a drawing

| File | What it is about |
|---|---|
| [5-scans.md](5-scans.md) | The page reads printed scans, and marks every size from them |
| [6-read-cad-pdf.md](6-read-cad-pdf.md) | The page reads CAD PDFs by itself |
| [30-unit.md](30-unit.md) | The unit is filled in, and one press changes it |
| [31-outline-to-part.md](31-outline-to-part.md) | From a clean picture of a flat outline to the part |
| [56-general-tolerance.md](56-general-tolerance.md) | A general tolerance that is not on the drawing |
| [94-what-the-sheet-proves.md](94-what-the-sheet-proves.md) | When the page asks for no look because the sheet itself says it |
| [141-one-sided-tolerances.md](141-one-sided-tolerances.md) | When a tolerance with only one limit is taken without a look |
| [163-pictures.md](163-pictures.md) | A clean picture of a drawing gives the part by itself |
| [163-pictures-in-rust.md](163-pictures-in-rust.md) | The plugin reads pictures itself, with a small text reader of our own |
| [163-scan-faults.md](163-scan-faults.md) | What real scans have and clean drawings have not: heights of letters, specks, lines without arrows, ink that nobody read |
| [167-sizes-in-rust.md](167-sizes-in-rust.md) | The sizes in Rust, one part after the other |
| [187-unit-from-the-sheet.md](187-unit-from-the-sheet.md) | The unit that a sheet shows, and why no size was found |
| [188-letters-of-the-font.md](188-letters-of-the-font.md) | Letters that the PDF does not name |
| [188-shaded-picture.md](188-shaded-picture.md) | A shaded picture of the part is no view |
| [143-measured.md](143-measured.md) | Sizes from the lines themselves, for places without a size |
| [201-ends-and-units.md](201-ends-and-units.md) | Other ends of a dimension line, and the unit from more words |
| [201-hole-table.md](201-hole-table.md) | A table of holes, and sizes that are measured from the axes of a view |
| [201-more-sheets-read.md](201-more-sheets-read.md) | Sheets that lie, letters without a table, the projection symbol, and a chamfer around a hole |
| [301-round-or-flat.md](301-round-or-flat.md) | When a number without the sign Ø is a diameter, a length or a question |
| [370-zero-edge.md](370-zero-edge.md) | When a number in a row from a zero edge is sure |
| [565-dashes-on-pictures.md](565-dashes-on-pictures.md) | Proposed: when a gap on a picture belongs to a dashed line |
| [572-hole-edges.md](572-hole-edges.md) | Proposed: when a size goes to the edge of a hole and not to its middle |
| [303-assumed-about-the-sheet.md](303-assumed-about-the-sheet.md) | What was assumed about the whole sheet goes with the work |
| [311-sheet-facts.md](311-sheet-facts.md) | What the texts say about the whole sheet, each fact with how sure it is |
| [495-short-forms.md](495-short-forms.md) | Proposed: `4-Ø5`, `C0.5` and the words of other languages are taken without a question |

## Building the part

| File | What it is about |
|---|---|
| [7-build.md](7-build.md) | The plugin builds the part |
| [57-tolerances.md](57-tolerances.md) | Tolerances on the dimensions of the part |
| [62-tap-drill.md](62-tap-drill.md) | A thread without a drill gets the usual one, and what else is assumed |
| [78-nothing-left-out.md](78-nothing-left-out.md) | Nothing of the drawing is left out in silence |
| [358-quiet-report.md](358-quiet-report.md) | Proposed: a row is red only when the part may lack something, and what a plugin can do about the report's window |
| [90-what-follows.md](90-what-follows.md) | What follows from the sheet without a number of its own |
| [102-one-part-of-a-sheet.md](102-one-part-of-a-sheet.md) | One part of a sheet, and what a shop drawing leaves to the reader |
| [109-one-width.md](109-one-width.md) | A sheet with one width of line for everything |
| [201-asked.md](201-asked.md) | Three questions, when the sizes alone make no part |
| [201-assumed.md](201-assumed.md) | What is assumed when the drawing leaves a size out |
| [201-axis-holes.md](201-axis-holes.md) | A hole beside the axis of a turned part |
| [201-dashes.md](201-dashes.md) | Hidden lines that the file has as single short strokes |
| [201-drawn-holes.md](201-drawn-holes.md) | Holes in another line, corners like holes, and the axes of a sheet |
| [360-one-or-several.md](360-one-or-several.md) | Which lines are one view, which views are one part, and the sketches without a part |
| [362-levels.md](362-levels.md) | Proposed: parts whose places have different heights, and when two of them fit |
| [598-flat-rounds.md](598-flat-rounds.md) | Proposed: a ring that is drawn a little flatter than round |

## SolidCraft: the plugin, the files, the release

| File | What it is about |
|---|---|
| [3-dimension-file.md](3-dimension-file.md) | The file between reading and building |
| [7-plugin.md](7-plugin.md) | The first plugin: sizes become parameters |
| [7-release.md](7-release.md) | How the plugin is released |
| [166-open-a-pdf.md](166-open-a-pdf.md) | A PDF opens in SolidCraft |
| [168-pdf-to-part.md](168-pdf-to-part.md) | From the PDF to the part |
| [188-asked-in-solidcraft.md](188-asked-in-solidcraft.md) | What the drawing does not say is asked in SolidCraft |
| [189-page-saves-sc.md](189-page-saves-sc.md) | The page saves a SolidCraft file |
| [201-always-a-file.md](201-always-a-file.md) | A SolidCraft file also without a part |
| [288-picture-palette.md](288-picture-palette.md) | A smaller original-sheet picture, with bounded gray and red error |

## The web page

| File | What it is about |
|---|---|
| [2-web-page.md](2-web-page.md) | The web page |
| [13-labs-page.md](13-labs-page.md) | The built page as a signed file on a release |
| [13-moved.md](13-moved.md) | The page moves to labs.craftydevs.org, and the old address leads there |
| [29-picture-in-the-work.md](29-picture-in-the-work.md) | Pictures of every kind, and a saved work that holds its picture |
| [36-camera-data.md](36-camera-data.md) | What a camera wrote into a photo is not saved with the work |
| [132-send-a-drawing.md](132-send-a-drawing.md) | Sending a drawing for testing, private or public |
| [132-room-for-weeks.md](132-room-for-weeks.md) | How much may come in a day, so that there is room for weeks |

## Test drawings

| File | What it is about |
|---|---|
| [4-drawings-that-are-not-ours.md](4-drawings-that-are-not-ours.md) | Which drawings of others are in the tests, and what makes the count fail |
| [8-round-trip.md](8-round-trip.md) | The round trip: parts, private data, languages |
| [115-free-sheets.md](115-free-sheets.md) | Free drawings with their 3D models: a list, and which licences count |
| [115-old-us-sheets.md](115-old-us-sheets.md) | Ten old US sheets, as scans and drawn new, are in the tests |
| [266-made-up-sheets.md](266-made-up-sheets.md) | Made-up sheets with their truth and their labels |
| [458-merge-and-daily.md](458-merge-and-daily.md) | Which tests run on each merge, which once a day, and who tells a red run |
| [415-kernel-for-tests.md](415-kernel-for-tests.md) | The LGPL geometry kernel below build123d, for tests only |
| [417-old-books.md](417-old-books.md) | Proposed: plates from textbooks that were printed before 1931 |
| [378-cross-holes.md](378-cross-holes.md) | Proposed: round holes across the axis of a turned part |
