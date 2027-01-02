# The SolidCraft plugin

It takes the file that the [web page](web-page.md) saved, makes the sizes that you confirmed **named parameters** of the open design, and **builds the part** from them: a new body of ordinary sketches and features. Change `plate_length`, and the part follows.

**You do not need it for a new part from a PDF:** the web page [saves a SolidCraft file](web-page.md#a-pdf-from-the-drawing-to-the-part). The plugin puts the sizes and the part into a design that you have already.

It builds plates, brackets, stepped blocks, blocks with ribs and turned parts, and refuses what it does not know. Then the parameters are still there, and you draw with them: type `plate_length` where SolidCraft asks for a length.

**The first release is 0.1.0, an alpha: a wrong part is possible.** Check each size and the finished part against the drawing before anybody cuts metal. What works and what does not: [changes](../plugin/CHANGELOG.md).

**This page is about the newest state of `main`.** 0.1.0 does not have these yet: the question about a side that no view shows, small views and closed shapes that are not left out in silence, `2X`, `CENTERED`, the middle of a round at the outer end, a depth that stands in the section only, drawings without hidden lines, the field **Which views** for several parts on one sheet, a 3D picture that is left out, a hole without `THRU` or a depth that goes through, chamfer notes such as `2 X 45°`, a chamfer around the mouth of a hole, a bore that only dashed lines show, and the note `ALL HOLES THROUGH`.

## Install, update, remove

0.1.0 needs SolidCraft 0.75.0 or newer on a computer, and the state of `main` 0.76.0; SolidCraft in the browser cannot install plugins.

**Install it from GitHub.**

1. In SolidCraft open **Preferences > Plugins**.
2. Press **Install from URL…**, paste `mkinney/pdf2sc` and press **Review package**.
3. SolidCraft shows the name, the version and what the plugin asks for. It asks for no folder and no group of commands. Press **Install**.
4. The button **Sizes from a drawing** is on the **Model** tab, without a restart.

**Or install it from the file.** Download `pdf2sc-0.1.0.zip` from the [newest release](https://github.com/mkinney/pdf2sc/releases/latest). **Do not unpack it.** In **Preferences > Plugins** press **Install plugin…**, choose the `.zip`, and go on with step 3.

**Update.** When a newer release is out, the card of the plugin in **Preferences > Plugins** shows **Update to** and the version. Press it, and then **Update**. Or install the newer `.zip` as above: it takes the place of the old one. **If you tried the file from CI, do that for 0.1.0 too:** both have the same number, so SolidCraft does not offer it.

**Remove.** On the card press **Remove** and confirm. Parameters and parts that the plugin made are ordinary ones and stay in your designs. SolidCraft keeps the sizes of the last file in its settings, unless you tick **Remove this plugin's saved user settings too**.

| Step | How it was checked |
|---|---|
| Install the file, put a newer one in the place of an older one, remove it | tried in CI, with the commands behind these buttons ([install.py](../plugin/ci/install.py)), in SolidCraft 0.76.0 on Linux, Windows and macOS |
| All buttons and windows named here | **not tried**; from SolidCraft's documentation for [0.74.0](https://github.com/tangency-labs/solidcraft/blob/v0.74.0/docs/plugins.md#installing) ("Installing", "Updates", "Removing") and, for the tick at Remove, [its texts](https://github.com/tangency-labs/solidcraft/blob/v0.74.0/assets/locales/en-GB.json) |
| **Install from URL…** | the command behind it was tried with the release 0.1.0 on 2026-12-27, and gives the same program as the `.zip` ([#154](https://github.com/mkinney/pdf2sc/issues/154)). The button itself was **not tried** |
| **Update to** | **not tried**: it needs a second release |

## How it goes

1. In SolidCraft, open your design. On the **Model** tab, in the group **Plugins**, press **Sizes from a drawing**.
2. Press **Browse** and choose the folder of the file, often Downloads. Type the name of the file: it is called after your drawing, such as `plate.pdf2sc.json`. **Take the newest one:** when you save a second time, the browser gives the file another name, such as `plate.pdf2sc (1).json`, and the old one stays beside it. Or open the file in a text editor, copy everything and paste it.
3. Press **Show the sizes**. A table opens beside your design. Above it stands which file was opened, the unit with the largest size in both units, such as "50 mm wide (1.97 in)", which page of the drawing it is, and what the title block says. **Is this size possible?** If not, the unit is wrong: change it on the web page and save again. It also says when nobody has chosen the unit. Nothing in the design is changed yet.
4. Look at the last column, **Look at this**. Double-click a row to tick or untick it. To change a name, click the row and press **Rename**.
5. Read the lines above the table: **what will be built and what not**, with the names and sizes, or why nothing can be built.
6. Press **Build the part**. It makes the ticked parameters too. Or press **Make parameters**, if you only want those. One Undo takes all of it back.

| Take it? | |
|---|---|
| YES | It becomes a parameter, or the parameter is changed. |
| no | It can be ticked, but you have to do it. |
| - | It cannot be taken. The last column says why. |

## What it builds

| | |
|---|---|
| Plates and brackets | the outline with round and cut corners, steps, slots and windows that go through, holes that go through or have a depth, counterbores, the holes of threads, through or with a depth, chamfers with a note such as `2 X 45°` or `C2`, also around the mouth of a hole when a section and the view of the hole both show it |
| Blocks with ribs | what the outlines of the views leave together: ribs that stand on a base, with sloping sides and rounded tops. The holes as in a plate |
| Plates with one view (after 0.1.0, not released yet) | the same as above, when you type the thickness on the page. A hole without a word about its depth goes through, and that is said under "Assumed", also when all lines of the sheet are of one kind |
| Flat parts from a picture (after 0.1.0, not released yet: [build it](#build-and-test)) | one outline of straight edges, with round holes that go through, and the thickness that you typed on the page |
| Turned parts | steps, chamfers and grooves outside; bores and grooves inside, when the drawing shows a section, or when dashed lines and the circle in an end view show them. A hole beside the axis that the drawing calls `THRU` and gives a place for ([the rule](decisions/201-axis-holes.md)). The part can stand on the drawing, the view of its end can be anywhere, and a diameter can lack its sign: what was taken is said and marked ([the rule](decisions/188-turned-readings.md)) |

- **Only from sizes that you confirmed.** It needs all of them: a size that is not ticked, or that has another value in your design, stops it, and it says which one.
- **It needs the lines of the drawing.** They are in the file when the drawing is a PDF from a CAD program and you left the tick at step 5 of the page. From a picture they are in it only when the page has read [a flat outline](web-page.md#a-picture-of-a-flat-part), and you pressed "Get the part". From any other scan or picture it builds nothing yet.
- **Your names win.** A size without a name is called after what it is on the part, if that is known: `total_width`, `total_length`, `hole_1_diameter`, `hole_2_depth`.
- **What it assumes is said, and you can change it.** Before you build and again in the result stands a line that begins with "Assumed":
  - **A thread without a drill** (`4X #4-40 UNC-2B THRU`) gets the usual tap drill, for about 75 % of the thread, from [public tables](decisions/62-tap-drill.md). Its parameter is named after the thread: `thread_4_40_drill`. For another drill write it into the note on the web page (`#4-40 THRU, .0935 DRILL`), or change the parameter, before or after you build. A drill in the note has to lie between the core and the outside of its thread, and a thread that is not in the table needs its drill in the note; else it is a question. When you let the program measure what is missing, it takes the hole of such a thread as it is drawn, marked "?? check this:", but never the outside of the thread. `4X` in the note says how many holes it is for. The holes on the drawing have to be as large as the thread can be: at its drill, its core or its outside. If a hole with a size and one without can both have the thread, it asks which one. The thread itself is not cut: the hole has the size of the drill.
  - **A thread with one depth** (`#4-40 UNC-2B .50 DEEP`) gets a hole that is so deep, because nobody says how much deeper the drill goes. A PDF that is opened in SolidCraft, and a design that the page saves, mark it "?? check this:". Write both (`#4-40 .50 DEEP, DRILL .62 DEEP`) and the hole is as deep as the drill; with `DRILL THRU` it goes through. When another view shows the hole from face to face and the note says less, it is a question.
  - **`TYP`** counts for all equal rounds of its view that have no size of their own.
  - **Rounds that are drawn almost alike** count as equal when `TYP` or a count at one of them says so, because some files round their places. A count has to be exactly the number of such rounds, none of them may have another size, also not one for reference, and the largest and the smallest may differ by no more than 3 %. So this rule never takes R5 and R5.2 for one. Rounds less than 0.12 points apart on the paper always count as equal: on a sheet of 1:5 that is also R5 and R5.2.
  - **A round without a mark on the drawing** goes to the round that it fits, if there is only one. If more fit, it is a question.
  - **A diameter that is drawn in another size** than its number says, by more than 2 %, is built as the number says. The panel and the result say how wide it is drawn, and the result does not say that each view looks like the drawing. Look whether the number was read right. The other whole circles that `TYP` or a count at it is for are compared too, so on a sheet of 1:5 it says that a hole beside a `Ø5 TYP` is drawn 5.4 mm wide. That holds for rounds that are only dashed too, and for the holes of a thread, each of which may be drawn as wide as its core, its drill or its outside. On a large sheet the comparison after building still refuses such a part. A diameter of a turned part is compared with each edge of its side view that was built by it. The holes of a [flat part from a picture](web-page.md#a-picture-of-a-flat-part), or of a plate with one view whose lines are all of one kind, are not compared.
  - **`2X` at one of two equal places** counts for the other one, when there are exactly as many as it says. A count can also stand for ribs and gaps together, or for equal steps: for all straight sides of the outline that are as long. If there are more or fewer, it is a question, also when each place has its size.
  - **A hole without `THRU` or a depth** goes through when another view shows both of its walls from face to face. It also does when only the view of its end shows it for sure, and nothing on the drawing speaks against it, such as a depth in a note or a hidden line that ends inside: [the rule](decisions/201-always-a-file.md#a-hole-that-only-the-view-of-its-end-shows). Else it is a question.
  - **`2 X 45°`**, also written `C2` or `2 X 2`, gives both lengths of the slanted edges that are drawn that large. Their number has to fit the count in the note. `2X 45°` and `2X 2` can also mean two edges, so they are a question. `2 X 2` can also be two sizes: its size is marked "?? check this:", and it stays a note when its count does not fit or another note gives the edges. The page does not read `C2` or `2 X 2` by itself: mark them there as a note.
  - **`CENTERED`** beside a length puts it evenly about the middle of its view. If it is not drawn there, it is a question, also when each place has its size. On a [flat part](decisions/31-outline-to-part.md), from a picture or from a PDF with one view, it can also stand beside the length from an edge to a hole that is in the middle.
  - **The middle of a round at the outer end** lies one radius from that end.
  - **The outer round of a bent wall** goes about the middle of the inner one, when it is drawn so. Its radius then follows from the wall and the inner radius, and a wall beside it that has no size is as thick as the other one; both are said. When it is drawn larger or smaller than that, or when the marks of the inner size can also mean the outer round, it is a question.
  - **A drawing without any hidden line** is built, and what none of its views shows is taken as not there.
- **A round that its view shows only dashed** lies on the far side (#110). It is a round boss when the outline of another view has a step there, exactly as wide, and nothing else stands behind that face. A step that is as wide as two such rounds, each with a size of its own, says it for neither. It is a hole from behind when that outline is flat there and a depth beside the size, or its walls and its floor in another view, say how deep it goes. Else it is a question.
- **An angle that the lengths say too** stops nothing: the part goes by the lengths, and the angle is compared with them.
- **A word that is drawn as lines** inside of a view is not built, and its lines are named ([when it is one](decisions/168-pdf-to-part.md#what-is-accepted-without-a-persons-look)).
- **A depth can stand in the section only,** at its own dimension line. It is taken for the hole whose walls end there.
- **A size for reference, in brackets or with `REF`, is skipped,** and the panel names it. Only a round that has no other size, or a place that no other size gives, is made with it, and that is said too.
- **Several parts on one sheet (after 0.1.0, not released yet):** the panel lists the views with their numbers and says which ones line up. Open the file again and type those of one part into **Which views**, such as `1, 3`. What you did not choose is named with its sizes. [How it is decided](decisions/102-one-part-of-a-sheet.md).
- **A 3D picture of the part is left out** when no size stands at it, and the panel says so.
- **One size at several equal rounds** needs a count or `TYP`. Without it the panel asks: type how many times on the web page. The importer and the page that saves a design [take it for all of them](decisions/201-assumed.md), with a mark. The same goes for round corners that are drawn almost alike, by the limits above ([#127](https://github.com/mkinney/pdf2sc/issues/127)).
- **The frame of the sheet, its title block and centering marks are no views.** The panel says how many lines it left out.
- **A hole can be drawn in a somewhat thinner line than the outline (after 0.1.0, not released yet).** It needs a size like every other one. A thin circle is only named. [When it is a hole](decisions/201-drawn-holes.md).
- **A sheet can draw everything in one width of line (after 0.1.0, not released yet).** Then the edges are the lines that close a shape, and what ends at nothing belongs to the sizes. [What is taken and what is asked](decisions/109-one-width.md).
- **A hidden line can be many short lines in the file (after 0.1.0, not released yet).** They are put together when a thinner pen draws nothing else. [When that is so](decisions/201-dashes.md).
- **A view can be small.** What lines up with another view is a view, also when it is as small as an arrow. A closed shape that lines up with none is a question. When it is drawn in another width than the edges, as tables and symbols are, the panel only names it: look whether it is a view. It also counts the lines beside the views that close nothing and belong to no size.
- **Each place hangs on the parameters.** If the drawing gives a size twice, by itself and as a sum of others, the part goes by one of the two, and the panel says which one changes nothing.
- **Nothing that is there is touched.** The part is one new body in the active component, named after its drawing.
- **It stands as the front view shows it (after 0.1.0, not released yet):** what is up on the drawing is up (Z) in the design. Version 0.1.0 lays it on its back.
- **Then it is measured.** The plugin looks at the new part from the sides of the drawing, compares each line and each size with the file, and says the result. If something does not fit, nothing is built, and your design is as it was.

It refuses, and says why: a place or a diameter without a size, sizes that do not add up, a hole without `THRU` or a depth when something speaks against that it goes through, a hole with a word beside it that it does not know, views from which the shape is not clear, **a side that no view shows**, a closed shape or a dashed line that it cannot place, a length or a diameter that nothing on the part goes by, a depth that no hole and no bore has, a projection that nobody has named, an angle that is needed or that the lengths contradict, pockets, a thread when nothing says that it goes through or how deep it is, a plate with one view only and no thickness, a drawing without hidden lines where the part has one at a place that no other view shows. Other notes are not built, and that is said too.

**"What does it look like from there?"** Two views with only straight sides fit a square bar, a three-cornered one and one with a round side. The plugin does not take the square one: also a plain plate in two views is refused. A third view, a step, or a hole that goes through answers it. There is no way to answer in the plugin or on the page yet: until then, draw the part with the parameters. [Why](decisions/78-nothing-left-out.md).

### Tolerances

- **They go onto the dimensions in the sketches:** `±0.1`, `+0.2 -0.1`, and the fit of a hole such as `H7`. A size without one of its own gets the general tolerance of the drawing, and it is called so. One that you only assumed on the page is called ASSUMED everywhere.
- **The part has each size as it is written,** never the middle of its limits. For `.625 / .622` the plugin says which one the part has.
- **A size for reference** that the part is made with is marked as such in SolidCraft, and a **basic size** (in a box) as exact. Neither gets a tolerance.
- **Not every size has a dimension in a sketch.** A thickness, a depth, a radius and the diameters of a turned part have none: their tolerance stands only in the comment of the parameter. The result says how many were set and how many are only notes.
- **A part that is built already** keeps the tolerances that it got. If they are others now, build it again.
- **Look whether SolidCraft's own drawings and STEP files show them,** before a shop gets the file, and write them there yourself if not. Up to version 0.71.0 they did not. SolidCraft says that [0.75.0](https://github.com/tangency-labs/solidcraft/releases/tag/v0.75.0) puts them into STEP files with PMI; we have not tried it ([its issue](https://github.com/tangency-labs/solidcraft/issues/39134)).

Why so, and what was tried: [decision](decisions/57-tolerances.md).

**A line can be taken for something else.** The plugin goes by the lines that are as wide as those your sizes stand at. Others inside of a view are mostly leaders. It says how many there are, before it builds and in the result: look whether one of them is an edge.

How well it does: [the numbers](results.md#the-plugin).

## What it takes

- **Ticked at the start:** a size that is confirmed, new in the design, and without an open question. All others are shown and not ticked, and the last column says why: it is doubtful, it does not fit its marks on the drawing, its text is no plain number (`1.5 THK`) or can mean two things (`1,250`). A size that is not confirmed, has no number, or whose text says another number than its value cannot be ticked: correct it on the web page.
- **Names** come from what you typed on the page: "plate length" gives `plate_length`. Without a name, a size is called after what it is on the part: `total_width`, `hole_2_from_left`, `depth_at_front`. A length between two edges inside has only its direction, such as `width_inside`, and `_2` tells equal names apart. It is `length_1`, `diameter_2`, `radius_1`, `angle_1` when the part cannot be built or does not go by that size. When a name is not as you typed it, the last column shows your words. A new name does not tick a row.
- **The size stays as it stood on the drawing:** `2.40 in`, `3 7/16 in`, `120 mm`, `45 deg`.
- **The comment** of the parameter holds the rest: the text on the drawing, the tolerance, how many times, what was corrected or doubtful, what does not fit, and which drawing.
- **The general tolerance** stands above the table, with who said it: from the drawing, typed by a person, or ASSUMED. It changes no number. The last column says at each size what it gets from it, or why it gets none, and the comment has it too.
- **Not in the table:** where the marks are, which view a size is in, and how sure a program was in percent. Look at them on the web page. A long text ends with `...`.

## The second time

Open the changed file again. The plugin finds its parameters by the mark in their comment, also when you renamed them, and shows both sizes side by side. Behind a formula or another unit stands its value. **It changes only the parameters that you tick, and with them every part of the design that uses these.** What is not in the file stays in the design and is listed. A parameter that did not come from pdf2sc is never changed: if it has the same name, give the row another name.

- **A mark that you deleted and set again** is a new size for the plugin. While the design has a size of the same kind from this page that is not in the file any more, the new one is not ticked, and you decide whether it is another one.
- **A file that an older page saved** has no lasting marks. Then the table says "may be this size" and shows both names. If it is the same size, tick it. If it is a new one, press **Rename**. To end these questions, open the work on the web page, save it again, and tick each size once.
- **More than one page, or more than one drawing:** each page has a file of its own. A size from another page or drawing is never taken for one of this file.

- **A part that the design has already** uses the same parameters as the second one that you build from this drawing. Above the table stands its name before you press anything: that a tick changes it too, with the old and the new size, or that both parts change when you change a size later. The result says which parts changed, as SolidCraft measures them. To keep the old part as it is, open the file in a new design and build the new part there. [What it cannot know](decisions/54-older-parts.md): a part that you renamed is not named before, only after.

When the design changed after the table was shown, nothing is done, and you look again.

## What it may do

- In the design: list, add and change parameters, make sketches and one new body, and measure. The only thing that it deletes is a cut of its own, which it makes to look at the part as the section on the drawing does.
- Files: **SolidCraft gives it the right to read the whole folder that you choose, for that one run.** The right ends with the run and is not kept. The plugin opens only the file that you name. It is a folder because a plugin that works in the open design cannot ask SolidCraft for one file. If you do not want that, paste the text: then it can read no file at all.
- No network: SolidCraft gives none to any plugin. SolidCraft itself asks GitHub at its start and once a day whether there is a newer release of this plugin; you can turn that off in its settings.
- It keeps the sizes of the last file in SolidCraft's settings on your computer, so that the table knows them at the next click.

At most 200 dimensions in one file, notes included. For more, save the work twice on the web page, each time with a part of the dimensions deleted: the plugin still knows each one. It asks about the sizes of the second file, because the first ones are not in it. The part can only be built from a file that has all of its sizes.

## Build and test

It needs Rust with the target `wasm32-unknown-unknown`, `wasm-tools`, Python 3 and `solidcraft-cli` 0.76.0. [ci/install-tools.sh](../plugin/ci/install-tools.sh) gets the last two for Linux.

```sh
cd plugin
cargo test
sh package.sh target/pdf2sc
solidcraft-cli plugin check target/pdf2sc
solidcraft-cli plugin test target/pdf2sc --require-cases
python3 -I ci/clicks.py target/pdf2sc <empty folder>
python3 -I ci/again.py target/pdf2sc <empty folder>
python3 -I ci/builds.py target/pdf2sc <empty folder>
python3 -I ci/flat.py target/pdf2sc <empty folder>
```

Parts from drawings, compared by number: [by_plugin.py](../tools/roundtrip/by_plugin.py). `cargo run --example plan -- <file>` prints what would be built. The [web page](web-page.md#can-it-be-built) uses the same rules before the save: `page/` is the plugin without its interface to SolidCraft, and `cargo test --workspace` tests it too. A new rule needs no change there; when its advice should have other words on the page, they go into `page/src/here.rs`. What was decided and why: [parameters](decisions/7-plugin.md), [the part](decisions/7-build.md), [flat parts](decisions/31-outline-to-part.md), [the release](decisions/7-release.md), [tolerances](decisions/57-tolerances.md), [what follows without a number](decisions/90-what-follows.md), [one part of a sheet](decisions/102-one-part-of-a-sheet.md). [test_precision.py](../tools/roundtrip/test_precision.py) follows made-up sheets from the text on the drawing to the measured part and the tolerances that SolidCraft has.

CI packs the plugin once, on Linux, and tries this one file on Windows and macOS too: [systems.py](../plugin/ci/systems.py) builds a part from a sheet whose folder and name have spaces, `ä` and `日`, compares each number with the part of Linux, and opens the design that Linux saved. [solidcraft_cli.py](../plugin/ci/solidcraft_cli.py) gets `solidcraft-cli` 0.76.0 for these two.

### The importer: a PDF or a picture opens in SolidCraft

**In no release yet.** `plugin/importer` is to become the one plugin of pdf2sc: its name is `pdf2sc`, its id `pdf2sc-open`. A PDF from a CAD program that you open or drop on the window becomes a new design, never a part of an open one, with **the part** in its true size and its sizes as parameters.

1. Open the PDF. SolidCraft shows a form.
2. **Change nothing the first time,** and press **Open**. A drawing that says everything becomes its part. When something is missing or does not fit, the part is built with as few guesses as can be, **the names of the design and its body begin with `CHECK:`**, and the first line of the report says what was guessed. Saving renames the design after its file, while the body keeps `CHECK:`.
3. When there is no part, the first lines of the report say what is wrong and what to do. Open the PDF again and do that in the form: most often, type the **Thickness, if the drawing lacks it**, such as `10 mm` or `3/8 in`. Then press **Open**.

- **What the drawing leaves out can be assumed:** a hole that is drawn in the middle, one size for equal rounds, and a length that is measured from the lines when their scale is sure. Each has its mark "?? check this:" with the reason. [When it is not](decisions/201-assumed.md): a sheet that is not to scale, sizes that do not fit its lines.
- **What the sheet calls not to scale is built by its number:** an underlined size, or one with `NTS`, has the mark "?? check this:". When all of the sheet is not to scale, the report says that nobody compared the part with the lines ([how](decisions/301-sanity.md)).
- **When something is missing or does not fit** is one choice in the form ([why](decisions/188-asked-in-solidcraft.md#one-drop-one-part)). **Build it, and mark each guess** is chosen at first. The plugin tries, in this order and with as few of them as it can: what is drawn in the middle stands there; missing sizes are measured from the lines, when their scale is proven; the part is one flat plate, as thick as its edge says; one line that does not fit is left out, and the report names it. Each guessed size says "?? check this:" and why. A flat plate never takes the place of a part that shows more. When two different parts come out equally well, there is none, and the report says which two. A thickness that is nowhere on the sheet is still asked for. **A note about a hole or another shape that is not in the part** puts `CHECK:` before the names of the design and its body too, also when nothing was guessed. **Stop and tell me** builds none of these, and the report says what is missing.
- **A sheet that shows several parts** gives no part when two signs say so: numbers in circles that point into the views, a list with several parts, `AS LISTED`, a title such as `PUMP ASSEMBLY`, names of parts ([the rule](decisions/293-several-parts.md)). With one sign alone the part is built, the names of the design and its body begin with `CHECK:`, and each size asks.
- **`ALL HOLES THROUGH`** on the sheet counts for each hole that has no depth of its own, so none of them is asked about. [When it does not](decisions/201-always-a-file.md#a-hole-that-only-the-view-of-its-end-shows): beside a text that the plugin does not understand, a depth that no hole has, or a floor or a step that is drawn, and in a saved file, which does not have all texts of the sheet.
- **Nobody has checked the part then, and the report says so.** A doubtful size has its likelier value, and its comment in **Parameters** begins with "?? check this:" and the reason, so that the mark is seen in a narrow column too. **To find them, type `check` into the Filter of Parameters.** The report has a row for each, with its value and what to check; many with the same question stand in one row with their count, and **Details** has the list. Compare the part with the sheet before anybody cuts metal.
- **What stands on the sheet and is not used is in the report too:** a note such as BREAK ALL EDGES, a general tolerance that is not clear, a loose tolerance, a dimension line without a number. Each row is one short message. A general tolerance that is not clear stands in the comment of each size that has none of its own too, with the reason ([#73](https://github.com/mkinney/pdf2sc/issues/73)). What can make the part wrong is red ("Left out") and says what to compare. A general tolerance and sizes for reference only are notes ("Note"): they change nothing of the part. What is proven to belong to the sheet is not in it: its frame and title block, a stamp, a revision mark, a finish sign, the sign of the projection. What is not proven stays red, such as a logo ([why, and what SolidCraft does with a report](decisions/358-quiet-report.md)).
- **The part stands as the front view shows it, and is shown alone.** The drawing lies flat to the left of it and is hidden: press the eye of **Original drawing (does not change)** under **Canvases**. Then choose the view **Top** and zoom out: a plugin cannot move the view for you. The drawing does not follow the part when you change a size.
- When the shape, the unit or a needed size cannot be found, or the part would not look like the drawing, there is no part. The report says why and what to do next, and you get [each view as a sketch in true size, and the sizes](decisions/201-always-a-file.md). The views of one part stand on their own planes, folded round one corner, and the report says when it is [not sure that all are of one part](decisions/360-one-or-several.md). The name of the design begins with NOT A FINISHED PART. **The sketch has the dimensions of the drawing:** change a size in Parameters, and the outline follows, but for what the report names. When only the thickness is missing, there are two ways to go on: open the PDF again and type it, or choose **Extrude** and the outline.
- **The unit:** when the drawing does not name it, its numbers, tolerances, threads and scale can show it. Two of these signs or more, and none against them, are needed; then each size says "?? check this:" and why. When less than that shows it, the unit is a guess, and when nothing does, it is mm: the part is built, the names of the design and its body begin with "CHECK:", and the first line of the report asks you for the unit. So it is when the sheet names both units and its sizes and lines fit only one of them. With **Stop and tell me** there is no part then. There is none either when the signs disagree. **Unit** in the form settles it: From the drawing, Inches or Millimeters. Your choice goes before the drawing. When the drawing says the other unit, the first line of the report tells you. When it does not say any, the first line does so with a part, and the row "Check the unit" without one. How it is decided: [the signs](decisions/187-unit-from-the-sheet.md), [too few of them](decisions/311-sheet-facts.md). When each size has mm and inches, one of the two was converted, and the report says which one was taken when the drawing does not say it itself or something is against it ([the steps](decisions/201-ends-and-units.md)).
- **A drawing that mixes inch and mm:** a size with its own sign, such as `1/2"` or `22 mm`, is taken in that unit, and the report says it once: "This drawing mixes inch and mm: 4 sizes were taken in inch", with their names in **Details**. So is a depth, such as `X 6 MM DEEP`. A size without a sign takes the other unit only when its line fits only there, or when it is a fraction on a drawing in mm, and then it is marked "?? check this:". When as many lines fit in one unit as in the other, each of these sizes asks ([how it is decided](decisions/301-unit-kinds.md)).
- **A sheet that lies on its side or a little askew** is turned upright, with its picture, when nearly all of its letters and long lines say so. [What else is taken from a sheet](decisions/201-more-sheets-read.md).
- **When no size is found,** the report says why: the page is only a picture, its drawing is a picture among words, its numbers are drawn as lines and could not be read, its numbers were read without the lines that they measure, its only numbers stand at no line, or its texts were not understood as sizes. It also says what you can do. For the first three that is: save the page as a picture, best as PNG, and open that. When there are sizes, but they end at pictures and the lines make no view, it says that the views may be pictures: save the PDF again with its views as lines, not shaded.
- **A PDF whose letters are all drawn,** as filled shapes or as single strokes, is read too ([#492](https://github.com/mkinney/pdf2sc/issues/492)): each letter is recognized by its form, and the lines, arrows and circles are those of the file. Each size says "?? check this:", the name of the part begins with "CHECK:", and the report has the row "Check each size: they were read from drawn letters". Single strokes are letters only where they stand in a row, as high as each other and by one pen; any other short line stays a line of the part, and so does a row of closed outlines, such as keyholes, that no size uses. A digit that touches a line is not read: then the size asks, and a note is named in the report. Where a size of the sheet is text or stands in filled letters, its strokes stay as they are.
- **Letters that are drawn as lines on a sheet with other texts** are not read, and the report says so in a row. When there is a part, only what was guessed stands before it: "Not read: letters drawn as lines, in 3 places. Look at the sheet". Its first line says it too when it has room: beside "This is page 1 of 3" and doubtful sizes it has none, and beside a guess it can have none. A size beside such letters says "?? check this:". [What is found](decisions/187-unit-from-the-sheet.md#letters-drawn-as-lines-beside-texts).
- **A picture opens too: PNG, JPEG or WebP,** such as a screenshot of a drawing, with dark lines on light or light on dark. **Choose the Unit** when the drawing does not name it: a picture does not show how large its paper was. Each size says "?? check this:", because a number can be misread. Most pictures give the views and the sizes, and no part yet. Letters should be 12 pixels high or more, so take a large screenshot. A photo, a shaded picture, a drawing that is turned, and a picture with too many pixels (more than about 4000 x 3000; a PNG can have more) are refused in one sentence. Specks of an old scan are taken out first. When something as large as letters could not be read, the report says where: look there for a missing size. [How it is read](decisions/163-pictures-in-rust.md), and [what is done about scans](decisions/163-scan-faults.md).
- **Review first** in the form gives the sheet with its lines and all sizes, and no part.
- **The file that the web page saved** opens with it too: **Plugins** menu, **Open sizes from the web page**. It has no picture of the sheet. When there is no part, the report says how many of its sizes are in **Parameters**, and why each other one is not. A thickness that the file has counts, and not the one in the form: correct it on the web page.
- With **Remember these options** SolidCraft fills in what you typed the last time. Look at the thickness and the unit then: they were those of another drawing. SolidCraft remembers nothing unless you tick that box.
- Tolerances stand in the comments of the parameters.

It builds what the other plugin builds, and most drawings are still refused: of the PDFs in `tests/` it builds the [shop sheet](../tests/drawings/15-shop-sheet.pdf), eleven made-up plates, eight sheets of a made-up shaft or plate with and without signs of an assembly, the [step pin](../tests/drawings/03-shaft.pdf) with one measured diameter, and with a typed thickness the [plate](../tests/drawings/01-plate.pdf). [samples.json](../plugin/importer/tests/samples.json) has the reason for each other one. Of several pages it opens the first one and says so. A PDF that holds only a scan, a file with a password or a damaged one is refused in one sentence. From the root of the repository:

```sh
cargo test --workspace --all-features
sh plugin/importer/package.sh target/pdf2sc-open
solidcraft-cli plugin check target/pdf2sc-open
solidcraft-cli plugin test target/pdf2sc-open --require-cases
python3 plugin/importer/ci/test_import.py target/pdf2sc-open <empty folder>
```

The last one opens each PDF of `tests/`, 14 pictures and eight made-up sheets in SolidCraft, and compares the volume, the box and each size of a part with the known ones. It also puts one wrong number at each place of the made-up sheets: none of them may give a part. And it chooses the unit of sheets that do not say it, the right one and the wrong one.

What was decided: [how a PDF is read](decisions/166-open-a-pdf.md), also about the release, [how it becomes a part](decisions/168-pdf-to-part.md), and [what is asked in SolidCraft](decisions/188-asked-in-solidcraft.md).

### Not tested

These tests run without a window. On 2026-12-28 the importer was tried by hand in the window of SolidCraft 0.75.0 on Windows, with no other plugin installed: **File > Open** with the [plate](../tests/drawings/01-plate.pdf) and the bracket, and the [shop sheet](../tests/drawings/15-shop-sheet.pdf) dropped on the window. The form came each time. The shop sheet became its part without an answer; the plate did after its thickness was typed and a tick was set that the form no longer has; the bracket has no size for one place, and the report says where to look. A second look, in SolidCraft 0.76.0, is [in #201](https://github.com/mkinney/pdf2sc/issues/201#issuecomment-8179394352). What confused in both is in [#211](https://github.com/mkinney/pdf2sc/issues/211), and was changed afterwards: **the form and the report as they are now have not been seen in a window yet,** and the two pictures show them as they were on 2026-12-28.

![The report after the plate was opened](window-report.png)

![The shop sheet, dropped on the window](window-shop-sheet.png)

Not tried in a window: the names and the order of the form, the texts of the report and the mark "?? check this:" as they are now; macOS (the second look was on Linux); other plugins installed beside it; a file saved by the web page; **Review first**, a chosen **Unit** and a PDF that is refused; the table of **Sizes from a drawing**; and the right to a folder for one run.
