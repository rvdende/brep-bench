//! A curved block with a helical groove milled into it by a ball-end mill screwed across it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -2.0, 2.0, -30.0, 30.0)?;
    // The lower half of the ball of radius 1 about (10, 0, 0), under the
    // cylinder of radius 1 from z = 0 to z = 3.
    let mill = setup(s.outlined(
        [10.0, 0.0, 0.0],
        upright(),
        [0.0, -1.0],
        &[
            (
                Piece::Arc {
                    center: [0.0, 0.0],
                    clockwise: false,
                },
                [1.0, 0.0],
            ),
            (Piece::Line, [1.0, 3.0]),
            (Piece::Line, [0.0, 3.0]),
            (Piece::Line, [0.0, -1.0]),
        ],
    ))?;
    // Rising 3 a whole turn, from −60° to +60°.
    let screw = Motion::Screw {
        origin: Point3::ZERO,
        axis: Point3::Z,
        from: (-60f64).to_radians(),
        to: 60f64.to_radians(),
        rise: 3.0 / std::f64::consts::TAU,
    };
    let groove = kernel(passed(&mill, &screw, "groove"))?;
    apply(Op::Cut, &sector, &groove)
}
