## #495 - What a note in another language says without a question

**Proposed** in the pull request that adds this file ([#523](https://github.com/mkinney/pdf2sc/pull/523)). No comment of the owner accepts these forms yet.

**Why a decision.** The accepted rule is to build on the first drop and to mark each guess ([#188](https://github.com/mkinney/pdf2sc/issues/188#issuecomment-8187397863)), and on 2026-12-31 the owner said of sizes that are measured that a part to check is worth more than a refusal ([#494](https://github.com/mkinney/pdf2sc/pull/494#issuecomment-8276444573)). Neither speaks of these forms. What stands below gets **no** mark of its own, because [#495](https://github.com/mkinney/pdf2sc/issues/495) says what it means. The other doubts of a size stay, such as one against its line.

**Taken without a question**

| Text | Is | Only when |
|---|---|---|
| `4-Ø5`, `4-M6` | four of them | the sign Ø or a large M stands behind the dash. `4-5` is asked, and `12-m6` is a shaft with its fit. `12-M7` is marked: M7 is a usual fit of a hole and hardly used as a thread, so it counts only with a pitch, `4-M7X1` |
| `倒角 C2`, `FASE C2` | a chamfer, 2 x 45° | the table has each word of the text, and it has no other number and no sign that changes one |
| `C0.5` alone | a chamfer, 0.5 x 45° | the sheet has Chinese or Japanese signs, and the number has a point. `C2` alone stays a note: it can be a view, a datum or a zone |
| `Ø6.6 完全贯穿` | the same as `Ø6.6 THRU ALL` | the table has each word of a Chinese text. No native speaker has looked at [the table](../../reader/src/sizes/languages.txt) yet |

**Not taken.** A text with a chamfer that is not understood whole, such as `倒角 C1/16` or `C0.5-1`, stays as the sheet has it, with its doubt. A word that is not in the table is marked and named. `CHAMFER C1` in English keeps its doubt, as before: the table changes no English chamfer.

**What can go wrong.** A sheet that writes `4-Ø5` for something else than four holes gives four without a mark of its own. **A fit of a hole can be M5, M6 or M8 too:** `12-M6` and `12-M8` can mean a hole of 12 with that fit, and are read as twelve threads without a mark. The letters do not tell the two apart, and the reader does not know which round a thread note points at, so no simple witness settles it there. Marking them would mark `4-M6` and `6-M8` as well, which #495 calls a count. What is left is the number of holes: a count that fits no group of equal holes is refused when the part is built, but that question does not say that it can be a fit. A wrong word in the table gives a wrong meaning in each note that has it.

**The other way:** the same readings, each with "check this". Then each hole of most Chinese sheets has a mark, and the mark no longer says where to look.
