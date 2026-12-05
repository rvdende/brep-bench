//! The solid a ball fills as it is swung partway about an upright line that passes through it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let ball = ball(s, [1.0, 0.0, 0.0], 2.0, ID)?;
    swept_whole(&ball, &turn(), "swept")
}

/// About the z axis, from 0° to 120°.
fn turn() -> workpiece_shape::moved::Motion {
    workpiece_shape::moved::Motion::turn(Point3::ZERO, Point3::Z, 0.0, 120f64.to_radians())
}
