//! A block, the box from (−10, −10, −10) to (40, 40, 0), with a groove cut into its top by a bull-
//! nose mill run along a path made of a line, an arc and a line.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;
use workpiece_shape::moved::{Motion, cut_in_turn};

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [-10.0, -10.0, -10.0], [40.0, 40.0, 0.0])?;
    let mill = setup(s.outlined(
        [0.0; 3],
        upright(),
        [0.0, -1.5],
        &[
            (Piece::Line, [1.5, -1.5]),
            (
                Piece::Arc {
                    center: [1.5, -1.0],
                    clockwise: false,
                },
                [2.0, -1.0],
            ),
            (Piece::Line, [2.0, 5.0]),
            (Piece::Line, [0.0, 5.0]),
            (Piece::Line, [0.0, -1.5]),
        ],
    ))?;
    // Slid to (20, 0), a quarter turn about the upright line through (20, 10), slid along +y to
    // (30, 30).
    let moves = [
        Motion::Slide {
            by: Point3::new(20.0, 0.0, 0.0),
        },
        Motion::turn(Point3::new(20.0, 10.0, 0.0), Point3::Z, 0.0, FRAC_PI_2),
        Motion::Slide {
            by: Point3::new(0.0, 20.0, 0.0),
        },
    ];
    kernel(cut_in_turn(&block, &mill, &moves, "groove"))
}
