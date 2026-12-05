//! The solid a square bar fills as it is carried round on a planet, turning about its own center
//! against the carrier as a planet gear does.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let bar = block(s, [4.0, -1.0, 0.0], [6.0, 1.0, 2.0])?;
    // Turned by −3t about its own center against the carrier, the carrier turned by t about the z
    // axis, t from 0° to 360°.
    let planet = Motion::Both(
        Box::new(Motion::turn(Point3::new(5.0, 0.0, 0.0), Point3::Z, 0.0, -3.0 * std::f64::consts::TAU)),
        Box::new(Motion::turn(Point3::ZERO, Point3::Z, 0.0, std::f64::consts::TAU)),
    );
    kernel(passed(&bar, &planet, "carried"))
}
