# 565: When a gap on a picture belongs to a dashed line

**Status:** [accepted by the owner](https://github.com/mkinney/pdf2sc/pull/594#issuecomment-8301294749), 2027-01-01. It came with [#594](https://github.com/mkinney/pdf2sc/pull/594).

**The rule** ([free.rs](../../reader/src/scan/free.rs), [rhythm.rs](../../reader/src/scan/rhythm.rs), [axes.rs](../../reader/src/scan/axes.rs)). A gap belongs to a dashed line only between free ends: around the end of a dash there is no other ink, in any direction. Where an end is not free, only what was joined before this rule is joined, and two plain pieces across a circle stay two edges. The rule also covers the last gap, before a dash that is cut short: the dash in front of it needs a free end too. So fewer dashed lines come out whole than a wider rule would give. That is accepted here, because no picture of edges that was right may become wrong: an edge that is taken for a dashed line is lost without a word, and a dashed line in pieces is not.

**Dropped.** Rules for single shapes (upright sides of a slot, rims about one middle, the heavy pen): each left a neighbour open, such as V grooves or a bore off the middle.
