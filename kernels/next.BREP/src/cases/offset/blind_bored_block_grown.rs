//! A block `length` × `width` × `height` from (−length/2, −width/2, 0), its twelve edges rounded
//! to `fillet`, with a blind bore of diameter `diameter` down its z axis from the top, `depth` deep,
//! grown by `growth`: every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`offset/blind-bored-block-grown-past-its-bore`).
//!
//! The block's edges are rounded in one fillet, each selected by its middle; the bore is cut by a
//! cylinder from its floor up past the top.
use crate::params::param;
use crate::solids::offset::{parallel, subtract};
use crate::solids::p;
use crate::Refusal;
use brep_kernel::{fillet_edges, make_box_brep, make_cylinder_brep, BrepSolid, Vec3};

pub fn build() -> Result<BrepSolid, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 20.0), param("height", 10.0));
    let (fillet, radius) = (param("fillet", 0.0), param("diameter", 6.0) / 2.0);
    let (depth, growth) = (param("depth", 8.0), param("growth", 4.0));
    let (x, y) = (length / 2.0, width / 2.0);
    let mut block = make_box_brep(p(-x, -y, 0.0), length, width, height)?;
    if fillet > 0.0 {
        // the middle of each edge: along x and y at the bottom and the top, along z at mid-height
        let mut middles: Vec<Vec3> = Vec::new();
        for s in [-1.0, 1.0] {
            for z in [0.0, height] {
                middles.extend([p(0.0, s * y, z), p(s * x, 0.0, z)]);
            }
            for t in [-1.0, 1.0] {
                middles.push(p(s * x, t * y, height / 2.0));
            }
        }
        block = fillet_edges(&block, &middles, None, fillet, false, None)?;
    }
    let bore = make_cylinder_brep(p(0.0, 0.0, height - depth), p(0.0, 0.0, 1.0), radius, depth + height)?;
    let bored = subtract(&block, &bore)?;
    Ok(parallel(&bored, growth)?)
}
