# Fractions with a level bar: two ways, and what counts

Part of [slice 2](README.md).

A short line with a digit above and below it can be the bar of a fraction, or a line between two sizes: `12,5` above it and `32` below. A rule for the one must not spoil the other (#620). So the page is read without any rule of fractions first (`Reader::read_without_fractions`), where a line with a comma on it is taken out as each other one (#530). Then fractions are looked for; a line that was taken out, has digits on both sides and nothing on it is back in its place for that. When there is none, the first reading is the answer. When there are some, the page is read again with each of them as one sign of its row, and only the texts that have a fraction are taken from that reading, in place of those that lie on the same ink. **Each other text is that of the first reading, letter for letter, sure or not**, but for the two rows at the end of this table.

A fraction counts only when it is whole:

| what there is | what comes out |
|---|---|
| another digit beside those at the bar (`125` above it), or any other small piece at one of the two numbers: a point, a comma or a minus before, between or behind its digits | no fraction: the first reading |
| in strokes or filled shapes, ink that hangs on the bar or ends so close to it that the two are one piece: at one place more than one and a half times its usual ink and a little (`flat.rs`) | no fraction: the first reading |
| the first reading is sure of a number there that the text with the fraction does not say (`2,5` beside `25/64`) | no fraction: the first reading |
| another flat stroke, at least 0.8 as long as the bar, on the far side of one of the two numbers and nearer to it than 0.6 of its height: the next line of a column (`1`, `2`, `3`, `4` with a line between each two) | no fraction: the first reading |
| **ink of a picture**, whatever the bar and the gaps look like: a point is dust there, and a comma one or two pixels more on a thin bar | a fraction with the doubt `AtBar`, or none by the rows above |
| a small piece is near a number, but its place is one of the row: before or behind the whole fraction, a dash at the height of the bar (`1-3/4`, `3/4-16`), or a point or comma at the feet of the row (`3/4, DRILL`), which are at the upper half of the number below the bar | a fraction with the doubt `AtBar`, and the piece stays in the text |
| strokes or filled shapes, and nothing of all this | a fraction without a doubt about it |
| ink stands in the row of the fraction, at its bar, or nearer than 0.3 of a digit above its upper number or below its lower one, and its text does not say it: the top stroke of a 7 that stands apart, where `1 7/8` would be `1 1/8` | the fraction and the texts that stand there have the doubt `AtBar` |
| a text of the first reading had a part of the ink of a fraction | the rest of it is read by itself and has the doubt `AtBar` |

These do not count as a small piece at a number: a part of a digit (the hat of a 5), the inch sign, a dash farther from the feet of the number than 0.15 of a digit, and what is farther than 0.75 of a digit before or behind a number. A whole number before the fraction stands across the height of the bar, and a digit more does not.

What this gives up: two sizes at a bar that are not taken for a fraction are read as well as without fractions, and no better. Where the first reading is wrong and sure, it stays so. Two whole numbers at one line alone (`5` above it, `8` below) are the same ink as a fraction and are taken for one (#629). And a fraction with another line that close above or below it, as one that is underlined, is not put together: it is read as without fractions. The next line of a column is known only by its length: where the lines above and below two numbers are shorter than 0.8 of the line between them, or longer than three capitals, the two are still taken for a fraction, as in a row of a table (#629).

Counted beside main on 36,896 made-up pages with one size above and one below a short stroke (#620), in strokes and in pixels: 16,896 with a comma, a point or neither in numbers of two and three digits, and 20,000 by chance, a part of them fractions and some with other texts beside them.

| | pages |
|---|---|
| a number that is sure and wrong, and not so on main | **0** |
| a number that is sure and right on main and gone, outside a fraction that was found | **0** |
| two sizes, of which one was sure and right on main, taken for a fraction, with its doubt: 52 in pixels, where the comma or point had grown into the bar or was lost, and 1 in strokes | 53 |

Plain sizes as `1 3/4` and `3/8 DRILL`: 360 of 384 in strokes are the one right text, all without a doubt, and 865 of 1,152 in pixels, each with its doubt. Main reads none of them so.

`tests/both_ways.rs` holds the rule itself on a small part of such pages: what has no fraction is the first reading. `tests/columns.rs` does the same for columns of two to four numbers with lines between them. `tests/by_chance.rs` draws 3,000 pages in strokes, with and without small marks, level and on their side. Each of the 1,657 fractions is read, and 323 of the 326 without a mark have no doubt. On 79 of the 1,343 pages with two sizes a wrong number is without a doubt, as it is without the rules of fractions; the test is red when one is new. `tests/no_sure_wrong.rs` has the pages where a mark is lost most easily. In pixels, 960 pages with `2,5`, `1,5`, `3,5` or `3.5` at a bar and `32` or `64` on its other side: no fraction is sure, and on 12 of them one digit of a number that came apart (`5` of `1,5`) is, as without the rules of fractions. In strokes, 1,800 pages with a comma beside one of two digits: nothing is sure and wrong.

**What it costs:** a page without a fraction is read once, and looked through for fractions; one with a fraction is read twice. The pages by chance took a tenth longer than on main, and pages that are nothing but one fraction twice as long.
