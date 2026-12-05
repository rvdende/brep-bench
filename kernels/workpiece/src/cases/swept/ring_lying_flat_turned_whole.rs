//! The solid a ring fills as it is turned a whole turn about an upright line beside it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    let ring = placed(&torus(s, 3.0, 1.0, 0.0)?, &|p| p + Point3::X * 8.0)?;
    // (Its top and bottom circles cross the meridians nearest and
    // farthest from the line: what they sweep runs into itself, and is
    // trimmed.)
    let turn = Motion::turn(Point3::ZERO, Point3::Z, 0.0, std::f64::consts::TAU);
    swept_whole(&ring, &turn, "swept")
}
