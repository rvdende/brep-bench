//! A block `length` × `width` × `height` from (−length/2, −width/2, 0), its twelve edges rounded
//! to `fillet`, with a blind bore of diameter `diameter` down its z axis from the top, `depth` deep,
//! grown by `growth`: every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`offset/blind-bored-block-grown-past-its-bore`).
//!
//! The block a rectangle extruded, its edges rounded where `fillet` is not 0, the bore a circle
//! extruded from its floor up past the top and cut; then cadrs's offset with rounded edges.
use crate::bench::{block, cut, cylinder, p3, v3};
use crate::params::param;
use crate::shared::fillet::fillet;
use crate::shared::offset::grown;
use crate::Refusal;
use cadrs_kernel::{BodyId, DefaultKernel, Pick};

pub fn build(k: &mut DefaultKernel) -> Result<BodyId, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 20.0), param("height", 10.0));
    let (round, radius) = (param("fillet", 0.0), param("diameter", 6.0) / 2.0);
    let (depth, growth) = (param("depth", 8.0), param("growth", 4.0));
    let mut b = block(k, p3(-length / 2.0, -width / 2.0, 0.0), p3(length / 2.0, width / 2.0, height))?;
    if round > 0.0 {
        let edges = k.edges_but_seams(b)?;
        b = fillet(k, b, &edges, round)?;
    }
    let bore = cylinder(k, p3(0.0, 0.0, height - depth), v3(0.0, 0.0, 1.0), radius, depth + height)?;
    let bored = cut(k, b, bore)?;
    grown(k, bored, growth)
}
