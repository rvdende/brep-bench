//! The solid a ball fills as its center runs along a helix whose curvature is tighter than the
//! ball, so that the tube about the helix folds through itself.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    swept_whole(&ball(s, [1.5, 0.0, 0.0], 2.0, ID)?, &screw(1.0), "swept")
}

/// Right-handed about the z axis, rising 3 a turn (`scale` times that), through two turns.
pub fn screw(scale: f64) -> Motion {
    Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: 0.0,
        to: 2.0 * std::f64::consts::TAU,
        rise: 3.0 * scale / std::f64::consts::TAU,
    }
}
