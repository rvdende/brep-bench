//! A curved block, cut by the inner side of a bar turned past it about the block's own axis.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let (sin, cos) = 20.0_f64.to_radians().sin_cos();
    // Out from its inner side, across it, and along its length.
    let (out, along) = (Point3::new(cos, 0.0, -sin), Point3::new(sin, 0.0, cos));
    let centre = Point3::new(10.0, 0.0, 0.0) + out * 1.5;
    let bar = box_along(s, centre, [out, Point3::Y, along], [1.5, 2.0, 3.0])?;
    let turn = Motion::turn(
        Point3::ZERO,
        Point3::Z,
        (-140f64).to_radians(),
        140f64.to_radians(),
    );
    let swept = kernel(passed(&bar, &turn, "swept"))?;
    apply(Op::Cut, &sector, &swept)
}
