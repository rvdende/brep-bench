//! The solid a thick disc fills as it is turned partway about an upright line that passes through
//! its rim.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    // Radius 2 about the line through (2, 0, 0) along y, from y = 0 to y = 0.5.
    let coin = rod(s, 1, [2.0, 0.0], 0.0, 0.5, 2.0, 0.0)?;
    let turn = Motion::turn(Point3::ZERO, Point3::Z, 0.0, 90f64.to_radians());
    kernel(passed(&coin, &turn, "turned"))
}
