//! A curved block with a notch cut down into it by a mill with a domed end swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    // The rim, where the sphere of radius 2 about (10, 0, 1.2) meets the
    // cylinder of radius 1.
    let rim = 1.2 - 3.0_f64.sqrt();
    let mill = setup(s.outlined(
        [10.0, 0.0, 0.0],
        upright(),
        [0.0, -0.8],
        &[
            (
                Piece::Arc {
                    center: [0.0, 1.2],
                    clockwise: false,
                },
                [1.0, rim],
            ),
            (Piece::Line, [1.0, 3.0]),
            (Piece::Line, [0.0, 3.0]),
            (Piece::Line, [0.0, -0.8]),
        ],
    ))?;
    let notch = swung(&mill, -140.0, 30.0, "notch")?;
    apply(Op::Cut, &sector, &notch)
}
