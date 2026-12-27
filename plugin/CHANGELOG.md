# Changes of the SolidCraft plugin

The part of a version is also the text of its release. Before a version is tagged, its date takes the place of "not released".

## 0.1.1 - not released

**Still an alpha. A wrong part is possible: check each size and the finished part against the drawing before anybody cuts metal.**

- Builds a flat part from a picture too: one outline of straight edges with round holes that go through, when the page has read the outline and you have looked at each size and typed the thickness. From any other scan or picture it still builds nothing.
- A plate with one view only is still refused when it has no thickness.
- The text and the pictures for the SolidCraft Workshop.

## 0.1.0 - 2026-12-27

**An alpha: an early version, to try out and to help with.** The [web page](https://labs.craftydevs.org/pdf2sc/) reads the sizes on a shop drawing, you check and correct them, and this plugin builds the part in SolidCraft, with sizes that you can change. It needs SolidCraft 0.75.0 or newer.

**A wrong part is possible: check each size and the finished part against the drawing before anybody cuts metal.**

**Works today**

- Reading a clean PDF from a CAD program: 1484 of 1488 sizes right, on drawings that our own program made of simple parts.
- Reading a clean printed scan: about nine of ten sizes right on scans of our own drawings. You confirm each one.
- Your confirmed sizes become named parameters.
- Simple plates, brackets and turned parts are built from a CAD PDF: all 42 parts of our own test came out the same.

**Does not work yet**

- Most real drawings: on private ones of other people, about half of the sizes are right without a question, and most do not become a part. Nobody else can check this.
- Known fault: a thin three-cornered bar is built as a full square bar, without a word ([#78](https://github.com/mkinney/pdf2sc/issues/78)).
- Building from a scan, handwriting, pockets, threads that do not go through, tolerance frames, several parts on one sheet.
- The plugin was tested with SolidCraft's command line, not in its window: all tests on Linux; on Windows and macOS it installs, and builds one part as on Linux.

**How to help**

- A drawing that fails, knowledge of how drawings are read, code, or a piece of this that you already have: [tell us](https://github.com/mkinney/pdf2sc/issues/new/choose), even if it is not finished.
- Attach only a drawing that everybody may see. [More](https://github.com/mkinney/pdf2sc#how-you-can-help)

**What it does**

- Shows the sizes of the file in a table, with what is doubtful or does not fit. Nothing in the design is changed yet.
- Makes the sizes that you confirmed and ticked named parameters. Open a changed file later, and it finds them again and changes only what you tick.
- Builds the part as one new body: plates, brackets, stepped blocks, blocks with ribs, and turned parts. It says before what it will build and what it assumes, such as the drill of a thread. Then it measures the part and compares it with the drawing.
- Puts the tolerances onto the dimensions in the sketches, where there are such dimensions.
- One Undo takes all of it back.

**What it refuses, and says why**

- A size that nobody confirmed.
- Building from a scan: it needs the lines of a PDF from a CAD program. The sizes of a scan can become parameters.
- A place or a diameter without a size, sizes that do not add up, a hole without `THRU` or a depth, views from which the shape is not clear, a projection that nobody has named.
- Pockets, threads that do not go through, angles that are needed, a plate with one view only.
- More than 200 dimensions in one file.

**What to know**

- **Sizes from a scan need a look at each one.** The page can misread them. Compare every size with its piece of the picture before you confirm it.
- Threads are not cut: the hole has the size of the drill. Notes on the drawing are not built.
- SolidCraft gives the plugin the right to read the whole folder that you choose, for that one run. The plugin opens only the file that you name. Or paste the text, then it can read no file.
- Its texts are in English.
