//! A block, the box from (0, −5, 0) to (20, 5, 10), with a V groove cut across its top by a wheel
//! with a sharp rim.
use crate::sweeps::*;
use crate::prelude::*;

pub fn build(s: &mut Scene) -> Built {
    let block = block(s, [0.0, -5.0, 0.0], [20.0, 5.0, 10.0])?;
    // The triangle of the plane x = −8 turned about the line through
    // (−8, 0, 14) along y: drawn as distance from that axis and height
    // along it.
    let half = 3.0 * 30.0_f64.to_radians().tan();
    let wheel = setup(s.turned(
        [-8.0, 0.0, 14.0],
        ID,
        &[[6.0, 0.0], [3.0, -half], [3.0, half]],
        None,
        None,
    ))?;
    let groove = pushed(&wheel, Point3::X * 36.0, "groove")?;
    apply(Op::Cut, &block, &groove)
}
