# The web page

https://labs.craftydevs.org/pdf2sc/ opens an old shop drawing in your browser. A PDF from a CAD program is read by the page itself ([how it reads](reading.md)), and the page saves the part as a SolidCraft file. On a scan, a photo or a screenshot it finds printed sizes too, but it can misread them: compare each one with its piece of the picture, and mark what is missing. The page measures whether the numbers fit the drawing. Nothing is uploaded. Your browser keeps only the unit that you chose last.

## A PDF: from the drawing to the part

1. **Drop the PDF.** The page reads it and says how large the part will be.
2. **Answer what is missing.** The page asks one thing at a time, and only what it cannot know: how thick a part with one view is, whether something is meant to stand in the middle, how far a hole is from an edge when no size says it. It can also ask whether the part is [one flat plate, whether to take all missing sizes from the lines, and whether to build although one line does not fit](decisions/201-asked.md). What it asks about is lit up in the drawing. **Back** shows the question before, with your answer. After three questions it asks whether to go on. Many drawings need no answer. A number that the lines contradict is not taken, and a very strange thickness is asked once more.
   **What the page did not use from the drawing stands above the button**: a note such as `THK 12` or `ALL HOLES 5 DEEP`, a tolerance at no size, a line without a number, a scale that does not fit. Look whether the part needs it.
3. **Press "Save for SolidCraft"**, and open the file in SolidCraft with **File > Open**. It needs SolidCraft 0.75.0 or newer, and no plugin.

The sizes are parameters with names: change one in SolidCraft, and the part follows. The first one, `drawing_unit`, only names the unit, and its note says "?? check this:" when nobody has said it. **Nobody has checked the sizes until you do.** A size that you have not confirmed says "not checked yet" in SolidCraft, and one that the page is not sure about says "check this:" and why. The page lists those under the button. Press one, or a number on the drawing, to look at it or to change it. Compare the part with the drawing before anybody cuts metal.

The page cannot open a `.sc` again. When you have checked or changed sizes in the steps, save your work too, to go on later: the page says so after the save, and asks before that work is lost.

When the sizes make no part, or one that does not look like the drawing, the page says why, and the same button saves [its views as sketches, with its sizes as their dimensions](decisions/201-always-a-file.md). The name of that file begins with NOT A FINISHED PART. Before the save the page lists the sizes that do not agree with the sketch, and what stays when a size is changed. The drawing is in the file too, with the name of its file: **whoever gets the file can see the drawing.**

