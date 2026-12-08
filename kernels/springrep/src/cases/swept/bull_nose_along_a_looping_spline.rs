//! The box (−10, −10, −8)–(30, 25, 0) less everything a bull-nose mill passes through as its
//! upright axis runs along the cubic Bézier curve with control points (0, 0, 0), (30, 20, 0),
//! (−10, 20, 0) and (20, 0, 0), which crosses itself: a cylinder of radius 2 from z = −1.5 to 5,
//! its bottom corner rounded to 0.5.
//!
//! The mill is swept by springrep's sweep of a solid carried by a frame riding the curve, its z
//! up: the mill is drawn upright at the curve's first point, where the frame starts, and as a solid
//! of revolution about the frame's z it is the same however the frame turns. springrep refuses it
//! ("a sweep along a motion whose velocity changes on the body, of a torus that grazes along a
//! whole meridian": the corner round's lowest circle, where it meets the flat end, grazes the level
//! motion all round), over the whole curve or any part of it.
use std::f64::consts::FRAC_PI_2;

use springrep::boolean::difference;
use springrep::geom::{BSpline, Curve};
use springrep::math::Vec3;
use springrep::sweep::{Motion, solid};
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::swept::{arc, boxed, line, outline, upright, v3};

pub fn build() -> Result<Brep, String> {
    let block = boxed([-10.0, -10.0, -8.0], [30.0, 25.0, 0.0], "block")?;
    let meridian = outline(vec![
        line((0.0, -1.5), (1.5, -1.5), "bottom"),
        arc((1.5, -1.0), 0.5, -FRAC_PI_2, FRAC_PI_2, "round"),
        line((2.0, -1.0), (2.0, 5.0), "side"),
        line((2.0, 5.0), (0.0, 5.0), "top"),
        line((0.0, 5.0), (0.0, -1.5), "axis"),
    ]);
    let mill = upright(&meridian, 0.0, 0.0, "mill")?;
    let ctrl = vec![
        v3(0.0, 0.0, 0.0),
        v3(30.0, 20.0, 0.0),
        v3(-10.0, 20.0, 0.0),
        v3(20.0, 0.0, 0.0),
    ];
    let path = Curve::BSpline(
        BSpline::new(3, vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0], ctrl).map_err(e)?,
    );
    let motion = Motion::Along {
        path,
        range: (0.0, 1.0),
        up: Vec3::Z,
    };
    let groove = solid(&mill, &motion, "groove").map_err(e)?;
    difference(&block, &groove).map_err(e)
}
