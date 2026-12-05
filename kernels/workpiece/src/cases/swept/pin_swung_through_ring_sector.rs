//! A curved block with a slot swung through it by a pin.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let pin = rod(s, 0, [0.0, 0.0], 6.0, 11.0, 0.5, 0.0)?;
    let turn = workpiece_shape::moved::Motion::turn(
        Point3::ZERO,
        Point3::Z,
        (-140f64).to_radians(),
        140f64.to_radians(),
    );
    let slot = swept_whole(&pin, &turn, "slot")?;
    apply(Op::Cut, &sector, &slot)
}
