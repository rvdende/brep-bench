//! A ball of radius 1 centered at (5, 0, 0), at the end of an arm of length 5 from the z axis.
//! Sweep it by a rigid motion that turns it about the z axis while sliding it along x, both at a
//! steady rate: at each instant t from 0 to 1 the ball is turned right-handed about the z axis by
//! 180°·t and then slid by (25t, 0, 0). The solid is everything the ball passes through.
use crate::prelude::*;
use crate::sweeps::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let ball = ball(s, [5.0, 0.0, 0.0], 1.0, DQuat::IDENTITY)?;
    // Turned half a turn about z, and slid 25 along x, at once.
    let rolled = Motion::Both(
        Box::new(Motion::turn(Point3::ZERO, Point3::Z, 0.0, std::f64::consts::PI)),
        Box::new(Motion::Slide {
            by: Point3::new(25.0, 0.0, 0.0),
        }),
    );
    kernel(passed(&ball, &rolled, "rolled"))
}
