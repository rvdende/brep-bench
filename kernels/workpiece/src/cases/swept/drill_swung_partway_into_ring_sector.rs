//! A curved block with a notch cut down into it by a drill swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let rim = -0.8 + 1.0 / 59.0_f64.to_radians().tan();
    let drill = setup(s.turned(
        [10.0, 0.0, 0.0],
        upright(),
        &[[0.0, -0.8], [1.0, rim], [1.0, 3.0], [0.0, 3.0]],
        None,
        None,
    ))?;
    let notch = swung(&drill, -140.0, 30.0, "notch")?;
    apply(Op::Cut, &sector, &notch)
}
