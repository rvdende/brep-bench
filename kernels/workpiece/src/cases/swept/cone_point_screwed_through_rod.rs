//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a pointed
//! cone that points at the rod's axis, carried along a screw, as an engraving bit chases a thread.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    // About the x axis, its point at (4, 0, 0), opening at 60° to its base at x = 12.
    let bit = cone(s, 4.0, 12.0, 8.0 * 30f64.to_radians().tan())?;
    let bit = placed(&bit, &|p| rotation_y(FRAC_PI_2) * p)?;
    // Right-handed about the z axis, rising 6 a turn, from a turn of −90° to one of 1350°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-90f64).to_radians(),
        to: 1350f64.to_radians(),
        rise: 6.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&bit, &screw, "groove"))?;
    apply(Op::Cut, &rod, &groove)
}
