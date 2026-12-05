//! A curved block whose floor is cut by the flat end of a leaning bar turned past it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let (s20, c20) = 20.0_f64.to_radians().sin_cos();
    let (s5, c5) = 5.0_f64.to_radians().sin_cos();
    let (u, v) = (Point3::new(c20, 0.0, -s20), Point3::Y);
    let n = Point3::new(s20, 0.0, c20);
    // The end's sides, turned 5° in its plane, and the bar's length.
    let (along, across) = (u * c5 + v * s5, v * c5 - u * s5);
    let centre = Point3::new(10.0, 0.0, 0.0) + along * 1.5 + n * 1.5;
    let bar = box_along(s, centre, [along, across, n], [1.5, 2.0, 1.5])?;
    let turn = Motion::turn(
        Point3::ZERO,
        Point3::Z,
        (-140f64).to_radians(),
        140f64.to_radians(),
    );
    let swept = kernel(passed(&bar, &turn, "swept"))?;
    apply(Op::Cut, &sector, &swept)
}
