//! What the look (look.rs) has worked out about a part that passed it, one of each for each view. A check that comes after it takes it
//! from here: on a part with many holes, to work it out is most of the time of the look (#319).
//! Provenance: original code.

use super::look::Built;
use super::sheet::Lines;

pub struct Looked {
    pub parts: Vec<Built>,
    pub beside: Vec<Beside>,
}

/// What a sheet may have in a view beside the lines of the part.
pub struct Beside {
    /// The walls of a hole drawn on through its mouth (look_mouth.rs).
    pub mouths: Lines,
    /// In full lines the curves where a hole ends in another face (look_curve.rs), and edges with no bend or a slight one (look_bend.rs).
    pub seen: Lines,
    /// Dashed: these too, and the outside of a thread around its hole that is seen (look_thread.rs).
    pub hidden: Lines,
}
