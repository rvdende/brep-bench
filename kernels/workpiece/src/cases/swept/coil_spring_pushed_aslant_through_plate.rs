//! A plate, the box from (−15, −15, 0) to (15, 15, 4), with a hole punched through it by a coil
//! spring pushed aslant wholly through it. The tool is itself a swept solid.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let plate = block(s, [-15.0, -15.0, 0.0], [15.0, 15.0, 4.0])?;
    // The spring: a ball of radius 0.4 screwed from (2, 0, −12) about the z axis, rising 1.5 a
    // turn, through three turns.
    let coil = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: 0.0,
        to: 3.0 * std::f64::consts::TAU,
        rise: 1.5 / std::f64::consts::TAU,
    };
    let spring = kernel(passed(&ball(s, [2.0, 0.0, -12.0], 0.4, ID)?, &coil, "spring"))?;
    let push = Motion::Slide { by: Point3::new(3.0, 1.0, 18.0) };
    let hole = kernel(passed(&spring, &push, "hole"))?;
    apply(Op::Cut, &plate, &hole)
}
