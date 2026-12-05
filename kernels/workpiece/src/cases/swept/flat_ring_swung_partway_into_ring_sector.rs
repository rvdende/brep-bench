//! A curved block with a notch cut into it by a ring lying flat, swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    // The torus about the upright line through (10, 0), its tube's
    // centers on the circle of radius 1 in the plane z = 0.
    let ring = placed(&torus(s, 1.0, 0.4, 0.0)?, &|p| p + Point3::X * 10.0)?;
    let turn = workpiece_shape::moved::Motion::turn(Point3::ZERO, Point3::Z, (-140f64).to_radians(), 30f64.to_radians());
    let notch = swept_whole(&ring, &turn, "notch")?;
    apply(Op::Cut, &sector, &notch)
}
