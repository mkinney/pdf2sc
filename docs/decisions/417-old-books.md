## #417 - Plates from textbooks that were printed before 1931 are in the tests

**Proposed with the pull request that brings them; its review decides.** It adds a third kind of source to [#4](4-drawings-that-are-not-ours.md); [a comment there](https://github.com/mkinney/pdf2sc/issues/4#issuecomment-8095311451) says that such plates may come in.
- **The source**: a book whose own title page, or the copyright notice behind it, has a year before 1931. The year in a file name or a catalogue does not count, and neither does a later reprint or an edition with new plates. A scan without its title page gives nothing.
- **Why that is free**: works that were published before 1931 are in the public domain in the United States. Other countries may differ. Apache-2.0 does not cover these pictures.
- **What is taken**: a plate or a figure of one part with its sizes, cut out of the scan and not repaired, without a library's stamp or a scanner's mark. No weapons and no parts of them.
- **Each has a row** in [tests/README.md](../../tests/README.md) with a free copy of the book, so that others can repeat it.
- **The count**: as in #4, a wrong size without a mark fails the test. One was there on the first day. The test names its drawing and its reading, and allows no other. When the reader is repaired, that name goes.

**Why.** Many hands and many looks that no program of ours draws: hand letters, bar fractions, worn print.

**Dropped.** A lowest number of right sizes, for the reason in #4. Drawings of several parts in one, although they were good to read.

**Cost to change.** Small: a folder, its rows and a test.
