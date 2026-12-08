//! A block `length` × `width` × `height` from (−length/2, −width/2, 0), its twelve edges rounded
//! to `fillet`, with a blind bore of diameter `diameter` down its z axis from the top, `depth` deep,
//! grown by `growth`: every point within `growth` of it. Its numbers from `BREP_BENCH_PARAMS`, the
//! public instance's where not given (`offset/blind-bored-block-grown-past-its-bore`).
use crate::bench::{edges, frame, p};
use crate::params::param;
use crate::Refusal;
use kentron::blend;
use kentron::boolean;
use kentron::math::Direction;
use kentron::offset::{self, Join};
use kentron::primitives::{Cuboid, Cylinder};
use kentron::topology::{Model, Shape};

pub fn build(m: &mut Model) -> Result<Shape, Refusal> {
    let (length, width, height) = (param("length", 20.0), param("width", 20.0), param("height", 10.0));
    let (fillet, radius) = (param("fillet", 0.0), param("diameter", 6.0) / 2.0);
    let (depth, growth) = (param("depth", 8.0), param("growth", 4.0));
    let corner = p(-length / 2.0, -width / 2.0, 0.0);
    let mut block = Cuboid::from_corners(corner, p(length / 2.0, width / 2.0, height)).build(m)?;
    if fillet > 0.0 {
        let all = edges(m, block);
        block = blend::fillet(m, block, &all, fillet)?;
    }
    // the drill from the floor on past the top by the block's height
    let floor = p(0.0, 0.0, height - depth);
    let drill = Cylinder::new(radius, depth + height).with_frame(frame(floor, Direction::Z)).build(m)?;
    let bored = boolean::difference(m, block, drill)?;
    Ok(offset::shape(m, bored, growth, Join::Arc)?)
}
