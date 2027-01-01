# Sheets whose note counts its holes once

[counted.py](counted.py) makes a block with two to four holes whose note says in one of its rows only how many there are ([#534](https://github.com/mkinney/pdf2sc/issues/534)). `python3 -I tests/sheets/counted.py --list` names the 28 forms. With an even seed the leader ends at the small round of the hole, with an odd one at the large one.

| Form | The note | What has to come out |
|---|---|---|
| `sign`, `small-x`, `behind`, `places`, `above`, `one-line`, `four`, `inch` | `2X Ø9 THRU` over `⌴ Ø14 ↧6`, with the count as `2 x`, behind the hole, as `2 PLACES`, in a row of its own | the part |
| `sign-stray`, `sink-stray` | the same beside a number that belongs to nothing | the part |
| `word`, `word-behind`, `no-word`, `sink`, `three`, `thread` | the lower row is `C'BORE Ø14`, `Ø14 C'BORE`, `Ø14 X 6 DEEP`, `CSK Ø16 X 90°`, or both; a thread is the first row | the part |
| `two-notes`, `two-and-one` | two notes with the same counterbore; the second one for one hole, without a count | the part |
| `both` | the count in both rows | the part |
| `fewer`, `low-only` | `1X` at the counterbore of `2X` holes, as drawn; the count at the counterbore only | the part, marked |
| `list` | `2X Ø9 THRU` over `M6X1 THRU`, each row at a leader of its own: two holes and one thread | the part |
| `list-alike` | the same, and a second hole is drawn as that of the thread | the part, marked |
| `one-drawn`, `one-drawn-low`, `three-said`, `more-below` | the note says more rounds than are drawn; with `-low` its leader ends at the lower row | a question |
| `one-drawn-two-leaders` | the same, and each of the two rows has a leader, to another hole | the part, marked |

[test_counted.py](../../plugin/importer/ci/test_counted.py) builds two of each with SolidCraft, and names the forms that give a question today. It is red too when the report asks how many there are although the note says it.

All other made-up sheets: [README.md](README.md).
