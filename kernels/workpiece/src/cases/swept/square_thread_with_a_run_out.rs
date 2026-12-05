//! A rod, the cylinder of radius 5 about the z axis from z = 0 to z = 20, with a thread cut partway
//! up it by a bar that is then withdrawn straight out of its groove, as a lathe's tool runs out of
//! a thread. The tool's path is made of two pieces.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, cut_in_turn};

pub fn build(s: &mut Scene) -> Built {
    let rod = rod(s, 2, [0.0, 0.0], 0.0, 20.0, 5.0, 0.0)?;
    let bar = block(s, [4.0, -8.0, -1.0], [12.0, 8.0, 1.0])?;
    // Screwed about the z axis, rising 6 a turn, from −90° to +900°; then slid 3 along −x.
    let moves = [
        Motion::Screw {
            origin: Point3::ZERO,
            axis: Point3::Z,
            from: (-90f64).to_radians(),
            to: 900f64.to_radians(),
            rise: 6.0 / std::f64::consts::TAU,
        },
        Motion::Slide {
            by: Point3::new(-3.0, 0.0, 0.0),
        },
    ];
    kernel(cut_in_turn(&rod, &bar, &moves, "thread"))
}
