//! A block, the box from (−10, −10, −5) to (10, 10, 0), with a pocket cut into its top by an end
//! mill turned about a line that passes through its own flat end, as spot facing is done off
//! center.
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::Motion;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [-10.0, -10.0, -5.0], [10.0, 10.0, 0.0])?;
    let mill = rod(s, 2, [1.5, 0.0], -2.0, 4.0, 3.0, 0.0)?;
    // The turn covers some of the end more than once: what the mill passes through, made whole.
    let turn = Motion::turn(Point3::ZERO, Point3::Z, 0.0, 120f64.to_radians());
    let pocket = swept_whole(&mill, &turn, "pocket")?;
    apply(Op::Cut, &block, &pocket)
}
