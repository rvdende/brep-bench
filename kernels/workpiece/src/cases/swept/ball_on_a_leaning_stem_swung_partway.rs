//! A curved block with a notch cut into it by a ball on a leaning stem, swung partway into it.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    let sector = ring_sector(8.0, 12.0, -1.0, 1.0, 0.0, 60.0)?;
    let head = ball(s, [10.0, 0.0, 0.0], 0.8, ID)?;
    // Radius 0.4 from the ball's center 3 along (0, sin 20°, cos 20°).
    let stem = rod(s, 2, [0.0, 0.0], 0.0, 3.0, 0.4, 0.0)?;
    let lean = rotation_x(-20f64.to_radians());
    let stem = placed(&stem, &|p| lean * p + Point3::new(10.0, 0.0, 0.0))?;
    let tool = apply(Op::Union, &head, &stem)?;
    let turn = Motion::turn(Point3::ZERO, Point3::Z, (-140f64).to_radians(), 30f64.to_radians());
    let notch = swept_whole(&tool, &turn, "notch")?;
    apply(Op::Cut, &sector, &notch)
}
