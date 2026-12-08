//! A block `length` × `width` × `height` from (−length/2, −width/2, 0), its twelve edges rounded
//! to `fillet`, with a blind bore of diameter `diameter` down its z axis from the top, `depth` deep,
//! grown by `growth`: every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`offset/blind-bored-block-grown-past-its-bore`).
//!
//! The block's convex edges, all twelve, rounded in one operation; the bore cut from its floor on
//! past the top; then springrep's own offset.
use springrep::blend::fillet_edges;
use springrep::boolean::difference;
use springrep::math::Vec3;
use springrep::pick::convex_edges;
use springrep::primitive::{block, cylinder};
use springrep::topo::Brep;

use crate::params::param;
use crate::shared::offset::grown;
use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let (length, width, height) = (param("length", 20.), param("width", 20.), param("height", 10.));
    let (fillet, radius) = (param("fillet", 0.), param("diameter", 6.) / 2.);
    let (depth, growth) = (param("depth", 8.), param("growth", 4.));
    let mut b = block(&at([-length / 2., -width / 2., 0.]), Vec3::new(length, width, height), "block")
        .map_err(e)?;
    if fillet > 0. {
        let edges = convex_edges(&b).map_err(e)?;
        b = fillet_edges(&b, &edges, fillet, "round").map_err(e)?;
    }
    // the bore's cutter from its floor on past the top by the block's height
    let bore = cylinder(&at([0., 0., height - depth]), radius, depth + height, "bore").map_err(e)?;
    let bored = difference(&b, &bore).map_err(e)?;
    grown(&bored, growth)
}
