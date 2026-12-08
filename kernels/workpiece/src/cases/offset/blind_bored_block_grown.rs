//! A block `length` × `width` × `height` from (−length/2, −width/2, 0), its twelve edges rounded
//! to `fillet`, with a blind bore of diameter `diameter` down its z axis from the top, `depth` deep,
//! grown by `growth`: every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`offset/blind-bored-block-grown-past-its-bore`).
//!
//! The block's edges, all twelve, rounded with their corners; the bore cut from its floor on past
//! the top; then grown.
use crate::offsets::*;
use crate::params::param;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let (length, width, height) = (param("length", 20.0), param("width", 20.0), param("height", 10.0));
    let (fillet, radius) = (param("fillet", 0.0), param("diameter", 6.0) / 2.0);
    let (depth, growth) = (param("depth", 8.0), param("growth", 4.0));
    let mut whole = block(s, [-length / 2.0, -width / 2.0, 0.0], [length / 2.0, width / 2.0, height])?;
    if fillet > 0.0 {
        whole = blended(&whole, &pick(&whole, |_, _, _| true), &round(fillet), true)?;
    }
    let bore = rod(s, 2, [0.0, 0.0], height - depth, 2.0 * height, radius, 0.0)?;
    grown(&apply(Op::Cut, &whole, &bore)?, growth)
}
