//! A curved block with a notch cut into it by half a drum swung partway into it, flat face first.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let drum = rod(s, 2, [10.0, 0.0], -0.5, 0.5, 1.0, 0.0)?;
    let half = apply(
        Op::Cut,
        &drum,
        &block(s, [8.0, 0.0, -1.0], [12.0, 2.0, 1.0])?,
    )?;
    let notch = swung(&half, -140.0, 30.0, "notch")?;
    apply(Op::Cut, &sector, &notch)
}
