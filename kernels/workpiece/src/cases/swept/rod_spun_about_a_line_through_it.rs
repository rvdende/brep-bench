//! The solid a rod fills as it is spun partway about an upright line that passes through it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 0, [0.0, 0.0], -3.0, 5.0, 0.5, 0.0)?;
    swept_whole(&rod, &turn(), "swept")
}

/// About the z axis, from 0° to 120°.
fn turn() -> workpiece_shape::moved::Motion {
    workpiece_shape::moved::Motion::turn(Point3::ZERO, Point3::Z, 0.0, 120f64.to_radians())
}