"Check or change the sizes, or save your work" opens [the steps](#the-steps) below the button. The small `.json` file there is for going on later, and for the [plugin](plugin.md), which builds the part into a design that you have already.

What is taken without your look, and why: [the decision](decisions/189-page-saves-sc.md).

## A picture of a flat part

A clean picture of one flat outline with straight edges, with or without round holes, needs no marks. Three steps:

1. **Open** the picture, or paste it. When no word on it proves which way is up, the page asks that first.
2. **Check.** The page shows all sizes in one list and on the drawing, and asks one question at a time, with the piece of the picture beside it. **Each size that was read has a `?` until you have looked at it**: a picture can be misread. What follows from the others is worked out, and the list says how. What is missing, does not add up, or is not said by the drawing is asked too: whether a hole goes through, whether holes stand in line, what a line inside the outline is. You can correct every size: press it. A number that you typed and did not take is never passed over: the page takes it or asks. What else you said, such as "It is no size of this part" or "Yes, in line", stands below the list, and one press takes it back. Then type how thick the part is, which one view cannot show, and look whether the unit is right.
3. **Get the part.** The button comes when no question is open. The page saves a file and says what to do with it in SolidCraft, where the [plugin](plugin.md) builds the part. The outline is in the file: who has it can see the shape of the part. A size that you left out stands in it as a note.

You can go to "Mark by hand" and back, and your answers in the list stay. A size that you confirm or correct there is then in the list too. What the list cannot take over, such as a size that you added, is named before you go back.

To change a saved flat part, open the picture and the file together and press the size in step 2. The list of the page would start again from the picture, without your saved answers, so the page asks before it goes there.

With a round corner, a slot, a gap in the outline or several views the page cannot do this yet. Then it goes as below. "Mark by hand" leads there too, and before you save, step 3 says what is still missing for a part.

## The steps

1. **Drop your drawing**: a PDF or a picture up to 32 MB. Or paste a screenshot, with Ctrl+V, Cmd+V or the button. Or try the example, a plate that the [plugin](plugin.md) can build. The page opens PNG, JPEG, WebP, AVIF, GIF and BMP, and HEIC only in a browser that can show it; of a moving picture it shows the first one and says so.
2. **Straighten and scale.** Turn the page upright. If it lies askew, press the two ends of a line that should be level or upright. The unit is chosen already: the one that the drawing names, else the one that you chose last time, else millimeters. Under it stands why, and the largest size in both units, such as "50 mm wide (1.97 in)": if that cannot be, press the other unit. Your numbers stay the same; only a thickness that you typed is changed with the unit, so that the part stays as thick as you said, and the page tells you. If the drawing does not name its projection and you want the part built, say where the view from above stands. Then mark a long dimension and type its number: that is the scale. When the page has read the drawing, it sets the scale by itself and says from what; only when the title block and the lengths differ, it asks. The scale of a scan is one press of yours, but for a clean screenshot whose lengths prove it, and when the page cannot tell which way up a scan stands, it asks that first. A scan that you turn is read again; that changes neither the unit nor the scale nor a size that you have confirmed. When unit and scale are read and nothing speaks against them, the heading says that there is nothing to do. "Change the scale" shows two squares to drag, one at each end of the known length; a moved end can be put back.
3. **Check the sizes.** Under the drawing stands what its colors mean, only for the signs that are on it now. Each size that was read has a tag on the drawing with its value, such as `120` or `4x Ø9`. Only where the page is not sure, the tag has a sign (`?`, `≠` for one that does not fit, `!` for one without a value or a line), the line is dashed, and the list says why in words. One line says what is left: "7 sizes read. Look at 1. The other 6 fit: confirm them with one press." No tag covers a number that the page found in the file; where there is no room for a tag, zoom in. What does not fit or has no line stands on top of the list. Press a size to see its place, how sure the page is, why it doubts, and what else it could be. At `4 HOLES` all four get a ring; when the page finds another number of circles of that size, it says so. "Move the mark" shows squares to drag: a circle has one for its middle and one for its size. "Yes, this is right" confirms it and opens the next one; you can correct every value. "Confirm all that fit" confirms the others after a question that lists them with count, tolerance and words, and then opens those that are left one after the other; a size with a fit, a limit or the like beside it needs a look of its own. **Each size from a scan** keeps its `?` (but for one in two units that [its line settles on a clean screenshot](reading.md#a-clean-picture-of-the-screen)), stands beside its piece of the picture, and is confirmed one by one. Texts that were not taken as sizes stand below the list. You can also put the readings away and mark by hand: once anything was changed or saved, the page asks first, and what you have confirmed and the scale stay.
4. **Mark the dimensions** that are missing: the tools are behind "Add a size that is missing". When nothing was read they are open, and you mark all of them. Choose length, diameter, radius, angle or note, press the places on the drawing, and type what it says. What to press next stands under the button and beside the pointer, on a phone at the upper edge of the drawing. An angle is pressed on one side, at its corner, then on its other side. When a number is near what your marks measure, the page asks: "143.64° measured: 144°?" One press takes it. A number that the page read at the marked place comes first, with its tolerance, its count and the words beside it, and also when it does not fit; then the page says so. When you mark an edge, the number of a dimension line close beside it with the same ends is offered in the same way, and the page says where it was read; from a line far away only the number is offered, and when two such sizes say different things, nothing is. An offer that you take replaces what an offer before it put into the fields, and what the page read there and you have not confirmed, but not what you typed. Else it is a number that stands at no line, one of another line, or a round one: a whole number, in inches also a fraction, in 1/16 or, when your marks are exact enough for it, in 1/64. When none is clearly the nearest, nothing is offered. What you can type: `120`, `3 7/16`, `Ø9`, `R5`, `45° 30'`. A tolerance has both limits: `±0.1`, `+0.1 -0.05` or `+0.1 0`. The part is always built with the number itself, never with the middle of its limits, and the list says so where the two differ. What can mean two numbers is refused, with the ways to write it. The page says when your number and your marks do not fit. Say so when you are not sure, cannot read a number, or miss a size on the drawing. A press on a row shows its place, a press on a mark shows its row.
   **The general tolerance** of the drawing stands above the list, and at each size without one of its own what it gets and why. When the drawing gives none, the page says so and assumes none; you can choose one or type it, and it is called assumed until the end, unless you say that it stands on the drawing. **The title block** is filled in where the page is sure, and closed; what is missing or not sure is open, with the words of the drawing to press ([how both are read](reading.md#the-title-block)).
5. **Save.** The page says what is still open, and [whether the plugin can build the part](#can-it-be-built). It also names each confirmed length, diameter or radius that has no place on the drawing: the part cannot be built from it, and a button leads back to mark its place. (A round that fits only one place finds it by itself in the plugin.) Your work is a small file ([the format](format.md)) without the drawing in it; keep the two together. It always holds a fingerprint of the drawing (its hash), so that the page finds the right drawing again; the drawing's file name is in it only if you want that. The file is called after your drawing, such as `plate.pdf2sc.json`: give it another name before you share it if that name is not for others. To go on later, drop both. **The work of a picture is saved with the picture in it**, as one file that opens again by itself: who has it sees the picture. What a camera wrote into a photo, such as the place and the time, is left out; the pixels and which way is up stay. "Save only the sizes" gives the small file, which the plugin takes. You can also save a picture of the marked drawing; below it stands how many sizes are not confirmed yet, what has no place on the drawing, and in full each size whose tag had no room for all of it. If the drawing is a PDF with lines, they are written into it too, so that the [plugin](plugin.md) can build the part: **who has the file can then see the shape of the part.** Take the tick away if you do not want that.

**A new revision of the drawing.** Drop it together with the work of the old one. The page asks first, and takes over only your list of sizes: none of them is confirmed until you have looked at it on the new drawing. Projection, title block, general tolerance and lines are those of the new drawing, or are asked again. Unit and scale are chosen from the new drawing as for one that you open for the first time, and the page says why. The page says what has changed, which sizes it does not find any more, which say something else now, and which are new. The page of the new drawing must have the same size.

Nothing that you have typed is lost without a question: not when you save the part, answer a question of the page, go to another step, row or tool, confirm all that fit, take another reading, put the readings away or the scale back, press Cancel, open something else or close the tab. A general tolerance that you typed and did not use stays in its field, also on another page of the file, and step 3 says so.

| | Mouse | Fingers | Keys, when the drawing has the focus |
|---|---|---|---|
| Set a point, choose a mark | click | tap | arrows move a cross (with Shift: small steps), Enter |
| Move a mark, after "Move the mark" or "Change the scale" | drag a square | drag a square, with a magnifier | arrows (with Shift: small steps), Enter takes the next square, Escape ends |
| Zoom | wheel | two fingers | `+`, `-`, `0` shows all |
| Move the drawing | drag | one finger | the arrows, at the edge |
| Stop | Cancel | Cancel | Escape |
| One point back, while you set points | One press back | One press back | Backspace |

What the page cannot open: more than 100 pages, pictures over 64 million pixels, a PDF with a password, TIFF. A part of a PDF that is damaged or too large is left out, and the page says so.

## Can it be built?

Before you save, step 3 says whether the [plugin](plugin.md) can build this part. If not, it says why and what you can do about it on the page. You can save in any case: then the sizes become parameters, and you draw the part with them.

- **The answer comes from the plugin's own rules.** The page carries them as WebAssembly and has none of its own. They run in your browser; nothing is sent.
- **While sizes are still open,** it is the answer for the case that they are right as they stand. When the reason is about a size that you have not looked at yet, the page waits with it.
- **It is the answer of the newest plugin.** The page cannot see which one you have: an older one can say something else. And after building, the plugin measures the part and can still refuse it. The page says so in one line.
- **When the check does not run,** the page says that it does not know.

## Build and test

Needs Python 3, Node 22, and Rust with the target `wasm32-unknown-unknown` for the reader of PDFs and [the rules of the plugin](#can-it-be-built). Without Rust nothing is built. The browser tests need Chrome and never open a window. The build downloads pdf.js, the text recognition and two font files once and checks each against a checksum.

```sh
sh web/build.sh                                       # makes target/web-page
node web/tests/all.mjs target/web-page target/smoke   # all tests side by side, with pictures
node web/tests/people.mjs target/web-page target/smoke google-chrome "keys only"   # one of them
```

The third argument is the Chrome to use. [Another test](../web/tests/browsers/way.mjs) goes the way of a person in Firefox and WebKit, the engine of Safari. It needs Playwright, in the version of its [package.json](../web/tests/browsers/package.json), which is no part of the page:

```sh
npm ci --ignore-scripts --prefix web/tests/browsers
web/tests/browsers/node_modules/.bin/playwright install firefox webkit
node web/tests/browsers/way.mjs target/web-page target/smoke firefox webkit
```

To see the page, serve it: `python3 -m http.server -d target/web-page`.

| Folder | What |
|---|---|
| `format/` | the format of the saved work: schema, checker, examples |
| `web/page/` | the page: plain HTML, CSS and JavaScript modules |
| `reader/page/`, `web/reader.sh`, `web/page/read-pdf.js` | the reader of PDFs for the page: the library in `reader/` as WebAssembly, and how it is built. It asks the view finder of `plugin/` which circle with a number can be a hole. pdf.js only paints the drawing |
| `web/tests/old-reader/` | the part of the page's old reader that only PDFs needed. CI compares the new one with it ([same.mjs](../web/tests/same.mjs)) |
| `plugin/page/`, `web/rules.sh` | the plugin's rules for the page, and how they are built. CI compares what the page says with what the plugin says ([test_said.py](../tools/roundtrip/test_said.py)) |
| `web/page/make.js`, `web/page/make-ask.js`, `plugin/save/` | "Save for SolidCraft": the questions, and the file. CI opens each saved file in SolidCraft ([test_saved.py](../tools/roundtrip/test_saved.py)) |
| `web/example.py` | draws the example. CI takes it from the page to the finished part ([test_example.py](../tools/roundtrip/test_example.py)) |
| `tests/drawings/` | twenty drawings with the truth about each size, and the script that draws them |
| `tests/scans/` | two scans of a US Navy book, with the truth about each size |
| `tests/shots/` | three made-up parts as pictures of the screen, at three resolutions, with their sizes and volumes |
| `web/tests/` | the tests; the pictures in this folder are made up |
| `web/page/send.html`, `send/` | "Send a drawing", not open yet ([what we promise](send.md), [how it goes live](send-deploy.md)) |
| `web/vendor.py` | brings pdf.js, Tesseract and the font Arimo into the build |
| `web/notices/` | the notices of the libraries inside Tesseract, for `licences.txt` |

[Pages](../.github/workflows/pages.yml) builds and tests the page in each pull request that changes more than [text](../scripts/text_only.py), the tests on four computers side by side ([page-tests.yml](../.github/workflows/page-tests.yml)). From `main`, labs.craftydevs.org takes the built page by itself, usually within an hour, and the old address on github.io leads there ([why](decisions/13-moved.md)). What was decided and why: [the page](decisions/2-web-page.md), [reading CAD PDFs](decisions/6-read-cad-pdf.md), [reading scans](decisions/5-scans.md), [pictures](decisions/29-picture-in-the-work.md), [what a camera wrote](decisions/36-camera-data.md).
