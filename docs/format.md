# The file of dimensions, version 2

What stands on a drawing of one part, as a person or a program read it. The [page](web-page.md) saves it, and the [plugin](plugin.md) makes parameters and a part from it. It is JSON in UTF-8, usually named `<drawing>.pdf2sc.json`.

- [The schema](../format/pdf2sc-2.schema.json) (JSON Schema 2020-12) describes each field. Files of [version 1](../format/pdf2sc-1.schema.json) stay right, and the page and the plugin still open them.
- [The checker](../format/check.js) holds the schema and the rules below: `node format/check.mjs <file>...`
- Seven made-up examples: [a plate with a blind hole and its lines](../format/examples/plate-with-lines.pdf2sc.json), [a whole shop sheet](../format/examples/shop-sheet.pdf2sc.json) as the page saves it, [a flat part](../format/examples/flat-plate.pdf2sc.json) and [one with holes](../format/examples/flat-holes.pdf2sc.json) as the page saves them from a picture, and from version 1 [a plate](../format/examples/plate.pdf2sc.json) by a person, [a pin](../format/examples/pin-from-a-reader.pdf2sc.json) by a program and partly corrected, [a bracket](../format/examples/bracket-not-finished.pdf2sc.json) with sizes that are missing.

## How to read it

- **Places** are `[x, y]` on the page as the file shows it, before `drawing.turn` is applied: from the top left corner, y down, in points (1/72 inch) for a PDF page and in pixels for a picture. So a mark does not move when the page is turned. For a PDF the page is its crop box with its own rotation, for a JPEG it is the picture after its EXIF orientation.
- **The scale** is two places and the true distance between them. Measured length = length on the page x `distance` / distance of the two places.
- **The unit** is `drawing.unit`. The optional `unit_from` says who said it: `person` chose it, `drawing`: it was read there, `last_time` and `default`: a program filled it in and nobody has chosen it. Without the field nobody knows. A wrong unit makes a part 25.4 times too large or too small, so a program that builds shows the unit, and one size in both units, before it makes anything.
- **The general tolerance**, optional `drawing.general_tolerance`, holds for each size without a `tolerance` of its own. It never changes a value. `from` says who said it: `drawing`: read there, `person`: typed from the drawing, `assumed`: it does not stand on the drawing, and a program says so wherever it uses it. `text` is what stands there. Either `rules` has the limits, or `standard` the name of a standard with its class (`ISO 2768-m`), whose values are not in the file. Which rule: for an angle `angle`; for a fraction `fraction`, else `all`; for any other size `decimals` with as many `places` as its `text` shows (3 for `.500`), else `decimals` with `places: null` when it has decimals, else `all`. No rule: the drawing gives none. [Cases with their answers](../format/general-cases.json), for a program that works this out. Without the field nobody has said one.
- **`role`** of a dimension, optional: `basic` is an exact size in a box, or a plain one on a sheet whose note says `UNTOLERANCED DIMENSIONS ARE BASIC`, `reference` one that is only for information. Neither gets the general tolerance, and neither does a size with a fit, MAX or MIN in its `words` (in version 1: in its `name`).
- **What was assumed about the whole sheet**, optional `drawing.assumed`: a list of what a reader took although no word on the sheet says it, each with `about` and a `text` for the person. `projection`: it is from a drawn symbol. `unit`: the sheet gives its sizes in both units, and one was taken; or its words name one unit, its scale fits the lines only in the other one, and that one was taken; or it is from another page of the PDF, where it was in doubt. `origin`: a small circle marks the origin of a table and is no hole. `holes`: rows of a table of holes that fit no circle. `rounds`: rounds that are drawn a little flatter than round were taken as circles, and no size proves that they are ([why](decisions/598-flat-rounds.md)). A program that builds says each of them before and after. When a person has chosen the projection or the unit, its entry goes ([why](decisions/303-assumed-about-the-sheet.md)).
- **A value** always has the `text` that it was read from and its `unit`. `value: null` says that it is missing: with `points`, the number cannot be read; without, the size is not on the drawing, and `name` says which one it is.
- **Doubt.** `doubtful` asks for another look. A program gives its `confidence` and its `other_readings` too.
- **`confirmed`** is true only when a person has seen the dimension on the drawing that `sha256` names, and agrees. When the page puts a work on another drawing, nothing stays confirmed. The plugin builds nothing from one that is not confirmed or has no value. A SolidCraft file that the page saves can hold unconfirmed ones, and says "not checked yet" at each ([why](decisions/189-page-saves-sc.md)).
- **`corrected_from`** keeps the first reading when a person changed it. The value beside it wins.
- **Which dimension.** An `id` holds only inside one file: after a dimension is deleted, and on another page, the page uses it again. The optional `key` is random, made once for each mark and never used again. A program that meets a dimension a second time goes by the `key`; without one, it asks the person.
- **Which drawing.** `sha256` is the hash of the drawing's file. Its name is in the file only when the person wants it, and so are its lines. The drawing itself never is, and neither is the name of a person. The page can save this file [together with a picture](#a-work-with-its-picture), in a wrapper.

## What the builder needs (new in version 2)

