//! A disc of radius 40 about the upright line through (−50, 0) cut by a plus-shaped prism
//! turning in mesh with it, as a gear shaper cuts.
use std::f64::consts::PI;

use springrep::boolean::difference;
use springrep::math::{Point3, Vec3};
use springrep::primitive::cylinder;
use springrep::sweep::{Motion, extrude, solid};
use springrep::topo::Brep;

use crate::shared::swept::{polygon, v3};
use crate::shared::{at, e};

pub fn build() -> Result<Brep, String> {
    let wheel = cylinder(&at([-50.0, 0.0, -8.0]), 40.0, 6.0, "wheel").map_err(e)?;
    // four arms 30 long and 8 wide about the origin
    let (a, w) = (30.0, 4.0);
    let plus = polygon(
        &[
            (a, -w),
            (a, w),
            (w, w),
            (w, a),
            (-w, a),
            (-w, w),
            (-a, w),
            (-a, -w),
            (-w, -w),
            (-w, -a),
            (w, -a),
            (w, -w),
        ],
        "plus",
    );
    let tool = extrude(&plus, &at([0.0, 0.0, -10.0]), 10.0, "tool").map_err(e)?;
    // Seen from the wheel the tool turns by t about the z axis and is carried by 2t/3 about the
    // wheel's axis, as t runs from 0 to 3π: one whole turn of the wheel.
    let mesh = Motion::Then(
        Box::new(Motion::Turn {
            origin: Point3::ZERO,
            axis: Vec3::Z,
            from: 0.0,
            to: 3.0 * PI,
        }),
        Box::new(Motion::Turn {
            origin: v3(-50.0, 0.0, 0.0),
            axis: Vec3::Z,
            from: 0.0,
            to: 2.0 * PI,
        }),
    );
    let swept = solid(&tool, &mesh, "cut").map_err(e)?;
    difference(&wheel, &swept).map_err(e)
}
