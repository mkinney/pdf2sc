# pdf2sc: a part from a drawing

**This is an alpha: an early version, to try out and to help with. A wrong part is possible. Check each size and the finished part against the drawing before anybody cuts metal.**

You have a shop drawing as a PDF and want the part in SolidCraft. A web page reads the sizes and you confirm them; this plugin then makes them named parameters and builds simple parts from them.

![On the left two of the three views of a drawing, a ribbed base with its sizes, on the right the part that the plugin built from it](workshop-cover.png)

## How it goes

**1. The web page reads the drawing.** Open [the page](https://labs.craftydevs.org/pdf2sc/) in your browser and drop your PDF there. It marks each size that it read, those in doubt in red. You correct what is wrong and confirm what is right. The drawing stays on your computer: nothing is uploaded.

![The web page with the example drawing: the sizes that it read are marked on the drawing and stand in a list, none is confirmed yet, and five with a question mark need a look](workshop-page.png)

**2. You save a file.** It holds the sizes that you confirmed and the lines of the drawing.

**3. The plugin opens the file.** In SolidCraft press **Sizes from a drawing** on the **Model** tab. It says what it will build, what it assumes and what it leaves out. Nothing in your design is changed yet.

![What the plugin says about the example before it builds: the block and its holes, the drill that it assumes for the thread, and what it does not build](workshop-words.png)

**4. Press Build the part.** The part is a new body of ordinary sketches and features. The plugin measures it and compares it with the drawing. If something does not fit, it builds nothing and says so. One Undo takes all of it back.

![The finished part: a base with four ribs, a counterbored hole in the middle and four small holes](workshop-part.png)

**5. Change a size.** The sizes are parameters of your design, and the part follows.

![The same part twice: with the ribs as high as on the drawing, and higher after one parameter was changed](workshop-changed.png)

The drawing in these pictures is made up by us, and the plugin built the part from it.

## What works today

- **A clean PDF from a CAD program.** On drawings that our own program made of simple parts, 1484 of 1488 sizes were read right.
- **Simple plates, brackets, blocks with ribs and turned parts.** All 42 parts of our own test came out the same as the original.
- **A clean printed scan, for its sizes only.** On scans of our own drawings about nine of ten sizes were right. You compare each one with the picture, and they can become parameters.
- **One flat part from a clean picture**, such as a screenshot: straight edges and round holes that go through. You look at each size and type the thickness. It was tried only on pictures that our own tests paint.

## What does not work yet

- **Most real drawings.** On drawings of other people, about half of the sizes are right without a question today, and most of these drawings do not become a part.
- **Known fault: a wrong part without a word.** A thin three-cornered bar is built as a full square bar ([#78](https://github.com/mkinney/pdf2sc/issues/78)).
- **Building from any other scan or photo**, and reading handwriting.
- **Pockets, threads that do not go through, angles that the shape needs, tolerance frames (GD&T), several parts on one sheet.**
- **Threads are never cut.** The hole gets the size of the drill.

When the plugin does not understand a drawing, it is meant to say why and build nothing. [All numbers](https://github.com/mkinney/pdf2sc/blob/main/docs/results.md).

## What you need, and what it may do

- SolidCraft 0.75.0 or newer on a computer.
- It has no network. It asks for no permission when you install it.
- When you open a file, you choose its folder, and SolidCraft lets the plugin read this whole folder for that one time. The plugin opens only the file that you name. Or paste the text of the file, then it can read no file at all.

[All steps, also for updating and removing](https://github.com/mkinney/pdf2sc/blob/main/docs/plugin.md).

## Help us

Does a drawing fail? [Tell us what went wrong](https://github.com/mkinney/pdf2sc/issues/new/choose). Attach only a drawing that everybody may see. The code is open, under Apache-2.0.
