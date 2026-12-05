//! The solid a ring fills as it slides across, square to its own axis, farther than the width of
//! its hole.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ring = torus(s, 6.0, 2.0, 0.0)?;
    swept_whole(&ring, &workpiece_shape::moved::Motion::Slide { by: Point3::X * 15.0 }, "swept")
}
