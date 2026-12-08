//! A bevel gear blank with one tooth space cut by a tooth of its pinion turning in mesh, the
//! shafts square and meeting.
use std::f64::consts::PI;

use springrep::boolean::difference;
use springrep::loft::{Section, loft};
use springrep::math::{Frame, Point3, Transform, Vec3};
use springrep::sweep::{Motion, solid};
use springrep::topo::Brep;

use crate::shared::e;
use crate::shared::swept::{deg, polygon, swing, v3};

/// The cone distance of the outer pitch point, 15√5.
fn outer() -> f64 {
    15.0 * 5f64.sqrt()
}

/// The point `s` along the line where the pitch cones touch and `u` across it toward the gear,
/// as (ρ, z) in the xz-plane.
fn on_pitch(s: f64, u: f64) -> (f64, f64) {
    let r5 = 5f64.sqrt();
    ((2.0 * s - u) / r5, (s + 2.0 * u) / r5)
}

/// The blank: its back and front cones square to the pitch cone at cone distances 15√5 and 10
/// less, its face cone 2 outside the pitch cone at the back and running to the apex, its bore 6
/// inside, turned about the z axis.
pub fn blank() -> Result<Brep, String> {
    let s = outer();
    let section = polygon(
        &[
            on_pitch(s, -2.0),
            on_pitch(s, 6.0),
            on_pitch(s - 10.0, 6.0),
            on_pitch(s - 10.0, -2.0 * (s - 10.0) / s),
        ],
        "blank",
    );
    swing(&section, 0.0, 2.0 * PI, "blank")
}

/// The pinion's tooth, lying along the line where the pitch cones touch, turned about the z axis
/// by `phi`: the frustum of the pyramid with apex at the origin over the trapezoid in the plane
/// square to that line at the outer pitch point (2.5 either way across it, π wide at the pitch
/// cone, its sides 20° off), between the planes square to the line 12 inside and 2 outside it.
/// Each end is that trapezoid scaled about the apex, so lofting the two ends straight gives the
/// pyramid's flat sides.
pub fn tooth(phi: f64) -> Result<Brep, String> {
    let r5 = 5f64.sqrt();
    let (g, d) = (v3(2.0 / r5, 0.0, 1.0 / r5), v3(-1.0 / r5, 0.0, 2.0 / r5));
    let half = |u: f64| PI / 2.0 - u * deg(20.0).tan();
    let section = |s: f64| -> Result<Section, String> {
        let k = s / outer();
        // sketch x along d (into the gear), y along g × d = −y; the trapezoid is symmetric in y
        let trapezoid = polygon(
            &[
                (-2.5 * k, -half(-2.5) * k),
                (2.5 * k, -half(2.5) * k),
                (2.5 * k, half(2.5) * k),
                (-2.5 * k, half(-2.5) * k),
            ],
            "flank",
        );
        let plane = Frame::new(g * s, g, d).map_err(e)?;
        Ok(Section::new(trapezoid, plane))
    };
    let mut t = loft(
        &[section(outer() - 12.0)?, section(outer() + 2.0)?],
        true,
        "tooth",
    )
    .map_err(e)?;
    t.transform(&Transform::rotation(Point3::ZERO, Vec3::Z, phi));
    Ok(t)
}

pub fn build() -> Result<Brep, String> {
    let blank = blank()?;
    let tooth = tooth(0.0)?;
    // Seen from the blank the tooth is turned by t about the pinion's axis (x), then carried by
    // t/2 about the gear's (z), as t runs from −60° to 60°.
    let mesh = Motion::Then(
        Box::new(Motion::Turn {
            origin: Point3::ZERO,
            axis: Vec3::X,
            from: deg(-60.0),
            to: deg(60.0),
        }),
        Box::new(Motion::Turn {
            origin: Point3::ZERO,
            axis: Vec3::Z,
            from: deg(-30.0),
            to: deg(30.0),
        }),
    );
    let space = solid(&tooth, &mesh, "space").map_err(e)?;
    difference(&blank, &space).map_err(e)
}
