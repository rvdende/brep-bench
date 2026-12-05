//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, threaded by a bar carried
//! along a screw so fine that the turns of the groove meet: the rod's own surface is cut away
//! everywhere, and what is left between neighbouring turns is a thread whose crest is a sharp
//! helical edge.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, cut_in_turn};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let bar = block(s, [4.5, -8.0, -0.45], [12.0, 8.0, 0.45])?;
    // Rising 1 a turn, from −180° to 7380°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-180f64).to_radians(),
        to: 7380f64.to_radians(),
        rise: 1.0 / std::f64::consts::TAU,
    };
    kernel(cut_in_turn(&rod, &bar, &[screw], "thread"))
}
