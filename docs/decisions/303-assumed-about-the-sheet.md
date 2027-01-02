# 303: What was assumed about the whole sheet goes with the work

**Status:** proposed in [#306](https://github.com/mkinney/pdf2sc/pull/306), for [#303](https://github.com/mkinney/pdf2sc/issues/303).

The web page reads a PDF with the same library as the importer. So it takes four things without a question that it did not take before. The importer has a row in its report for each. The page only showed them, and neither its file nor its design said them.

**One optional field** of the file of dimensions carries them, `drawing.assumed` ([format](../format.md)): what it is about, and a sentence for the person.

| `about` | What was taken | It goes when |
|---|---|---|
| `projection` | the drawn symbol, and no word names the projection | the person chooses the projection |
| `unit` | one of the two units that stand at the sizes; or the unit that alone fits the scale, when the words of the sheet name the other one ([#421](https://github.com/mkinney/pdf2sc/issues/421)); or a unit from another page of the PDF, where the page asked for a look at it | the person chooses the unit |
| `origin` | the small circle at the origin of a table of holes is no hole | never |
| `holes` | rows of that table fit no circle | never |
| `rounds` | rounds that are drawn a little flatter than round are circles, and no size proves it ([598](598-flat-rounds.md), proposed) | never |

**Where it is said:** on the page before the save, in the plugin before and after it builds, and in the SolidCraft file that the page saves: as a text parameter for each that begins with "?? check this:". For the unit it is the note of the parameter that names it.

**A row without a circle is a size without a number.** The builder makes no part with one, in the page and in the plugin, so a hole of the table cannot get lost. The person can mark the circle and type its size, or take the row out. Then the part is built, and the design still names the row.

**Dropped**

- **A question for each,** as before #303: the person would answer what the sheet shows, and the importer builds the same sheet without one.
- **To hand them only to the rules of the page:** the file that the page saves would build the same part in the plugin without a word.
- **A new version of the format:** the field is optional, as `unit_from` and `general_tolerance` were. A plugin from before refuses a file that has it, which is the safe side.
