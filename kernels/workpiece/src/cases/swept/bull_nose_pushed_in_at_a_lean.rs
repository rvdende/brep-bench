//! A block, the box from (−8, −8, −8) to (8, 8, 0), with a hole bored into its top by a bull-nose
//! mill pushed straight down into it at a lean, stopping wholly inside it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [-8.0; 3], [8.0, 8.0, 0.0])?;
    let (sin, cos) = 30.0_f64.to_radians().sin_cos();
    let a = Point3::new(sin, 0.0, cos);
    let c = Point3::new(0.0, 0.0, 4.0);
    let mill = setup(s.outlined(
        c.to_array(),
        DQuat::from_rotation_arc(Point3::Y, a),
        [0.0, 0.0],
        &[
            (Piece::Line, [1.5, 0.0]),
            (
                Piece::Arc {
                    center: [1.5, 0.5],
                    clockwise: false,
                },
                [2.0, 0.5],
            ),
            (Piece::Line, [2.0, 3.0]),
            (Piece::Line, [0.0, 3.0]),
            (Piece::Line, [0.0, 0.0]),
        ],
    ))?;
    let push = Motion::Slide { by: Point3::new(0.0, 0.0, -8.0) };
    let hole = kernel(passed(&mill, &push, "hole"))?;
    apply(Op::Cut, &block, &hole)
}
