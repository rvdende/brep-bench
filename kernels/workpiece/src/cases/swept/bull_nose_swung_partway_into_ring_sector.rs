//! A curved block with a notch cut into it by a bull-nose mill swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;
use crate::scene::Piece;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let mill = setup(s.outlined(
        [10.0, 0.0, 0.0],
        upright(),
        [0.0, -0.5],
        &[
            (Piece::Line, [0.7, -0.5]),
            (
                Piece::Arc {
                    center: [0.7, -0.2],
                    clockwise: false,
                },
                [1.0, -0.2],
            ),
            (Piece::Line, [1.0, 0.5]),
            (Piece::Line, [0.0, 0.5]),
            (Piece::Line, [0.0, -0.5]),
        ],
    ))?;
    let notch = swung(&mill, -140.0, 30.0, "notch")?;
    apply(Op::Cut, &sector, &notch)
}