- **`drawing.lines`**: the lines and arcs of the page, apart by their kind: the width, and whether they are whole, dashed, or a chain of long and short dashes. The views of the part, its edges and its middle lines are in there, and also the frame and the arrows: the file does not say which is which, the builder finds it. Places are as for a mark: before `turn` is applied, in points, or in pixels when the drawing is a picture. `null` when the drawing is a scan or a photo and no [clean picture](decisions/163-pictures.md) (but for [a flat part](decisions/31-outline-to-part.md): there it is one closed outline with its holes, and a length without a place, named `thickness`, stands in the list), holds more than 20 kinds or 8000 lines, or one line that is farther away than 1000000 or wider than 100000, or when the person does not want them in the file: **who has the lines sees the shape of the part.** Then nothing can be built from the file, but the sizes can still be taken.
- **`drawing.projection`**: where the view from above stands. `third`: above the front view. `first`: below it. `null`: the drawing does not say it, and nobody has. The same views in the other projection are another part, so nothing is built from `null`.
- **`words`** of a size: what stands beside its number and is not in its value, such as `THRU` or `H7`. In version 1 the page wrote them into `name`. Now `name` is only what a person called it.
- **`belongs_to`** of a note about a depth: the `id` of the hole that is so deep. "Ø22 x 9 DEEP" is a diameter and a note. The number of the note is in the unit of the drawing; when the note names another one, nothing is made from it.
- **Which size belongs to which edge** is not a field: the `points` of a size stand on the lines of the drawing, and that says it.

## Rules between the fields

- Number of `points`: length 2, diameter and radius 3 on the circle, angle 3 (the corner first), note 1; or none for a size that is missing on the drawing, or that a reader could join to no line. All are on the page, and no two are the same.
- Lengths have the unit of the drawing, angles have `degree`. A scale needs a unit, and so does `unit_from`.
- A note has `text` and `about`, and no value, unit, tolerance or role. Only a note has `about`.
- `words` is null for a note. Only a note about a depth has `belongs_to`, and it names a diameter or a radius of the same file.
- `tolerance.lower` is not above `tolerance.upper`; both are differences from the value.
- The general tolerance needs a unit, and has either rules or a standard. Each rule is there once, and only one for decimals has `places`.
- Each `id` is used once, and so is each `key`; `view` and `lines_up_with` name views that exist.
- A person has no `name` and no `confidence`; a reader has a name.
- At most 2 MB, 2000 dimensions, 50 views and 8000 lines, which may all be of one kind; each text has its own limit in the schema. The page saves the sizes also when something else does not fit: it leaves that out, and says what.

Unknown fields are errors: a new field means a new version. A file of a newer version is refused with a message that says so.

## A work with its picture

The page saves the work of a picture as `<drawing>.pdf2sc-work.json`, a wrapper around both ([why](decisions/29-picture-in-the-work.md)):

| Field | What |
|---|---|
| `format` | `"pdf2sc-work"`, always the first field |
| `version` | `1` |
| `work` | the whole file of dimensions, as above |
| `picture_sha256` | only there when the picture is not the drawing's file byte by byte: the SHA-256 of the bytes in `picture` |
| `picture` | the picture in Base64, at most 32 MB before that, without what a camera wrote into its file ([why](decisions/36-camera-data.md)). Its SHA-256 is `picture_sha256`, or without that field `work.drawing.sha256`; its kind is `work.drawing.kind` |

A program that needs only the sizes takes the file of dimensions; the plugin does not read the wrapper, and says which file it wants. A wrapper whose picture is another one is refused.

## Changes

- **Version 2**, 2026-12-26 (#7): `drawing.projection`, `drawing.lines`, and for each dimension `words` and `belongs_to`. All four are needed, also when they are `null`. When the page opens a file of version 1, it saves version 2 again; what version 1 did not say is `null`. A page or a plugin from before refuses version 2 with a message that names the version. Why so: [decision](decisions/7-build.md).
- **In both versions**, 2027-01-01: `rounds` as an `about` of `drawing.assumed` ([why](decisions/598-flat-rounds.md)). All files from before stay right. A checker from before refuses a file with it as damaged, so it builds no part without these words.
- **In both versions**, 2026-12-29: `drawing.assumed`, optional ([why](decisions/303-assumed-about-the-sheet.md)). All files from before stay right. A checker from before refuses a file with it as damaged, so it builds no part without these words; the page and the plugin of this repository get it together.
- **In both versions**, 2026-12-27: `drawing.general_tolerance` and `role` of a dimension, both optional ([why](decisions/56-general-tolerance.md)). All files from before stay right. A checker from before refuses a file with one of them as damaged; the page and the plugin of this repository get them together.
- **In both versions**, 2026-12-26: `drawing.unit_from`, optional ([why](decisions/30-unit.md)). All files from before stay right, and the page adds it to an older one only when the unit is chosen there. A checker from before refuses a file with it as damaged.
- **In a work with its picture**, 2026-12-26: `picture_sha256`, optional (#36). All files from before stay right. A page from before refuses a file with it. `work.drawing.sha256` stays the hash of the person's own file.
- **In both versions**, 2026-12-26: `drawing.kind` can also be `webp`, `gif`, `bmp`, `avif` and `heic` (#29). All files from before stay right.
- **In version 1**, 2026-12-26: `key` of a dimension, optional. All files from before stay right. A checker from before refuses a file with keys as damaged; the page and the plugin of this repository get it together. The page gives a key to each dimension that has none when the work is saved.
