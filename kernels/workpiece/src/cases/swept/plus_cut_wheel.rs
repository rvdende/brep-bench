//! A wheel cut by a plus-shaped tool that turns in mesh with it, as a gear shaper cuts.
use crate::offsets::prism;
use crate::sweeps::*;
use crate::prelude::*;
use workpiece_shape::moved::{Motion, passed};

pub fn build(s: &mut Scene) -> Built {
    let wheel = rod(s, 2, [-50.0, 0.0], -8.0, -2.0, 40.0, 0.0)?;
    let plus = [
        [30.0, -4.0], [30.0, 4.0], [4.0, 4.0], [4.0, 30.0], [-4.0, 30.0], [-4.0, 4.0],
        [-30.0, 4.0], [-30.0, -4.0], [-4.0, -4.0], [-4.0, -30.0], [4.0, -30.0], [4.0, -4.0],
    ];
    let tool = prism(&plus, -10.0, 0.0)?;
    // Seen from the wheel: the tool turned by t about the z axis, t from 0° to 540°, and with it
    // turned back by the wheel's −2t/3 about the wheel's axis.
    let mesh = Motion::Both(
        Box::new(Motion::turn(Point3::ZERO, Point3::Z, 0.0, 540f64.to_radians())),
        Box::new(Motion::turn(Point3::new(-50.0, 0.0, 0.0), Point3::Z, 0.0, 360f64.to_radians())),
    );
    let cut = kernel(passed(&tool, &mesh, "cut"))?;
    apply(Op::Cut, &wheel, &cut)
}
