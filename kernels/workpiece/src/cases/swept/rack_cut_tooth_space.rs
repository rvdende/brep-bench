//! A gear blank with one tooth space cut by a rack tooth rolled around it, as a gear is generated:
//! module 2, 20 teeth, 20° pressure angle.
use crate::offsets::prism;
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Law, Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let blank = rod(s, 1, [0.0, 0.0], 0.0, 6.0, 22.0, 0.0)?;
    // The tooth's section in (x, z), stood up from y = −2 to y = 8.
    let section = [[18.0, -0.842856], [24.0, -3.026666], [24.0, 3.026666], [18.0, 0.842856]];
    let upright = rotation_x(FRAC_PI_2);
    let tooth = placed(&prism(&section, -8.0, 2.0)?, &|p| upright * p)?;
    // Seen from the blank, which turns by θ about the y axis from −60° to 60°: the rack slid along
    // its pitch line by −20θ, and turned back by θ with the blank.
    let third = std::f64::consts::PI / 3.0;
    let roll = Motion::Both(
        Box::new(Motion::Sliding {
            way: Point3::Z,
            distance: Law::steady(20.0 * third, -20.0 * third),
        }),
        Box::new(Motion::turn(Point3::ZERO, Point3::Y, third, -third)),
    );
    let space = kernel(passed(&tooth, &roll, "space"))?;
    apply(Op::Cut, &blank, &space)
}
