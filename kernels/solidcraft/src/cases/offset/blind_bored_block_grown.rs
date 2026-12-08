//! A block `length` × `width` × `height` from (−length/2, −width/2, 0), its twelve edges rounded
//! to `fillet`, with a blind bore of diameter `diameter` down its z axis from the top, `depth` deep,
//! grown by `growth`: every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`offset/blind-bored-block-grown-past-its-bore`).
//!
//! The block's edges rounded in one fillet, each picked by its middle; the bore cut from its floor
//! on past the top; then SolidCraft's offset of the whole solid (`offset_solid`), its convex edges
//! rounded.
use crate::params::param;
use crate::solids::*;

pub fn build() -> R<Body> {
    let (length, width, height) = (param("length", 20.0), param("width", 20.0), param("height", 10.0));
    let (fillet, radius) = (param("fillet", 0.0), param("diameter", 6.0) / 2.0);
    let (depth, growth) = (param("depth", 8.0), param("growth", 4.0));
    let (x, y) = (length / 2.0, width / 2.0);
    let mut body = block((-x, -y, 0.0), (x, y, height))?;
    if fillet > 0.0 {
        // the middle of each edge: along x and y at the bottom and the top, along z at mid-height
        let mut edges = Vec::new();
        for s in [-1.0, 1.0] {
            for z in [0.0, height] {
                edges.extend([v3(0.0, s * y, z), v3(s * x, 0.0, z)]);
            }
            for t in [-1.0, 1.0] {
                edges.push(v3(s * x, t * y, height / 2.0));
            }
        }
        body = solidcraft_kernel::fillet(&body, &edges, fillet)?;
    }
    // the bore runs on past the top by the block's height
    let bore = zcyl(0.0, 0.0, radius, height - depth, 2.0 * height)?;
    solidcraft_kernel::offset_solid(&cut(&body, &bore)?, growth, true)
}
