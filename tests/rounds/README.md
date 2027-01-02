# The barrage of rounds

Does pdf2sc find the circles and arcs of a drawing, and only these? 22,200 made-up shapes of 37 kinds go as small PDFs through the reader and through what the builder starts from. Each shape is made from its truth, so the right answer is known. No drawing of a person is in it, and no file is kept.

```sh
cargo test -p pdf2sc-importer --test barrage -- --nocapture
```

It takes some seconds and prints a table, the worst kinds first. CI runs it with the other tests.

## What is right

- **right**: each true round is there, with its middle and radius within 0.5 % or 0.05 point, whichever is more, and as far as it goes round. Where the file rounds its numbers, 0.7 of such a step is added: nobody can know it better. For less than half a round the same slip moves the middle farther, and so much more is allowed.
- **wrong**: there is another round than the true ones.
- **not found**: a round is missing, or only parts of it are found.
- **a circle where there is none**: an oval, a polygon, a letter O and the like became a whole circle. **Marked as flat** is the same with the mark of the reader that the ring is flat.

The numbers in the files have 0, 1, 2 or 3 digits behind the point. Whole points are a step of 0.35 mm on paper, so that row is hard, and rare in real files.

Three limits say what is a circle and what is none, because six strokes can be both: 24 strokes or more are a circle, and fewer only when they leave it by less than 0.3 point (13 to 23) or 0.06 point (7 to 12). Ovals, polygons and boxes stand out by 0.15 point at least, and the flats on a round are as deep. A hexagon is none in any size.

## The list of what fails

[known.tsv](known.tsv) has how many shapes of each kind fail today. A number may only get smaller. The test is red when one grows, and also when one got smaller and the list still has the old one. Then write it again:

```sh
BARRAGE_WRITE=1 cargo test -p pdf2sc-importer --test barrage
```

`BARRAGE="leader"` prints each shape that fails of the kinds with this word in their name. `BARRAGE_EACH=<file>` writes what became of each shape, to compare two versions: a count can stay the same while one shape is won and another lost.

## What it does not ask

Pictures: the rounds of a scan are found in `reader/src/scan/`, and painting so many sheets would take too long here. And what a drawing makes of its rounds, which the [made-up sheets](../sheets/README.md) judge.

A new kind is one more line in `KINDS` of [kinds.rs](kinds.rs), at its end: the place of a kind in the list is a part of its seed.
